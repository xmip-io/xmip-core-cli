//! `xmip dead-messages [pattern]`: what each node's Dead Message Queue
//! keeps (ADR-0052, amendment 2026-10-01) — every accepted Message no
//! Subscription matched, with its receive context, its gates' verdicts, its
//! promoted properties and every Subscription's decline — one opened, and
//! the action `--act` names on those the query selects, a Message's
//! (`acting`). Which entries and in what order is `DeadMessageQuery`'s,
//! the one every surface asks.

use std::borrow::Cow;

use action::ActionId;
use observe::DeadMessage;
use operate::surface::OperatorSurface;
use operate::surface::dead_message_query::{self as query, DeadMessageQuery};

use crate::command::noun::acting;
use crate::command::noun::{self, age, count};
use crate::invocation::NounAsk;
use crate::json::Json;
use crate::run::Writers;
use crate::text_table;
use crate::time;

/// The columns a person reads, in the order the query lists them.
const HEADINGS: [&str; 6] = [
    "received",
    "message",
    "cluster",
    "node",
    "receive-location",
    "declines",
];

/// The query the line states.
#[must_use]
pub fn query(asked: &NounAsk) -> DeadMessageQuery {
    let (pattern, location, sort, order) = noun::words(asked);

    DeadMessageQuery {
        pattern,
        location,
        message: asked.selectors.message.clone(),
        sort,
        order,
    }
}

/// List what `asked` selects over `surface` or open the one it names; or
/// preview `act` on what it selects, and take it as `who` where `yes`.
pub fn over(
    surface: &dyn OperatorSurface,
    asked: &DeadMessageQuery,
    act: Option<ActionId>,
    (who, yes, json): (&str, bool, bool),
    to: &mut Writers<'_>,
) -> i32 {
    let chosen = match asked.apply(&surface.dead_messages()) {
        Ok(chosen) => chosen,
        Err(refused) => return noun::refused(&refused, json, to.error),
    };

    match act {
        Some(action) => acting::on(
            surface,
            action,
            &chosen,
            |one| &one.node,
            (who, yes, json),
            to,
        ),
        None => listed(surface, asked, &chosen, json, to),
    }
}

/// The entries as one document, each with its verdicts, its promoted
/// properties and its declines as `name` and `value`.
#[must_use]
pub fn document(source: &str, chosen: &[DeadMessage]) -> String {
    Json::document(|json| {
        json.string("source", source);
        json.number("matched", count(chosen.len()));
        json.array("dead_messages", |json| {
            for entry in chosen {
                json.object_value(|json| {
                    json.string("node", &entry.node);
                    json.string("message", &entry.message);
                    json.string("cluster", &query::cluster_of(entry));
                    json.number("sequence", entry.sequence);
                    json.string("location", &entry.location);
                    json.moment("received", &time::document(entry.received_unix_nanos));
                    pairs(json, "validation", &entry.validation);
                    pairs(json, "promoted", &entry.promoted);
                    pairs(json, "declines", &entry.declines);
                });
            }
        });
    })
}

fn pairs(json: &mut Json, name: &str, pairs: &[[String; 2]]) {
    json.array(name, |json| {
        for [key, value] in pairs {
            json.object_value(|json| {
                json.string("name", key);
                json.string("value", value);
            });
        }
    });
}

fn listed(
    surface: &dyn OperatorSurface,
    asked: &DeadMessageQuery,
    chosen: &[DeadMessage],
    json: bool,
    to: &mut Writers<'_>,
) -> i32 {
    let source = surface.source();

    if json {
        crate::say(to.output, &document(&source, chosen));
        return 0;
    }

    // One Message named and found: opened.
    if asked
        .message
        .as_deref()
        .is_some_and(|message| !message.is_empty())
        && let [one] = chosen
    {
        open(one, to);
        return 0;
    }

    crate::say(
        to.output,
        &format_args!(
            "{} Message(s) in the Dead Message Queue — {source}",
            chosen.len()
        ),
    );

    if !chosen.is_empty() {
        let mut rows = Vec::with_capacity(chosen.len() + 1);
        rows.push(HEADINGS.map(Cow::Borrowed));
        rows.extend(chosen.iter().map(row));
        text_table::write(to.output, "  ", &rows);
    }

    0
}

// One entry as a row: what it holds is borrowed, what is worded is owned.
fn row(entry: &DeadMessage) -> [Cow<'_, str>; 6] {
    [
        Cow::Owned(age(entry.received_unix_nanos)),
        Cow::Borrowed(entry.message.as_str()),
        Cow::Owned(query::cluster_of(entry)),
        Cow::Owned(query::node_name(entry)),
        Cow::Borrowed(entry.location.as_str()),
        Cow::Owned(entry.declines.len().to_string()),
    ]
}

// One entry, every pair it carries, under the heading of each kind.
fn open(entry: &DeadMessage, to: &mut Writers<'_>) {
    crate::say(
        to.output,
        &format_args!(
            "Message {} in the Dead Message Queue of {}",
            entry.message, entry.node
        ),
    );
    crate::say(
        to.output,
        &format_args!(
            "  received at {}, {}, place {}",
            entry.location,
            time::round_trip(entry.received_unix_nanos),
            entry.sequence
        ),
    );
    section(to, "gate verdicts", &entry.validation);
    section(to, "promoted properties", &entry.promoted);
    section(to, "declines", &entry.declines);
}

fn section(to: &mut Writers<'_>, heading: &str, pairs: &[[String; 2]]) {
    if pairs.is_empty() {
        crate::say(to.output, &format_args!("  {heading}: none"));
        return;
    }

    crate::say(to.output, &format_args!("  {heading}:"));
    text_table::write(to.output, "    ", pairs);
}
