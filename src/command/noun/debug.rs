//! `xmip debug [journey]`: the debugger of the node's cluster — whether it
//! is active, each Journey paused at a breakpoint and each breakpoint — or
//! the next Journey to pause, waited for with `--wait`; one paused Journey
//! opened, its Context, properties and a page of its content; a breakpoint
//! set; or the action `--act` names, of the debugger, a breakpoint or a
//! paused Journey (`acting`).

use std::borrow::Cow;

use action::{ActionId, BREAKPOINT, DEBUGGER};
use operate::Refusal;
use operate::surface::{OperatorSurface, stopped};
use runtime::plane::DebuggerAsk;
use serde_json::{Value, json};

use crate::command::noun::acting::{self, Selected};
use crate::command::noun::age;
use crate::invocation::debug_arguments::DebugAsk;
use crate::run::Writers;
use crate::text_table;
use crate::{refuse, say};

/// The columns of the paused Journeys a person reads.
const PAUSED: [&str; 5] = ["journey", "subscription", "node", "message", "paused"];

/// The columns of the breakpoints a person reads.
const BREAKPOINTS: [&str; 6] = [
    "breakpoint",
    "scope",
    "expression",
    "from hit",
    "pauses",
    "hits",
];

/// Answer what `asked` says of the debugger of the node or cluster at
/// `node`, `named` the line's argument.
pub fn over(
    surface: &dyn OperatorSurface,
    (node, named): (&str, &str),
    asked: &DebugAsk,
    act: Option<ActionId>,
    (who, yes, json): (&str, bool, bool),
    to: &mut Writers<'_>,
) -> i32 {
    let answer = if asked.set {
        set(surface, node, named, asked)
    } else if asked.wait {
        next(surface, node, &|| stopped(to.stop))
    } else if !named.is_empty() && act.is_none() {
        opened(surface, node, named, asked)
    } else {
        state(surface, node)
    };
    let mut answer = match answer {
        Ok(answer) => answer,
        Err(refused) => {
            refuse(to.error, &refused, json);
            return if matches!(refused, Refusal::Uncertain(_)) {
                3
            } else {
                1
            };
        }
    };

    if let Some(action) = act {
        let selected = selected(&answer, action, named);
        return acting::over(surface, action, &selected, (who, yes, json), to);
    }
    let source = surface.source();
    if json {
        answer["source"] = Value::String(source);
        say(to.output, &answer);
    } else if asked.set {
        say(to.output, &format_args!("OK. {}", text(&answer, "said")));
    } else if !named.is_empty() {
        one(&answer, to);
    } else {
        listed(&answer, &source, to);
    }
    0
}

/// The debugger, every page of its paused Journeys.
fn state(surface: &dyn OperatorSurface, node: &str) -> Result<Value, Refusal> {
    let asked = |after: u64| {
        let asked = json!({ "node": node, "paused_after": after });
        surface.debugger(DebuggerAsk::State, &asked)
    };
    let mut whole = asked(0)?;
    while let Some(place) = last(&whole) {
        let mut more = asked(place)?;
        if last(&more).is_none_or(|beyond| beyond <= place) {
            break;
        }
        let more = more["paused"].as_array_mut().map(std::mem::take);
        if let Some(paused) = whole["paused"].as_array_mut() {
            paused.extend(more.unwrap_or_default());
        }
    }
    Ok(whole)
}

/// The place of the last paused Journey `state` lists.
fn last(state: &Value) -> Option<u64> {
    state["paused"].as_array()?.last()?["place"].as_u64()
}

/// The debugger once a Journey paused that had not as it was first read:
/// that Journey alone listed. A change wakes each wait; `stop` ends it.
fn next(
    surface: &dyn OperatorSurface,
    node: &str,
    stop: &dyn Fn() -> bool,
) -> Result<Value, Refusal> {
    let mut now = state(surface, node)?;
    let place = last(&now).unwrap_or_default();
    now["paused"] = json!([]);
    while last(&now).is_none() && !stop() {
        let asked = json!({ "node": node, "after": now["revision"], "paused_after": place });
        now = surface.debugger(DebuggerAsk::State, &asked)?;
    }
    Ok(now)
}

fn opened(
    surface: &dyn OperatorSurface,
    node: &str,
    journey: &str,
    asked: &DebugAsk,
) -> Result<Value, Refusal> {
    let (section, page) = (asked.section, asked.page);
    let asked = json!({ "node": node, "journey": journey, "section": section, "page": page });
    surface.debugger(DebuggerAsk::PausedJourney, &asked)
}

fn set(
    surface: &dyn OperatorSurface,
    node: &str,
    scope: &str,
    asked: &DebugAsk,
) -> Result<Value, Refusal> {
    let mut breakpoint = json!({
        "node": node,
        "scope": scope,
        "from_hit": asked.from_hit,
        "all": asked.all,
    });
    for (key, value) in [
        ("expression", &asked.expression),
        ("journey", &asked.journey),
    ] {
        if let Some(value) = value {
            breakpoint[key] = Value::String(value.clone());
        }
    }
    surface.debugger(DebuggerAsk::SetBreakpoint, &breakpoint)
}

/// What `action` is taken on: the debugger itself, or each breakpoint or
/// paused Journey, the one `named` alone where one is — at the node that
/// answered, since any node of the cluster acts on them.
fn selected(state: &Value, action: ActionId, named: &str) -> Vec<Selected> {
    let is = |types: &action::ObjectType| types.actions.iter().any(|one| one.id == action);
    let one = |target: &str, state_now: &str| Selected {
        node: text(state, "node").to_string(),
        target: target.to_string(),
        state: state_now.to_string(),
    };
    if is(&DEBUGGER) {
        let now = if state["active"] == true {
            "active"
        } else {
            "not active"
        };
        return vec![one(text(state, "cluster"), now)];
    }
    let (list, key) = if is(&BREAKPOINT) {
        ("breakpoints", "id")
    } else {
        ("paused", "journey")
    };
    rows(state, list)
        .filter(|found| named.is_empty() || text(found, key).eq_ignore_ascii_case(named))
        .map(|found| one(text(found, key), text(found, "state")))
        .collect()
}

fn text<'a>(of: &'a Value, key: &str) -> &'a str {
    of[key].as_str().unwrap_or_default()
}

fn rows<'a>(of: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    of[key].as_array().into_iter().flatten()
}

fn figure<'a>(of: &Value, key: &str) -> Cow<'a, str> {
    Cow::Owned(of[key].as_u64().unwrap_or_default().to_string())
}

fn since(of: &Value, key: &str) -> String {
    age(of[key].as_i64().unwrap_or_default())
}

fn listed(state: &Value, source: &str, to: &mut Writers<'_>) {
    let paused: Vec<&Value> = rows(state, "paused").collect();
    let breakpoints: Vec<&Value> = rows(state, "breakpoints").collect();
    let standing = match (state["active"] == true, text(state, "by")) {
        (true, by) => format!("active by {by}, {}", since(state, "since_unix_nanos")),
        (false, _) => "not active".to_string(),
    };
    say(
        to.output,
        &format_args!(
            "{} Journey(s) paused, {} breakpoint(s), debugger {standing} — {source}",
            paused.len(),
            breakpoints.len()
        ),
    );
    if !paused.is_empty() {
        let mut table = vec![PAUSED.map(Cow::Borrowed)];
        table.extend(paused.iter().map(|one| {
            [
                Cow::Borrowed(text(one, "journey")),
                Cow::Borrowed(text(one, "subscription")),
                Cow::Borrowed(text(one, "node")),
                Cow::Borrowed(text(one, "message")),
                Cow::Owned(since(one, "paused_unix_nanos")),
            ]
        }));
        text_table::write(to.output, "  ", &table);
    }
    if !breakpoints.is_empty() {
        let mut table = vec![BREAKPOINTS.map(Cow::Borrowed)];
        table.extend(breakpoints.iter().map(|one| {
            let which = match (one["journey"].as_str(), one["all"] == true) {
                (Some(journey), _) => journey,
                (None, true) => "every Journey",
                (None, false) => "one at a time",
            };
            [
                Cow::Borrowed(text(one, "id")),
                Cow::Borrowed(text(one, "scope")),
                Cow::Borrowed(text(one, "expression")),
                figure(one, "from_hit"),
                Cow::Borrowed(which),
                figure(one, "hits"),
            ]
        }));
        text_table::write(to.output, "  ", &table);
    }
}

/// One paused Journey, a line for each thing it carries, and the page of
/// its content: as text where a terminal shows it as such, else in base 64.
fn one(answer: &Value, to: &mut Writers<'_>) {
    let paused = &answer["paused"];
    say(
        to.output,
        &format_args!(
            "Journey {} paused {} at Subscription '{}' on {}",
            text(paused, "journey"),
            since(paused, "paused_unix_nanos"),
            text(paused, "subscription"),
            text(paused, "node")
        ),
    );
    for list in ["context", "properties"] {
        let mut table = vec![[Cow::Borrowed(list), Cow::Borrowed("value")]];
        table.extend(rows(answer, list).map(|named| {
            let value = match &named["value"] {
                Value::String(text) => Cow::Borrowed(text.as_str()),
                other => Cow::Owned(other.to_string()),
            };
            [Cow::Borrowed(text(named, "name")), value]
        }));
        if table.len() > 1 {
            text_table::write(to.output, "  ", &table);
        }
    }
    let content = &answer["content"];
    let at = |key: &str| content[key].as_u64().unwrap_or_default();
    let base64 = text(content, "base64");
    say(
        to.output,
        &format_args!(
            "Section {} of {}, page {} of {}:",
            at("section"),
            rows(answer, "sections").count(),
            at("page"),
            at("pages")
        ),
    );
    let bytes = codec::base64::decode(base64);
    let read = bytes.ok().and_then(|bytes| String::from_utf8(bytes).ok());
    let shown = |c: char| !c.is_control() || matches!(c, '\n' | '\r' | '\t');
    let read = read.filter(|text| text.chars().all(shown));
    say(to.output, read.as_deref().unwrap_or(base64));
}
