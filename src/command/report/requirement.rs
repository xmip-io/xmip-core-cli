//! One requirement in full, as `xmip report <name> --configuration <path>
//! --row <requirement>` shows it: its state and what the runtime says of it,
//! what stands behind it and the actions that close it.

use std::io::Write;

use serde_json::Value;

use super::{list, text};
use crate::say;

/// `one`, the requirement a probe opened in full.
pub(super) fn write(one: &Value, output: &mut dyn Write) {
    say(
        output,
        &format!(
            "{} ({}): {}",
            text(one, "name"),
            text(one, "citation"),
            text(one, "state")
        ),
    );
    say(output, &format!("  {}", text(one, "says")));
    let behind: Vec<String> = list(one, "behind").iter().map(behind_said).collect();
    let actions: Vec<String> = list(one, "actions").iter().map(action_said).collect();
    said(output, "behind it", &behind);
    said(output, "actions", &actions);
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
