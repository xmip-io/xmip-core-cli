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

use std::borrow::Cow;
use std::fmt::{self, Display};

use action::ActionId;
use observe::{WorkProcessInstance, WorkProcessInstances};
use operate::surface::OperatorSurface;
use operate::surface::english;
use operate::surface::instance_heading::InstanceHeading;
use operate::surface::instance_query::{InstanceQuery, duration_nanos};
use operate::surface::scope_tree;

use crate::command::joined;
use crate::command::noun;
use crate::command::noun::acting::{self, Selected};
use crate::invocation::NounAsk;
use crate::json::Json;
use crate::run::Writers;
use crate::say;
use crate::text_table;
use crate::time;

mod document;

pub use document::document;
use document::instance;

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
    let (ordered, chosen) = match asking
        .ordered(&lists, now)
        .and_then(|ordered| asking.apply(&lists, now).map(|chosen| (ordered, chosen)))
    {
        Ok(both) => both,
        Err(refused) => return noun::refused(&refused, json, to.error),
    };
    let instance = asked.selectors.instance.as_deref();
    if let Some(action) = act {
        return acted(surface, (&chosen, instance), action, (who, yes, json), to);
    }
    let source = surface.source();
    if let Some(id) = instance {
        return opened(&chosen, id, (json, now), to);
    }
    if json {
        say(to.output, &document(&source, &chosen, now));
        return 0;
    }
    if chosen.is_empty() {
        say(
            to.output,
            &format_args!("No Work Process runs at or beneath where it was asked — {source}"),
        );
        return 0;
    }
    if !ordered.is_empty() {
        let mut rows = Vec::with_capacity(ordered.len() + 1);
        rows.push(HEADINGS.map(Cow::Borrowed));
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
    say(
        to.error,
        &format_args!("REFUSED: no Instance {id} is among the Instances listed here."),
    );
    1
}

/// One Work Process's count of Instances, and the Messages that failed in
/// its queue.
fn queued(list: &WorkProcessInstances, to: &mut Writers<'_>) {
    say(
        to.output,
        &format_args!(
            "{} Work Process {}: {} Instance(s), {} failed in its queue",
            list.node,
            list.work_process,
            list.instances.len(),
            list.failed_count
        ),
    );
    for failed in &list.failed {
        say(
            to.output,
            &format_args!(
                "  FAILED  {}  place {}  {}",
                failed.journey, failed.sequence, failed.reason
            ),
        );
    }
    if let Some(first) = list.failed.first() {
        say(
            to.output,
            &format_args!(
                "  resume or dismiss: xmip message {} --location {} --act resume|dismiss",
                first.journey, list.node
            ),
        );
    }
}

// One Instance as a row: what it holds is borrowed, what is worded is
// owned, as a cell is measured before it is written.
fn row<'a>(
    list: &'a WorkProcessInstances,
    one: &'a WorkProcessInstance,
    now: i64,
) -> [Cow<'a, str>; 10] {
    [
        Cow::Owned(InstanceHeading::work_process(list, one).shown),
        Cow::Borrowed(scope_tree::node(&list.node)),
        Cow::Borrowed(one.state.as_str()),
        Cow::Owned(time::to_the_second(one.started_unix_nanos).to_string()),
        Cow::Owned(english::lasted(duration_nanos(one, now))),
        Cow::Borrowed(one.waits_for.as_str()),
        one.until_unix_nanos.map_or(Cow::Borrowed(""), |due| {
            Cow::Owned(time::round_trip(due).to_string())
        }),
        Cow::Owned(pairs(&one.correlations).to_string()),
        Cow::Owned(pairs(&one.values).to_string()),
        Cow::Owned(one.turns.to_string()),
    ]
}

/// Name and value pairs as one cell: `name value, name value`.
fn pairs(pairs: &[[String; 2]]) -> impl Display + '_ {
    let each = pairs
        .iter()
        .map(|[name, value]| fmt::from_fn(move |f| write!(f, "{name} {value}")));
    joined(each, ", ")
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
        say(to.output, &text);
        return 0;
    }
    let output = &mut *to.output;
    // A text surface has no tooltip: what each part of the heading is,
    // beside it.
    let heading = InstanceHeading::work_process(list, one);
    say(
        output,
        &format_args!("{} on {}: {}", heading.shown, list.node, one.state),
    );
    say(output, &format_args!("  ({})", heading.title));
    say(
        output,
        &format_args!(
            "  started {}, ran {}",
            time::round_trip(one.started_unix_nanos),
            english::lasted(duration_nanos(one, now))
        ),
    );
    if !one.waits_for.is_empty() {
        let until = fmt::from_fn(|f| match one.until_unix_nanos {
            Some(due) => write!(f, " until {}", time::round_trip(due)),
            None => Ok(()),
        });
        say(
            output,
            &format_args!("  waits for a {}{until}", one.waits_for),
        );
    }
    if !one.code.is_empty() {
        say(
            output,
            &format_args!("  threw {}: {}", one.code, one.reason),
        );
        say(
            output,
            &format_args!(
                "  resume or dismiss: xmip message {} --location {} --act resume|dismiss",
                one.failed_by, list.node
            ),
        );
    }
    say(
        output,
        &format_args!("  correlation: {}", or_none(&one.correlations)),
    );
    say(output, &format_args!("  values: {}", or_none(&one.values)));
    say(output, &format_args!("  turns: {}", one.turns));
    say(output, "  history:");
    if one.earlier > 0 {
        say(output, &format_args!("    ({} earlier)", one.earlier));
    }
    let rows: Vec<[Cow<'_, str>; 4]> = one
        .history
        .iter()
        .map(|entry| {
            [
                Cow::Owned(time::round_trip(entry.at_unix_nanos).to_string()),
                Cow::Borrowed(entry.what.as_str()),
                Cow::Borrowed(entry.message.as_str()),
                Cow::Borrowed(entry.journey.as_str()),
            ]
        })
        .collect();
    text_table::write(output, "    ", &rows);
    0
}

// The pairs as one line, or `none` where there are none.
fn or_none(given: &[[String; 2]]) -> impl Display + '_ {
    fmt::from_fn(move |f| {
        if given.is_empty() {
            f.write_str("none")
        } else {
            pairs(given).fmt(f)
        }
    })
}
