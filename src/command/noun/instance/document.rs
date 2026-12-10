//! `xmip instances --json`: the lists in the shape `xmip_operate.h` section
//! 29 writes them — each list and each Instance by its URI and the steps a
//! person drills it by, each hop by the URI of its Definition on the node
//! that took it (`operate::surface::instance_uri`; ADR-0066, amendment
//! 2026-12-09) — and one Instance opened.

use observe::{WorkProcessInstance, WorkProcessInstances};
use operate::surface::english;
use operate::surface::instance_path::{self, InstancePath};
use operate::surface::instance_query::duration_nanos;
use operate::surface::instance_uri::{self, InstanceUri, kind_name};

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
                    list_members(json, list);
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

/// What a list says of its Definition: the node that runs it, its kind,
/// its name, its Port, and its URI with its steps.
pub(super) fn list_members(json: &mut Json, list: &WorkProcessInstances) {
    json.string("node", &list.node);
    json.string("kind", list.kind.word());
    json.string("kind_name", kind_name(list.kind));
    json.string("work_process", &list.work_process);
    json.string("port", &list.port);
    uri_members(json, &InstanceUri::definition(list));
}

/// A URI and its steps, top first.
fn uri_members(json: &mut Json, uri: &InstanceUri) {
    json.string("uri", &uri.uri);
    json.array("uri_steps", |json| {
        for step in &uri.steps {
            json.object_value(|json| {
                json.string("kind", &step.kind);
                json.string("shown", &step.shown);
                json.string("uri", &step.uri);
                json.string("title", &step.title);
            });
        }
    });
}

/// One Instance's members, `one` of `list`.
pub(super) fn instance(
    json: &mut Json,
    list: &WorkProcessInstances,
    one: &WorkProcessInstance,
    now: i64,
) {
    let path = InstancePath::of(&one.path);
    let ran = duration_nanos(one, now);
    json.string("instance", &one.instance);
    uri_members(json, &InstanceUri::listed(list, one));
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
    json.array("path", |json| {
        for hop in &one.path {
            json.object_value(|json| {
                json.string("step", &hop.step);
                json.string("node", &hop.node);
                json.string("definition", &hop.definition);
                json.string("port", &hop.port);
                json.string("message", &hop.message);
                json.string("journey", &hop.journey);
                json.moment("at", &time::document(hop.at_unix_nanos));
                json.string("said", &instance_path::said(hop));
                json.string("uri", &instance_uri::hop(hop));
            });
        }
    });
    json.string("path_shown", &path.shown);
    json.string("path_title", &path.title);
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
