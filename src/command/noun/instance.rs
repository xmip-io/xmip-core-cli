//! `xmip instances [work-process]`: the Instances of each Work Process the
//! nodes at or beneath `--location` run (runtime-model.md section 22;
//! ADR-0066, amendment 2026-11-25) — each running, waiting for a Message
//! of its key until its deadline, failed with its code and why, dismissed
//! or completed, its own values and turns — and the Messages that failed
//! in its queue, each by its Journey; with `--instance`, one opened with
//! its history of Messages, and beside its heading what each part of it is.
//! Each Instance is headed by its kind, its Work Process's name, then its
//! identifier, as every surface heads it (`operate::surface::
//! instance_heading`; ADR-0066, amendment 2026-12-08). Every Instance chosen
//! is one table, newest started first, `--sort` by name, state, started or
//! duration and `--order` as asked, the identifier breaking a tie
//! (`operate::surface::instance_query`; the owner, 2026-12-08: *The
//! instances, sorted by id does not help*); each Work Process's queue
//! beneath it. An Instance declares no action of its own: `--act` takes the
//! Journeys' action — Resume or Dismiss — on those of the Messages that
//! failed in the queues selected, or, with `--instance`, on the one Journey
//! that failed it (ADR-0052, amendment 2026-12-09).

use action::ActionId;
use observe::{WorkProcessInstance, WorkProcessInstances};
use operate::surface::OperatorSurface;
use operate::surface::english;
use operate::surface::instance_heading::InstanceHeading;
use operate::surface::instance_query::{InstanceQuery, duration_nanos};
use operate::surface::scope_tree;

use crate::command::noun::acting::{self, Selected};
use crate::command::noun::{self, count};
use crate::invocation::NounAsk;
use crate::json::Json;
use crate::run::Writers;
use crate::text_table;
use crate::time;

/// The columns a person reads of an Instance.
const HEADINGS: [&str; 10] = [
    "instance",
    "node",
    "state",
    "started",
    "duration",
    "waits for",
    "until",
    "correlation",
    "values",
    "turns",
];

/// The query the line states: where, the Work Process its argument names,
/// the Instance `--instance` names, and the order (`operate::surface::
/// instance_query`, the one every surface asks).
#[must_use]
pub fn query(asked: &NounAsk) -> InstanceQuery {
    InstanceQuery {
        location: asked.location.clone(),
        work_process: asked.pattern.clone(),
        instance: asked.selectors.instance.clone(),
        sort: asked.sort.clone(),
        order: asked.order.clone(),
    }
}

/// List what `asked` selects over `surface` or open the Instance it names;
/// or preview `act` on the Journeys of the Messages that failed there, and
/// take it as `who` where `yes`.
pub fn over(
    surface: &dyn OperatorSurface,
    asked: &NounAsk,
    act: Option<ActionId>,
    (who, yes, json): (&str, bool, bool),
    to: &mut Writers<'_>,
) -> i32 {
    let lists = surface.work_process_instances();
    let (asking, now) = (query(asked), observe::now_unix_nanos());
    let ordered = match asking.ordered(&lists, now) {
        Ok(ordered) => ordered,
        Err(refused) => return noun::refused(&refused, json, to.error),
    };
    let chosen = asking.apply(&lists, now).unwrap_or_default();
    let instance = asked.selectors.instance.as_deref();
    if let Some(action) = act {
        return acted(surface, (&chosen, instance), action, (who, yes, json), to);
    }
    let source = surface.source();
    if let Some(id) = instance {
        return opened(&chosen, id, (json, now), to);
    }
    if json {
        crate::say(to.output, &document(&source, &chosen, now));
        return 0;
    }
    if chosen.is_empty() {
        crate::say(
            to.output,
            &format!("No Work Process runs at or beneath where it was asked — {source}"),
        );
        return 0;
    }
    if !ordered.is_empty() {
        let mut rows = vec![HEADINGS.map(String::from).to_vec()];
        rows.extend(ordered.iter().map(|&(list, one)| {
            let list = &lists[list];
            row(list, &list.instances[one], now)
        }));
        text_table::write(to.output, "", &rows);
    }
    for list in &chosen {
        queued(list, to);
    }
    0
}

/// `action` on the Journeys of the Messages that failed in the queues of
/// `chosen`, each owned by the node that runs its Work Process; where
/// `instance` names one, on the Journey that failed it alone.
fn acted(
    surface: &dyn OperatorSurface,
    (chosen, instance): (&[WorkProcessInstances], Option<&str>),
    action: ActionId,
    how: (&str, bool, bool),
    to: &mut Writers<'_>,
) -> i32 {
    let failing = match instance {
        None => None,
        Some(id) => match find(chosen, id) {
            Some((_, one)) => Some(one.failed_by.as_str()),
            None => return unfound(id, to),
        },
    };
    let selected: Vec<Selected> = chosen
        .iter()
        .flat_map(|list| {
            list.failed
                .iter()
                .filter(|one| failing.is_none_or(|journey| one.journey == journey))
                .map(|one| Selected::of(&list.node, one))
        })
        .collect();
    acting::over(surface, action, &selected, how, to)
}

/// The Instance `id` among `chosen`, with the list that holds it.
fn find<'a>(
    chosen: &'a [WorkProcessInstances],
    id: &str,
) -> Option<(&'a WorkProcessInstances, &'a WorkProcessInstance)> {
    chosen.iter().find_map(|list| {
        list.instances
            .iter()
            .find(|one| one.instance == id)
            .map(|one| (list, one))
    })
}

/// No Instance `id` is listed: refused, exit 1.
fn unfound(id: &str, to: &mut Writers<'_>) -> i32 {
    crate::say(
        to.error,
        &format!("REFUSED: no Instance {id} is among the Instances listed here."),
    );
    1
}

/// One Work Process's count of Instances, and the Messages that failed in
/// its queue.
fn queued(list: &WorkProcessInstances, to: &mut Writers<'_>) {
    crate::say(
        to.output,
        &format!(
            "{} Work Process {}: {} Instance(s), {} failed in its queue",
            list.node,
            list.work_process,
            list.instances.len(),
            list.failed_count
        ),
    );
    for failed in &list.failed {
        crate::say(
            to.output,
            &format!(
                "  FAILED  {}  place {}  {}",
                failed.journey, failed.sequence, failed.reason
            ),
        );
    }
    if let Some(first) = list.failed.first() {
        crate::say(
            to.output,
            &format!(
                "  resume or dismiss: xmip message {} --location {} --act resume|dismiss",
                first.journey, list.node
            ),
        );
    }
}

fn row(list: &WorkProcessInstances, one: &WorkProcessInstance, now: i64) -> Vec<String> {
    vec![
        InstanceHeading::work_process(list, one).shown,
        scope_tree::node(&list.node).to_string(),
        one.state.clone(),
        time::to_the_second(one.started_unix_nanos),
        english::lasted(duration_nanos(one, now)),
        one.waits_for.clone(),
        one.until_unix_nanos
            .map_or_else(String::new, time::round_trip),
        pairs(&one.correlations),
        pairs(&one.values),
        one.turns.to_string(),
    ]
}

/// Name and value pairs as one cell: `name value, name value`.
fn pairs(pairs: &[[String; 2]]) -> String {
    pairs
        .iter()
        .map(|[name, value]| format!("{name} {value}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The Instance `id` among `chosen`, opened, or refused where none is.
fn opened(
    chosen: &[WorkProcessInstances],
    id: &str,
    (json, now): (bool, i64),
    to: &mut Writers<'_>,
) -> i32 {
    let Some((list, one)) = find(chosen, id) else {
        return unfound(id, to);
    };
    if json {
        let text = Json::document(|json| {
            json.string("node", &list.node);
            json.string("work_process", &list.work_process);
            json.object("instance", |json| instance(json, list, one, now));
        });
        crate::say(to.output, &text);
        return 0;
    }
    let say = |to: &mut Writers<'_>, line: String| crate::say(to.output, &line);
    // A text surface has no tooltip: what each part of the heading is,
    // beside it.
    let heading = InstanceHeading::work_process(list, one);
    say(
        to,
        format!("{} on {}: {}", heading.shown, list.node, one.state),
    );
    say(to, format!("  ({})", heading.title));
    say(
        to,
        format!(
            "  started {}, ran {}",
            time::round_trip(one.started_unix_nanos),
            english::lasted(duration_nanos(one, now))
        ),
    );
    if !one.waits_for.is_empty() {
        let until = one.until_unix_nanos.map_or_else(String::new, |due| {
            format!(" until {}", time::round_trip(due))
        });
        say(to, format!("  waits for a {}{until}", one.waits_for));
    }
    if !one.code.is_empty() {
        say(to, format!("  threw {}: {}", one.code, one.reason));
        say(
            to,
            format!(
                "  resume or dismiss: xmip message {} --location {} --act resume|dismiss",
                one.failed_by, list.node
            ),
        );
    }
    say(
        to,
        format!("  correlation: {}", or_none(&pairs(&one.correlations))),
    );
    say(to, format!("  values: {}", or_none(&pairs(&one.values))));
    say(to, format!("  turns: {}", one.turns));
    say(to, "  history:".to_string());
    if one.earlier > 0 {
        say(to, format!("    ({} earlier)", one.earlier));
    }
    let rows: Vec<Vec<String>> = one
        .history
        .iter()
        .map(|entry| {
            vec![
                time::round_trip(entry.at_unix_nanos),
                entry.what.clone(),
                entry.message.clone(),
                entry.journey.clone(),
            ]
        })
        .collect();
    text_table::write(to.output, "    ", &rows);
    0
}

fn or_none(text: &str) -> &str {
    if text.is_empty() { "none" } else { text }
}

/// The lists as one document, in the shape `xmip_operate.h` section 29
/// writes them, how long each ran counted to `now` where it still runs.
#[must_use]
pub fn document(source: &str, chosen: &[WorkProcessInstances], now: i64) -> String {
    Json::document(|json| {
        json.string("source", source);
        json.number("matched", count(chosen.len()));
        json.array("work_process_instances", |json| {
            for list in chosen {
                json.object_value(|json| {
                    json.string("node", &list.node);
                    json.string("work_process", &list.work_process);
                    json.number("failed_count", list.failed_count);
                    json.array("failed", |json| {
                        for failed in &list.failed {
                            json.object_value(|json| {
                                json.string("journey", &failed.journey);
                                json.number("sequence", failed.sequence);
                                json.string("reason", &failed.reason);
                            });
                        }
                    });
                    json.array("instances", |json| {
                        for one in &list.instances {
                            json.object_value(|json| instance(json, list, one, now));
                        }
                    });
                });
            }
        });
    })
}

/// One Instance's members, `one` of `list`.
fn instance(json: &mut Json, list: &WorkProcessInstances, one: &WorkProcessInstance, now: i64) {
    let heading = InstanceHeading::work_process(list, one);
    let ran = duration_nanos(one, now);
    json.string("instance", &one.instance);
    json.string("heading", &heading.shown);
    json.string("heading_title", &heading.title);
    json.string("state", &one.state);
    json.string("waits_for", &one.waits_for);
    match one.until_unix_nanos {
        Some(due) => json.moment("until", &time::document(due)),
        None => json.null("until"),
    }
    pairs_of(json, "correlations", &one.correlations);
    json.string("code", &one.code);
    json.string("reason", &one.reason);
    json.string("failed_by", &one.failed_by);
    pairs_of(json, "values", &one.values);
    json.array("history", |json| {
        for entry in &one.history {
            json.object_value(|json| {
                json.moment("at", &time::document(entry.at_unix_nanos));
                json.string("what", &entry.what);
                json.string("message", &entry.message);
                json.string("journey", &entry.journey);
            });
        }
    });
    json.number("earlier", one.earlier);
    json.number("turns", one.turns);
    json.moment("started", &time::document(one.started_unix_nanos));
    match one.stopped_unix_nanos {
        Some(stopped) => json.moment("stopped", &time::document(stopped)),
        None => json.null("stopped"),
    }
    json.number("duration_nanos", ran);
    json.string("duration", &english::lasted(ran));
}

fn pairs_of(json: &mut Json, name: &str, pairs: &[[String; 2]]) {
    json.array(name, |json| {
        for [key, value] in pairs {
            json.object_value(|json| {
                json.string("name", key);
                json.string("value", value);
            });
        }
    });
}
