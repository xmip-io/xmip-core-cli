//! `xmip event-subscriptions [pattern]`: the Event subscriptions the
//! cluster's nodes hold (ADR-0065, amendment 2026-09-29) — each one's
//! number on its node, the subscriber, the cluster, the node, the action it
//! subscribes to, its state, queued against capacity, delivered, missed and
//! since — the members a node there does not hear, read-only, and the
//! action `--act` names on those the query selects, an Event
//! subscription's (`acting`). Which ones and in what order is
//! `EventSubscriptionQuery`'s, the one every surface asks.

use std::borrow::Cow;

use action::ActionId;
use observe::{EventSubscription, Unheard};
use operate::surface::OperatorSurface;
use operate::surface::english;
use operate::surface::event_subscription_query::{self as query, EventSubscriptionQuery};

use crate::command::noun::acting;
use crate::command::noun::{self, age, count};
use crate::invocation::NounAsk;
use crate::json::Json;
use crate::run::Writers;
use crate::text_table;
use crate::time;

/// The columns a person reads, the number that names one on its node first.
const HEADINGS: [&str; 10] = [
    "id",
    "subscriber",
    "cluster",
    "node",
    "action",
    "state",
    "queued",
    "delivered",
    "missed",
    "since",
];

/// The query the line states.
#[must_use]
pub fn query(asked: &NounAsk) -> EventSubscriptionQuery {
    let (pattern, location, sort, order) = noun::words(asked);

    EventSubscriptionQuery {
        pattern,
        location,
        id: asked.selectors.id,
        sort,
        order,
    }
}

/// List what `asked` selects over `surface`; or preview `act` on what it
/// selects, and take it as `who` where `yes`.
pub fn over(
    surface: &dyn OperatorSurface,
    asked: &EventSubscriptionQuery,
    act: Option<ActionId>,
    (who, yes, json): (&str, bool, bool),
    to: &mut Writers<'_>,
) -> i32 {
    let (listed, unheard) = surface.event_subscriptions();
    let chosen = match asked.apply(&listed) {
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
        None => listed_out(surface, (&chosen, &asked.unheard(&unheard)), json, to),
    }
}

/// The Event subscriptions and the members not heard, as one document.
#[must_use]
pub fn document(source: &str, chosen: &[EventSubscription], unheard: &[Unheard]) -> String {
    Json::document(|json| {
        json.string("source", source);
        json.number("matched", count(chosen.len()));
        json.array("event_subscriptions", |json| {
            for entry in chosen {
                json.object_value(|json| {
                    json.string("node", &entry.node);
                    json.number("id", entry.id);
                    json.string("subscriber", query::who(entry));
                    json.string("party", &entry.party);
                    json.string("cluster", &query::cluster_of(entry));
                    json.string("action", &entry.action);
                    json.string("scope", &entry.scope);
                    json.string("state", entry.state.word());
                    json.boolean("paused", query::paused(entry));
                    json.number("queued", entry.queued);
                    json.number("capacity", entry.capacity);
                    json.number("delivered", entry.delivered);
                    json.number("missed", entry.missed);
                    json.moment("since", &time::document(entry.since_unix_nanos));
                });
            }
        });
        json.array("unheard", |json| {
            for gone in unheard {
                json.object_value(|json| {
                    json.string("by", &gone.by);
                    json.string("node", &gone.node);
                    json.moment("since", &time::document(gone.since_unix_nanos));
                    json.string("why", &gone.why);
                    json.string("said", &gone.said());
                });
            }
        });
    })
}

fn listed_out(
    surface: &dyn OperatorSurface,
    (chosen, unheard): (&[EventSubscription], &[Unheard]),
    json: bool,
    to: &mut Writers<'_>,
) -> i32 {
    let source = surface.source();

    if json {
        crate::say(to.output, &document(&source, chosen, unheard));
        return 0;
    }

    let paused = chosen.iter().filter(|entry| query::paused(entry)).count();
    crate::say(
        to.output,
        &format_args!(
            "{} Event subscription(s), {paused} paused — {source}",
            chosen.len()
        ),
    );

    if !chosen.is_empty() {
        let mut rows = Vec::with_capacity(chosen.len() + 1);
        rows.push(HEADINGS.map(Cow::Borrowed));
        rows.extend(chosen.iter().map(row));
        text_table::write(to.output, "  ", &rows);
    }

    // Read-only: what the nodes here do not hear, so no Event is missing
    // silently; the links between nodes are never listed or acted on.
    for gone in unheard {
        crate::say(to.output, &format_args!("  {}", query::line(gone)));
    }

    0
}

// One Event subscription as a row: what it holds is borrowed, what is
// worded is owned, as a cell is measured before it is written.
fn row(entry: &EventSubscription) -> [Cow<'_, str>; 10] {
    [
        Cow::Owned(entry.id.to_string()),
        Cow::Borrowed(query::who(entry)),
        Cow::Owned(query::cluster_of(entry)),
        Cow::Owned(query::node_name(entry)),
        Cow::Borrowed(entry.action.as_str()),
        Cow::Borrowed(entry.state.word()),
        Cow::Owned(format!(
            "{}/{}",
            english::figure(Some(entry.queued)),
            english::figure(Some(entry.capacity))
        )),
        Cow::Owned(english::figure(Some(entry.delivered))),
        Cow::Owned(english::figure(Some(entry.missed))),
        Cow::Owned(age(entry.since_unix_nanos)),
    ]
}
