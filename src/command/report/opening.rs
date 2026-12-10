//! A Report opened, as text: the tally and a row per thing it presents, or
//! one in full, each word the runtime's.

use std::io::Write;

use serde_json::Value;

use super::{list, text};
use crate::say;
use crate::text_table;

// A Report opened: the tally and a row per thing it presents, or one in
// full, each word the runtime's — what was done, what a row and its detail
// are called; what it did not answer is left out, never shown as nothing
// found.
pub(super) fn write(answer: &Value, output: &mut dyn Write) {
    let title = Some(text(answer, "title"))
        .filter(|title| !title.is_empty())
        .unwrap_or(text(answer, "report"));
    let took = answer["took_ms"].as_i64().unwrap_or(0);

    say(
        output,
        &format!(
            "{title} — node {}, {} in {took} ms, nothing changed",
            text(answer, "node"),
            text(answer, "done")
        ),
    );

    if let Some(one) = answer.get("full").filter(|one| one.is_object()) {
        say(
            output,
            &format!(
                "{} ({}): {}",
                text(one, "name"),
                text(one, "detail"),
                text(one, "state")
            ),
        );
        say(output, &format!("  {}", text(one, "says")));
        let behind: Vec<String> = list(one, "behind").iter().map(behind_said).collect();
        let actions: Vec<String> = list(one, "actions").iter().map(action_said).collect();
        said(output, "behind it", &behind);
        said(output, "actions", &actions);
        return;
    }

    let tally: Vec<String> = list(answer, "tally")
        .iter()
        .map(|count| {
            format!(
                "{} {}",
                text(count, "state"),
                count["count"].as_i64().unwrap_or(0)
            )
        })
        .collect();
    if !tally.is_empty() {
        say(output, &format!("  {}", tally.join(", ")));
    }

    let rows = list(answer, "rows");
    if !rows.is_empty() {
        say(output, "");
        let mut table = vec![vec![
            "state".to_string(),
            text(answer, "row").to_string(),
            text(answer, "detail").to_string(),
        ]];
        table.extend(rows.iter().map(|row| {
            vec![
                text(row, "state").to_string(),
                text(row, "name").to_string(),
                text(row, "detail").to_string(),
            ]
        }));
        text_table::write(output, "  ", &table);
    }
}

// What stands behind a requirement: its kind, then each other field's
// value.
fn behind_said(behind: &Value) -> String {
    let fields: Vec<String> = behind
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(name, _)| name.as_str() != "kind")
        .map(|(_, value)| {
            value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_string)
        })
        .collect();
    format!("{}: {}", text(behind, "kind"), fields.join(" "))
}

// An action that closes a requirement, with its setting where it names one.
fn action_said(action: &Value) -> String {
    match action["setting"].as_str() {
        Some(setting) => format!(
            "{} {setting}: {}",
            text(action, "kind"),
            text(action, "says")
        ),
        None => format!("{}: {}", text(action, "kind"), text(action, "says")),
    }
}

fn said(output: &mut dyn Write, heading: &str, said: &[String]) {
    if said.is_empty() {
        return;
    }
    say(output, &format!("  {heading}:"));
    for each in said {
        say(output, &format!("    {each}"));
    }
}
