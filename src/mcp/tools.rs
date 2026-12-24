//! The read commands as MCP tools, named by their word on the line, each
//! taking its options without the dashes as arguments. No act is a tool:
//! `pause`, `resume`, the nouns' acts and `--who` are not arguments, and
//! `probe` is left out because loading a library runs its code. `report` is
//! one, because a Quest reads what it probes and changes nothing (ADR-0072,
//! amendment 2026-11-10).

use std::borrow::Cow;
use std::fmt;

use observe::Health;
use operate::surface::english;
use serde_json::Value;

use crate::invocation::audit_arguments::{self, VERIFY};
use crate::invocation::noun_arguments::{
    ID, INSTANCE, KIND, MESSAGE, MESSAGE_SHARED, NAME, SHARED,
};
use crate::invocation::report_arguments;
use crate::json::Json;

mod uncalled;

pub use uncalled::Uncalled;

/// A tool: its word on the line, what it answers, the name and the
/// requiredness of its one argument where it takes one, the options that
/// take a value — those it shares, then its own — the options that are a
/// flag, and whether it answers moods.
struct Tool {
    name: &'static str,
    description: &'static str,
    argument: Option<&'static str>,
    required: bool,
    valued: [&'static [&'static str]; 2],
    flags: &'static [&'static str],
    moods: bool,
}

impl Tool {
    /// The options that take a value.
    fn valued(&self) -> impl Iterator<Item = &'static str> + use<> {
        self.valued.into_iter().flatten().copied()
    }

    /// What the tool answers, and where it answers moods what each means,
    /// in the runtime's words (`observe::Health::meaning`): what a screen
    /// gives as a mood's tooltip, said once for a client that reads the
    /// mood's word alone.
    fn describe(&self, json: &mut Json) {
        if self.moods {
            json.string("description", &Moods(self.description));
        } else {
            json.string("description", self.description);
        }
    }
}

/// A description, and after it what each mood means.
struct Moods(&'static str);

impl fmt::Display for Moods {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} What each mood means:", self.0)?;
        for health in Health::ALL {
            write!(
                f,
                " {} — {}",
                english::mood(health),
                english::mood_meaning(health)
            )?;
        }
        Ok(())
    }
}

/// The options whose value is a whole number.
const COUNTED: [&str; 3] = ["--offset", "--limit", "--id"];

/// A tool that takes no option.
const fn tool(
    (name, description): (&'static str, &'static str),
    (argument, required): (Option<&'static str>, bool),
    moods: bool,
) -> Tool {
    Tool {
        name,
        description,
        argument,
        required,
        valued: [&[], &[]],
        flags: &[],
        moods,
    }
}

/// A tool over what the nodes keep, which takes options: the audit, the
/// nouns and the Reports.
const fn kept(
    (name, description): (&'static str, &'static str),
    argument: Option<&'static str>,
    valued: [&'static [&'static str]; 2],
    flags: &'static [&'static str],
) -> Tool {
    Tool {
        name,
        description,
        argument,
        required: false,
        valued,
        flags,
        moods: false,
    }
}

/// Every tool, in the order `tools/list` gives them.
static TOOLS: [Tool; 14] = [
    tool(
        ("abi", "The two boundaries this build speaks."),
        (None, false),
        false,
    ),
    tool(
        ("status", "What a Xmip status code means."),
        (Some("code"), true),
        false,
    ),
    tool(
        (
            "health",
            "Health at and beneath a scope, worst first, with the rollup and the worst leaf's \
             evidence. scope is a Xmip URI, or a wildcard over the scopes that exist (* and ?).",
        ),
        (Some("scope"), true),
        true,
    ),
    tool(
        (
            "measure",
            "The six figures at a scope: Streams, Messages, Journeys, bytes, Retrying and \
             Failed; an unpublished figure is null, never zero. Beside them, pressure: the \
             pressure on what a node bounds, each published figure by its word. The cluster \
             when no scope is named.",
        ),
        (Some("scope"), false),
        false,
    ),
    tool(
        (
            "list",
            "The direct children of a scope, one row each: its mood, its worst leaf and why, \
             its figures and pressure. The cluster when no scope is named.",
        ),
        (Some("scope"), false),
        true,
    ),
    tool(
        (
            "show",
            "One scope as a row: its mood, its worst leaf and why, its figures and pressure.",
        ),
        (Some("scope"), true),
        true,
    ),
    tool(
        (
            "validate",
            "Check a node configuration file without starting it.",
        ),
        (Some("toml"), true),
        false,
    ),
    kept(
        (
            "audit",
            "What the audit recorded, newest first; verify walks each writer's audit chain and \
             says where it breaks.",
        ),
        Some("pattern"),
        [&audit_arguments::OPTIONS, &[]],
        &[VERIFY],
    ),
    kept(
        (
            "subscriptions",
            "The Subscriptions the cluster's nodes route by.",
        ),
        Some("pattern"),
        [&SHARED, &[NAME]],
        &[],
    ),
    kept(
        (
            "event-subscriptions",
            "The Event subscriptions the cluster's nodes hold.",
        ),
        Some("pattern"),
        [&SHARED, &[ID]],
        &[],
    ),
    kept(
        (
            "dead-messages",
            "The Messages no Subscription matched, in each node's Dead Message Queue; message \
             opens one.",
        ),
        Some("pattern"),
        [&SHARED, &[MESSAGE]],
        &[],
    ),
    kept(
        (
            "message",
            "The Messages that failed at the Send Ports at or beneath location, Port by Port.",
        ),
        None,
        [&MESSAGE_SHARED, &[]],
        &[],
    ),
    kept(
        (
            "instances",
            "The Instances of each Work Process, Receive Location and Send Location the nodes at \
             or beneath location run, newest started first, or sorted by name, state, started or \
             duration: running, waiting, failed, dismissed or completed, with their values and \
             the path their Messages took, and the Messages that failed in its queue; kind \
             chooses work-process, receive-location or send-location; instance opens one with \
             its history of Messages.",
        ),
        Some("work-process"),
        [&SHARED, &[INSTANCE, KIND]],
        &[],
    ),
    kept(
        (
            "report",
            "Every Report, each quick (it presents data that already exists) or taking longer \
             (it presents what a Quest probes first); name shows one. With configuration, a \
             node's configuration or a cluster.xmip with node, a Report opened here is opened: \
             it reads the configuration, or its Quest probes it, and changes nothing. With \
             publication, the path of a publication, read crossing counts, Dependency evidence, \
             Capacity and Throughput and latency measurements from it.",
        ),
        Some("name"),
        [&report_arguments::OPTIONS, &["--node"]],
        &[],
    ),
];

/// `tools/list`'s result: every tool, its arguments' schema, and that it
/// reads and reaches nothing beyond Xmip.
pub fn write_list(json: &mut Json) {
    json.array("tools", |json| {
        for tool in &TOOLS {
            json.object_value(|json| {
                json.string("name", tool.name);
                tool.describe(json);
                json.object("inputSchema", |json| schema(json, tool));
                json.object("annotations", |json| {
                    json.boolean("readOnlyHint", true);
                    json.boolean("openWorldHint", false);
                });
            });
        }
    });
}

fn schema(json: &mut Json, tool: &Tool) {
    let typed = |json: &mut Json, name: &str, kind: &str| {
        json.object(name, |json| json.string("type", kind));
    };

    json.string("type", "object");
    json.object("properties", |json| {
        if let Some(argument) = tool.argument {
            typed(
                json,
                argument,
                if argument == "code" {
                    "integer"
                } else {
                    "string"
                },
            );
        }
        for option in tool.valued() {
            let kind = if COUNTED.contains(&option) {
                "integer"
            } else {
                "string"
            };
            typed(json, &option[2..], kind);
        }
        for flag in tool.flags {
            typed(json, &flag[2..], "boolean");
        }
    });
    if tool.required {
        json.array("required", |json| {
            json.string_value(tool.argument.unwrap_or_default());
        });
    }
    json.boolean("additionalProperties", false);
}

/// The line the tool `name` called with `arguments` types, `after`
/// following it: the session's surface. Each word is borrowed
/// from the call, a number alone written out.
///
/// # Errors
///
/// A name that is no tool, arguments that are no object, an argument the
/// tool does not take or of another kind, or a required argument missing.
pub fn line<'v>(
    name: &str,
    arguments: Option<&'v Value>,
    after: &[&'v str],
) -> Result<Vec<Cow<'v, str>>, Uncalled> {
    let Some(tool) = TOOLS.iter().find(|each| each.name == name) else {
        return Err(Uncalled::NoTool(name.to_string()));
    };

    let given = match arguments {
        None | Some(Value::Null) => None,
        Some(Value::Object(given)) => Some(given),
        Some(_) => return Err(Uncalled::NoObject),
    };
    let mut line = Vec::with_capacity(1 + 2 * given.map_or(0, serde_json::Map::len) + after.len());
    line.push(Cow::Borrowed(tool.name));
    let mut argued = false;

    for (named, value) in given.into_iter().flatten() {
        if Some(named.as_str()) == tool.argument {
            let code = named == "code";
            match word(value, code) {
                Some(word) if code || !word.starts_with('-') => line.insert(1, word),
                _ => {
                    return Err(Uncalled::Argument {
                        named: named.clone(),
                        counted: code,
                    });
                }
            }
            argued = true;
        } else if let Some(option) = option_named(tool.valued(), named) {
            let counted = COUNTED.contains(&option);
            let Some(value) = word(value, counted) else {
                return Err(Uncalled::Kind {
                    named: named.clone(),
                    counted,
                });
            };
            line.extend([Cow::Borrowed(option), value]);
        } else if let Some(flag) = option_named(tool.flags.iter().copied(), named) {
            match value {
                Value::Bool(true) => line.push(Cow::Borrowed(flag)),
                Value::Bool(false) => {}
                _ => return Err(Uncalled::Flag(named.clone())),
            }
        } else {
            return Err(Uncalled::Foreign {
                named: named.clone(),
                tool: tool.name,
            });
        }
    }

    if tool.required && !argued {
        return Err(Uncalled::Missing {
            tool: tool.name,
            argument: tool.argument.unwrap_or_default(),
        });
    }

    line.extend(after.iter().copied().map(Cow::Borrowed));
    Ok(line)
}

// The option of `options` an argument `named` stands for: its name after
// the dashes.
fn option_named(
    options: impl IntoIterator<Item = &'static str>,
    named: &str,
) -> Option<&'static str> {
    options
        .into_iter()
        .find(|option| option.strip_prefix("--") == Some(named))
}

// A value as the line types it: text as it is, borrowed, a whole number in
// digits; none where it is of another kind.
fn word(value: &Value, counted: bool) -> Option<Cow<'_, str>> {
    match (value, counted) {
        (Value::String(text), false) => Some(Cow::Borrowed(text)),
        (Value::Number(number), true) => {
            number.as_i64().map(|number| Cow::Owned(number.to_string()))
        }
        _ => None,
    }
}
