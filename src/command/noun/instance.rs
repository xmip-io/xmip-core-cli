//! `xmip instances [work-process]`: the Instances of each Work Process,
//! Receive Location and Send Location the nodes at or beneath `--location` run,
//! `--kind` choosing one kind (runtime-model.md section 22; ADR-0066,
//! amendments 2026-11-25 and 2026-12-09) — each running, waiting for a
//! Message of its key until its deadline, failed with its code and why,
//! dismissed or completed, its own values and the path its Messages took,
//! node by node (`operate::surface::instance_path`) — and the Messages that
//! failed in its queue, each by the Journey `xmip message <journey> --retry`
//! or `--dismiss` names; with `--instance`, one opened with its history of
//! Messages, beside its heading what each part of it is and beneath its path
//! each step in words. Each Instance is headed by its kind, its Definition's
//! name, then its identifier, as every surface heads it
//! (`operate::surface::instance_heading`; ADR-0066,
//! amendment 2026-12-08). Every Instance chosen is one table, newest started
//! first, `--sort` by name, state, started or duration and `--order` as
//! asked, the identifier breaking a tie (`operate::surface::instance_query`;
//! the owner, 2026-12-08: *The instances, sorted by id does not help*); each
//! Definition's queue beneath it. An Instance takes no act of its own.

use observe::{WorkProcessInstance, WorkProcessInstances};
use operate::surface::OperatorSurface;
use operate::surface::english;
use operate::surface::instance_heading::{InstanceHeading, kind_name};
use operate::surface::instance_path::{self, InstancePath};
use operate::surface::instance_query::{InstanceQuery, duration_nanos};
use operate::surface::scope_tree;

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
    "path",
];

/// The query the line states: where, the kind `--kind` names, the
/// Definition its argument names, the Instance `--instance` names, and the
/// order (`operate::surface::instance_query`, the one every surface asks).
#[must_use]
pub fn query(asked: &NounAsk) -> InstanceQuery {
    InstanceQuery {
        location: asked.location.clone(),
        kind: asked.selectors.kind.clone(),
        work_process: asked.pattern.clone(),
        instance: asked.selectors.instance.clone(),
        sort: asked.sort.clone(),
        order: asked.order.clone(),
    }
}

/// List what `asked` selects over `surface`, or open the Instance it names.
pub fn over(
    surface: &dyn OperatorSurface,
    asked: &NounAsk,
    json: bool,
    to: &mut Writers<'_>,
) -> i32 {
    let lists = surface.work_process_instances();
    let (asking, now) = (query(asked), observe::now_unix_nanos());
    let ordered = match asking.ordered(&lists, now) {
        Ok(ordered) => ordered,
        Err(refused) => return noun::refused(&refused, json, to.error),
    };
    let chosen = asking.apply(&lists, now).unwrap_or_default();
    let source = surface.source();
    if let Some(id) = asked.selectors.instance.as_deref() {
        return opened(&chosen, id, (json, now), to);
    }
    if json {
        crate::say(to.output, &document(&source, &chosen, now));
        return 0;
    }
    if chosen.is_empty() {
        crate::say(
            to.output,
            &format!(
                "No Work Process, Receive Location or Send Location runs at or beneath where it \
                 was asked — {source}"
            ),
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

/// One Definition's count of Instances, and the Messages that failed in
/// its queue.
fn queued(list: &WorkProcessInstances, to: &mut Writers<'_>) {
    crate::say(
        to.output,
        &format!(
            "{} {} {}: {} Instance(s), {} failed in its queue",
            list.node,
            kind_name(list.kind),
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
                "  retry or dismiss: xmip message {} --retry --location {}",
                first.journey, list.node
            ),
        );
    }
}

fn row(list: &WorkProcessInstances, one: &WorkProcessInstance, now: i64) -> Vec<String> {
    vec![
        InstanceHeading::listed(list, one).shown,
        scope_tree::node(&list.node).to_string(),
        one.state.clone(),
        time::to_the_second(one.started_unix_nanos),
        english::lasted(duration_nanos(one, now)),
        one.waits_for.clone(),
        one.until_unix_nanos
            .map_or_else(String::new, time::round_trip),
        pairs(&one.correlations),
        pairs(&one.values),
        InstancePath::of(&one.path).shown,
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
    let found = chosen.iter().find_map(|list| {
        list.instances
            .iter()
            .find(|one| one.instance == id)
            .map(|one| (list, one))
    });
    let Some((list, one)) = found else {
        crate::say(
            to.error,
            &format!("REFUSED: no Instance {id} is among the Instances listed here."),
        );
        return 1;
    };
    if json {
        let text = Json::document(|json| {
            json.string("node", &list.node);
            json.string("kind", list.kind.word());
            json.string("kind_name", kind_name(list.kind));
            json.string("work_process", &list.work_process);
            json.object("instance", |json| instance(json, list, one, now));
        });
        crate::say(to.output, &text);
        return 0;
    }
    let say = |to: &mut Writers<'_>, line: String| crate::say(to.output, &line);
    // A text surface has no tooltip: what each part of the heading is,
    // beside it, and each step of the path beneath it.
    let heading = InstanceHeading::listed(list, one);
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
                "  retry or dismiss: xmip message {} --retry --location {}",
                one.failed_by, list.node
            ),
        );
    }
    say(
        to,
        format!("  correlation: {}", or_none(&pairs(&one.correlations))),
    );
    say(to, format!("  values: {}", or_none(&pairs(&one.values))));
    let path = InstancePath::of(&one.path);
    say(to, format!("  path: {}", or_none(&path.shown)));
    let steps: Vec<Vec<String>> = one
        .path
        .iter()
        .map(|hop| {
            vec![
                time::round_trip(hop.at_unix_nanos),
                instance_path::said(hop),
                hop.message.clone(),
            ]
        })
        .collect();
    text_table::write(to.output, "    ", &steps);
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
                    json.string("kind", list.kind.word());
                    json.string("kind_name", kind_name(list.kind));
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
    let (heading, path) = (
        InstanceHeading::listed(list, one),
        InstancePath::of(&one.path),
    );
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
