//! `xmip message [journey]`: the Messages that failed, Port by Port — how
//! many wait, a page of them, each its Journey, its place and why — or the
//! action `--act` names on the Journeys of those listed, the one named
//! alone where a Journey is named: Resume or Dismiss (runtime-model.md
//! section 13; ADR-0013; ADR-0052, amendment 2026-12-09). A list says
//! plainly which of three it is: listed, not listed — whether any wait is
//! not known — or asked and not answered.

use observe::ActionId;
use operate::surface::OperatorSurface;
use operate::surface::failed_message_list::FailedMessageList;

use crate::command::noun::acting::{self, Selected};
use crate::json::Json;
use crate::run::Writers;

/// Preview `action` on the Journeys of the Messages that failed at or
/// beneath `location` — the page `list` shows — or on the one of `journey`
/// alone where one is named; take it as `who` where `yes`.
pub fn over(
    surface: &dyn OperatorSurface,
    (location, journey): (Option<&str>, &str),
    page: (u64, u32),
    action: ActionId,
    (who, yes, json): (&str, bool, bool),
    to: &mut Writers<'_>,
) -> i32 {
    let (scope, failed) = failed_at(surface, location, page);

    if !failed.listed {
        let said = failed.unlisted_said(&scope, &surface.source());
        let said = if json {
            Json::document(|json| json.string("refused", &said))
        } else {
            said
        };
        crate::say(to.error, &said);
        return 1;
    }

    let selected: Vec<Selected> = failed
        .ports
        .iter()
        .flat_map(|port| {
            port.messages
                .iter()
                .filter(|one| journey.is_empty() || one.journey == journey)
                .map(|one| Selected::of(&port.node, one))
        })
        .collect();
    acting::over(surface, action, &selected, (who, yes, json), to)
}

/// List the Messages that failed at or beneath `location` — the surface's
/// root where none is named — each Send Port's page from `from`, at most
/// `most` of each.
pub fn list(
    surface: &dyn OperatorSurface,
    location: Option<&str>,
    page: (u64, u32),
    json: bool,
    to: &mut Writers<'_>,
) -> i32 {
    let (scope, failed) = failed_at(surface, location, page);

    if json {
        crate::say(to.output, &document(&failed));
        return i32::from(!failed.listed);
    }
    if !failed.listed {
        crate::say(to.error, &failed.unlisted_said(&scope, &surface.source()));
        return 1;
    }
    if failed.ports.is_empty() {
        crate::say(
            to.output,
            &format!("No Message that failed waits at or beneath {scope}."),
        );
        return 0;
    }

    for port in &failed.ports {
        crate::say(
            to.output,
            &format!(
                "{} Send Port {}: {} failed in its queue",
                port.node, port.send_port, port.count
            ),
        );
        if port.blocked {
            crate::say(
                to.output,
                "  BLOCKED: every Message of its key waits behind the first that failed until \
                 it is resumed or dismissed",
            );
        }
        for journey in &port.messages {
            crate::say(
                to.output,
                &format!(
                    "  {}  place {}  {}",
                    journey.journey, journey.sequence, journey.reason
                ),
            );
        }
        if let Some(next) = port.next {
            crate::say(to.output, &format!("  more: --offset {next}"));
        }
    }

    0
}

/// The scope asked — `location`, else the surface's root — and the page
/// `(from, most)` of the Messages that failed at or beneath it.
fn failed_at(
    surface: &dyn OperatorSurface,
    location: Option<&str>,
    (from, most): (u64, u32),
) -> (String, FailedMessageList) {
    let scope = location
        .filter(|location| !location.is_empty())
        .map_or_else(|| surface.root(), str::to_string);
    let failed = surface.failed_messages(&scope, from, most);
    (scope, failed)
}

/// The list as one document: whether it is one, why not, and each Port's
/// page.
#[must_use]
pub fn document(failed: &FailedMessageList) -> String {
    Json::document(|json| {
        json.boolean("listed", failed.listed);
        json.string("failure", &failed.failure);
        json.array("failed_messages", |json| {
            for port in &failed.ports {
                json.object_value(|json| {
                    json.string("node", &port.node);
                    json.string("send_port", &port.send_port);
                    json.number("count", port.count);
                    json.boolean("blocked", port.blocked);
                    json.number_or_null("next", port.next);
                    json.array("messages", |json| {
                        for journey in &port.messages {
                            json.object_value(|json| {
                                json.string("journey", &journey.journey);
                                json.number("sequence", journey.sequence);
                                json.string("reason", &journey.reason);
                            });
                        }
                    });
                });
            }
        });
    })
}
