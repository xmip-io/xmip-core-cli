//! `xmip report [name]`: every Report in one list, Xmip's own and each one a
//! module adds, each saying whether it is quick — it presents data that
//! already exists — or presents what a Quest probes first; one shown with
//! the command that presents it or how it is opened; and one opened, read
//! or its Quest probing a node's configuration (ADR-0072, amendments
//! 2026-11-10 and 2026-12-09). The list, each entry's kind, what an opening
//! finds, every word a row and its detail are called and every refusal are
//! the runtime's (`runtime::report`), each opening audited by it — a probe
//! as `quest.probe`, a read as `report.read` — under program `xmip`, where
//! this executable's records go, and each probe read back from there.
//! `--json` is the runtime's document whole.

use std::fmt::{self, Display};
use std::io::Write;
use std::path::{Path, PathBuf};

use audit_file::FileSink;
use runtime::report::Unanswered;
use serde_json::{Value, json};
use xaudit::program_audit::ProgramAudit;

use crate::command::joined;
use crate::command_audit::PROGRAM;
use crate::invocation::Invocation;
use crate::invocation::report_arguments::ReportAsk;
use crate::json::Json;
use crate::text_table;
use crate::{say, surface_open};

/// This surface's command for each reader of the header a quick Report
/// names: the one place a quick entry is opened.
const PRESENTING: [(&str, &str); 4] = [
    (abi::operate::audit::AUDIT_READ_ENTRYPOINT, "xmip audit"),
    (
        abi::operate::dead_message::DEAD_MESSAGES_ENTRYPOINT,
        "xmip dead-messages",
    ),
    (
        abi::operate::subscription::SUBSCRIPTIONS_ENTRYPOINT,
        "xmip subscriptions",
    ),
    (abi::operate::publication::READ_ENTRYPOINT, "xmip list"),
];

/// Where a program's records go: its name and its audit directory, `None`
/// for the one the capability decides.
#[derive(Debug)]
pub struct Audited<'a> {
    pub program: &'a str,
    pub directory: Option<PathBuf>,
}

/// Answer the line's `report`, audited where this executable's records go.
pub fn run(invocation: &Invocation, output: &mut dyn Write, error: &mut dyn Write) -> i32 {
    let audited = Audited {
        program: PROGRAM,
        directory: surface_open::audit_directory(&surface_open::document()),
    };
    let unasked;
    let asked = if let Some(asked) = &invocation.report {
        asked
    } else {
        unasked = ReportAsk::default();
        &unasked
    };

    answer(asked, &audited, invocation.json, output, error)
}

/// Answer `asked`, each probe audited as `audited` says: exit 0, or 1 with
/// the runtime's refusal.
pub fn answer(
    asked: &ReportAsk,
    audited: &Audited<'_>,
    json: bool,
    output: &mut dyn Write,
    error: &mut dyn Write,
) -> i32 {
    let directory = audited
        .directory
        .as_deref()
        .map_or_default(|path| path.display().to_string());
    let said = if let Some(configuration) = &asked.configuration {
        let mut arguments = json!({
            "report": asked.name,
            "configuration": configuration,
            "program": audited.program,
            "directory": directory,
        });
        for (name, value) in [
            ("parameter", &asked.parameter),
            ("row", &asked.row),
            ("node", &asked.node),
        ] {
            if let Some(value) = value.as_deref().filter(|value| !value.trim().is_empty()) {
                arguments[name] = json!(value);
            }
        }
        ask("open", &arguments).map(|text| (text, Opened::Open))
    } else {
        let mut arguments = json!({ "directory": directory });
        if !asked.name.is_empty() {
            arguments["report"] = json!(asked.name);
        }
        let opened = if asked.name.is_empty() {
            Opened::Listed
        } else {
            Opened::Shown
        };
        ask("list", &arguments).map(|text| (text, opened))
    };

    let (text, opened) = match said {
        Ok(said) => said,
        // Refused or failed: the runtime's one sentence says which.
        Err(Unanswered::Refused(refused) | Unanswered::Failed(refused)) => {
            if json {
                say(
                    error,
                    &Json::document(|json| json.string("refused", &refused)),
                );
            } else {
                say(error, &refused);
            }
            return 1;
        }
    };

    if json {
        say(output, &text);
        return 0;
    }

    // The runtime's answer is its own document, JSON always: one that did
    // not read would present nothing, as an empty answer does.
    let answer: Value = serde_json::from_str(&text).unwrap_or_default();
    match opened {
        Opened::Listed => listed(&answer, output),
        Opened::Shown => shown(&answer, output),
        Opened::Open => open(&answer, output),
    }
    0
}

/// Which answer the runtime gave.
#[derive(Clone, Copy)]
enum Opened {
    Listed,
    Shown,
    Open,
}

// The runtime's answer to `act`, over Xmip's own Reports carried into it
// first as every surface's library carries them (`operate::reports`), its
// records audited under the program the arguments name, where they say.
fn ask(act: &str, arguments: &Value) -> Result<String, Unanswered> {
    let audit =
        |program: &str, stated: Option<&Path>| ProgramAudit::new(program, FileSink::stated(stated));

    operate::reports::carried();
    runtime::report::act(act, &arguments.to_string(), usize::MAX, &audit)
}

// Every Report, the kinds' words first.
fn listed(answer: &Value, output: &mut dyn Write) {
    let entries = list(answer, "reports");

    say(
        output,
        &format_args!("{} Report(s), each one of:", entries.len()),
    );
    let words: Vec<[&str; 2]> = list(answer, "kinds")
        .iter()
        .map(|kind| [text(kind, "name"), text(kind, "meaning")])
        .collect();
    text_table::write(output, "  ", &words);
    say(output, "");

    let mut rows = Vec::with_capacity(entries.len() + 1);
    rows.push(["kind", "report", "expect", "covers"]);
    rows.extend(entries.iter().map(|entry| {
        [
            kind_of(answer, entry, "name"),
            text(entry, "name"),
            text(entry, "expect"),
            text(entry, "covers"),
        ]
    }));
    text_table::write(output, "  ", &rows);
    unread(answer, output);
}

// One entry, as the runtime listed it alone: what it is, and how it is
// opened.
fn shown(answer: &Value, output: &mut dyn Write) {
    let Some(entry) = list(answer, "reports").first() else {
        return;
    };
    let name = text(entry, "name");

    say(
        output,
        &format_args!(
            "{name} — {}: {}",
            kind_of(answer, entry, "name"),
            kind_of(answer, entry, "meaning")
        ),
    );
    say(output, &format_args!("  {}", text(entry, "covers")));
    if let Some(expect) = entry["expect"].as_str() {
        say(output, &format_args!("  Expect: {expect}"));
    }
    if let Some(reader) = entry["read_by"].as_str() {
        match PRESENTING.iter().find(|(read, _)| *read == reader) {
            Some((_, command)) => say(output, &format_args!("  Presented by: {command}")),
            None => say(
                output,
                &format_args!("  Read by {reader}, which this command line does not present."),
            ),
        }
    }
    let parameter = entry["parameter"].as_object().map(|_| &entry["parameter"]);
    if let Some(parameter) = parameter {
        say(
            output,
            &format_args!(
                "  {}: {}",
                text(parameter, "name"),
                joined(strings(parameter, "choices"), ", ")
            ),
        );
    }
    if !list(entry, "levels").is_empty() {
        let choice = fmt::from_fn(|f| match parameter {
            Some(named) => write!(f, " --parameter <{}>", text(named, "name")),
            None => Ok(()),
        });
        say(
            output,
            &format_args!("  Levels: {}", joined(strings(entry, "levels"), "; ")),
        );
        say(
            output,
            &format_args!(
                "  Open it: xmip report \"{name}\" --configuration <path> [--node <node>]{choice} \
                 [--row <{}>]",
                text(entry, "row")
            ),
        );
    }
    unread(answer, output);
}

// A Report opened: the tally and a row per thing it presents, or one in
// full, each word the runtime's — what was done, what a row and its detail
// are called; what it did not answer is left out, never shown as nothing
// found.
fn open(answer: &Value, output: &mut dyn Write) {
    let title = Some(text(answer, "title"))
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| text(answer, "report"));
    let took = answer["took_ms"].as_i64().unwrap_or(0);

    say(
        output,
        &format_args!(
            "{title} — node {}, {} in {took} ms, nothing changed",
            text(answer, "node"),
            text(answer, "done")
        ),
    );

    if let Some(one) = answer.get("full").filter(|one| one.is_object()) {
        say(
            output,
            &format_args!(
                "{} ({}): {}",
                text(one, "name"),
                text(one, "detail"),
                text(one, "state")
            ),
        );
        say(output, &format_args!("  {}", text(one, "says")));
        said(
            output,
            "behind it",
            list(one, "behind").iter().map(behind_said),
        );
        said(
            output,
            "actions",
            list(one, "actions").iter().map(action_said),
        );
        return;
    }

    let tally = list(answer, "tally");
    if !tally.is_empty() {
        let counted = tally.iter().map(|count| {
            fmt::from_fn(move |f| {
                write!(
                    f,
                    "{} {}",
                    text(count, "state"),
                    count["count"].as_i64().unwrap_or(0)
                )
            })
        });
        say(output, &format_args!("  {}", joined(counted, ", ")));
    }

    let rows = list(answer, "rows");
    if !rows.is_empty() {
        say(output, "");
        let mut table = Vec::with_capacity(rows.len() + 1);
        table.push(["state", text(answer, "row"), text(answer, "detail")]);
        table.extend(
            rows.iter()
                .map(|row| [text(row, "state"), text(row, "name"), text(row, "detail")]),
        );
        text_table::write(output, "  ", &table);
    }
}

// What stands behind a requirement: its kind, then each other field's
// value, a text as it is and anything else as JSON writes it.
fn behind_said(behind: &Value) -> impl Display + '_ {
    let values = behind
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(name, _)| name.as_str() != "kind")
        .map(|(_, value)| {
            fmt::from_fn(move |f| match value.as_str() {
                Some(said) => f.write_str(said),
                None => Display::fmt(value, f),
            })
        });
    let values = joined(values, " ");

    fmt::from_fn(move |f| write!(f, "{}: {values}", text(behind, "kind")))
}

// An action that closes a requirement, with its setting where it names one.
fn action_said(action: &Value) -> impl Display + '_ {
    fmt::from_fn(move |f| match action["setting"].as_str() {
        Some(setting) => write!(
            f,
            "{} {setting}: {}",
            text(action, "kind"),
            text(action, "says")
        ),
        None => write!(f, "{}: {}", text(action, "kind"), text(action, "says")),
    })
}

// Each of `said` beneath `heading`; nothing where there is none.
fn said(output: &mut dyn Write, heading: &str, said: impl Iterator<Item = impl Display>) {
    let mut said = said.peekable();
    if said.peek().is_none() {
        return;
    }
    say(output, &format_args!("  {heading}:"));
    for each in said {
        say(output, &format_args!("    {each}"));
    }
}

// Why each Quest's last probe could not be read, where it could not.
fn unread(answer: &Value, output: &mut dyn Write) {
    if let Some(unread) = answer["unread"].as_str() {
        say(output, "");
        say(output, &format_args!("  {unread}"));
    }
}

// The words of an entry's kind, as the list words it.
fn kind_of<'v>(answer: &'v Value, entry: &Value, word: &str) -> &'v str {
    list(answer, "kinds")
        .iter()
        .find(|kind| kind["kind"] == entry["kind"])
        .map_or("", |kind| text(kind, word))
}

// The array `name` of `value`, borrowed; none where it is no array.
fn list<'v>(value: &'v Value, name: &str) -> &'v [Value] {
    value[name].as_array().map_or_default(Vec::as_slice)
}

// The texts of the array `name` of `value`; empty for one that is none.
fn strings<'v>(value: &'v Value, name: &str) -> impl Iterator<Item = &'v str> + Clone + use<'v> {
    list(value, name)
        .iter()
        .map(|one| one.as_str().unwrap_or_default())
}

fn text<'v>(value: &'v Value, name: &str) -> &'v str {
    value[name].as_str().unwrap_or_default()
}
