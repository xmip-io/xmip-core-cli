//! `xmip subscriptions [pattern]`: the Subscriptions the cluster's nodes
//! route by (ADR-0013, amendment 2026-09-30; ADR-0052) — each one's name,
//! the cluster, the node, its filter, where it leads, the Send Ports it
//! reaches, its state, what it picked up, what it holds and since — and
//! the action `--act` names on those the query selects, a Subscription's
//! (`acting`). Which ones and in what order is `SubscriptionQuery`'s, the
//! one every surface asks.

use std::borrow::Cow;

use action::ActionId;
use observe::Subscription;
use operate::surface::OperatorSurface;
use operate::surface::english;
use operate::surface::subscription_query::{self as query, SubscriptionQuery};

use crate::command::noun::acting;
use crate::command::noun::{self, age, count};
use crate::invocation::NounAsk;
use crate::json::Json;
use crate::run::Writers;
use crate::text_table;
use crate::time;

/// The columns a person reads, in the order the query lists them.
const HEADINGS: [&str; 10] = [
    "subscription",
    "cluster",
    "node",
    "filter",
    "destination",
    "send-ports",
    "state",
    "picked-up",
    "held",
    "since",
];

/// The query the line states.
#[must_use]
pub fn query(asked: &NounAsk) -> SubscriptionQuery {
    let (pattern, location, sort, order) = noun::words(asked);

    SubscriptionQuery {
        pattern,
        location,
        name: asked.selectors.name.clone(),
        sort,
        order,
    }
}

/// List what `asked` selects over `surface`; or preview `act` on what it
/// selects, and take it as `who` where `yes`.
pub fn over(
    surface: &dyn OperatorSurface,
    asked: &SubscriptionQuery,
    act: Option<ActionId>,
    (who, yes, json): (&str, bool, bool),
    to: &mut Writers<'_>,
) -> i32 {
    let chosen = match asked.apply(&surface.subscriptions()) {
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
        None => listed(surface, &chosen, json, to),
    }
}

/// The Subscriptions as one document, for a program.
#[must_use]
pub fn document(source: &str, chosen: &[Subscription]) -> String {
    Json::document(|json| {
        json.string("source", source);
        json.number("matched", count(chosen.len()));
        json.array("subscriptions", |json| {
            for entry in chosen {
                json.object_value(|json| {
                    json.string("node", &entry.node);
                    json.string("name", &entry.name);
                    json.string("cluster", &query::cluster_of(entry));
                    json.string("application", &entry.application);
                    json.string("filter", &entry.filter);
                    json.string("destination", &entry.destination);
                    json.array("send_ports", |json| {
                        for port in &entry.send_ports {
                            json.string_value(port);
                        }
                    });
                    json.string("file", &entry.file);
                    json.string("configuration", &entry.configuration);
                    json.string("state", entry.state.word());
                    json.boolean("paused", query::paused(entry));
                    json.string("by", &entry.by);
                    json.number("picked_up", entry.picked_up);
                    json.number("held", entry.held);
                    json.moment("since", &time::document(entry.since_unix_nanos));
                });
            }
        });
    })
}

fn listed(
    surface: &dyn OperatorSurface,
    chosen: &[Subscription],
    json: bool,
    to: &mut Writers<'_>,
) -> i32 {
    let source = surface.source();

    if json {
        crate::say(to.output, &document(&source, chosen));
        return 0;
    }

    let paused = chosen.iter().filter(|entry| query::paused(entry)).count();
    let held = chosen
        .iter()
        .fold(0u64, |sum, entry| sum.wrapping_add(entry.held));
    crate::say(
        to.output,
        &format_args!(
            "{} Subscription(s), {paused} paused, {} held — {source}",
            chosen.len(),
            english::figure(Some(held))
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

// One Subscription as a row: what it holds is borrowed, what is worded is
// owned, as a cell is measured before it is written.
fn row(entry: &Subscription) -> [Cow<'_, str>; 10] {
    [
        Cow::Borrowed(entry.name.as_str()),
        Cow::Owned(query::cluster_of(entry)),
        Cow::Owned(query::node_name(entry)),
        Cow::Borrowed(entry.filter.as_str()),
        Cow::Borrowed(entry.destination.as_str()),
        Cow::Owned(entry.send_ports.join(", ")),
        Cow::Borrowed(entry.state.word()),
        Cow::Owned(english::figure(Some(entry.picked_up))),
        Cow::Owned(english::figure(Some(entry.held))),
        Cow::Owned(age(entry.since_unix_nanos)),
    ]
}
