//! A Report opened, as text: the tally and a row per thing it presents, or
//! one in full, each word the runtime's.

use std::fmt::{self, Display};
use std::io::Write;

use serde_json::Value;

use super::{list, text};
use crate::command::joined;
use crate::say;
use crate::text_table;

// A Report opened: the tally and a row per thing it presents, or one in
// full, each word the runtime's — what was done, what a row and its detail
// are called; what it did not answer is left out, never shown as nothing
// found.
pub(super) fn write(answer: &Value, output: &mut dyn Write) {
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
