//! The Instances as one document, in the shape `xmip_operate.h` section 29
//! writes them: `xmip instances --json`, and one Instance opened.

use observe::{WorkProcessInstance, WorkProcessInstances};
use operate::surface::english;
use operate::surface::instance_heading::InstanceHeading;
use operate::surface::instance_query::duration_nanos;

use crate::command::noun::count;
use crate::json::Json;
use crate::time;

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
pub(super) fn instance(
    json: &mut Json,
    list: &WorkProcessInstances,
    one: &WorkProcessInstance,
    now: i64,
) {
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

/// The `pairs` as an array `name` of objects, each a name and a value.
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
