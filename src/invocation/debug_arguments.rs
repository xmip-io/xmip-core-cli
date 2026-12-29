//! What `debug` asks: the debugger with its breakpoints and the Journeys
//! paused at them, waited on for the next with `--wait`; one paused Journey
//! opened, its identifier the argument, `--section` and `--page` choosing
//! which of its content; or a breakpoint set, its scope the argument with
//! `--set`, its Expression, first hit, Journey and `--all` options.

use std::borrow::Cow;

use crate::command::Command;
use crate::invocation::Refused;

/// The options of `debug` that take a value.
const VALUED: [&str; 5] = [
    "--expression",
    "--from-hit",
    "--journey",
    "--section",
    "--page",
];

/// Its options that are a flag.
const FLAGS: [&str; 2] = ["--all", "--wait"];

/// What a line asks of `debug`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DebugAsk {
    /// The Expression a Message's properties must hold to pause.
    pub expression: Option<String>,
    /// The first hit that pauses; 0 for the first.
    pub from_hit: u64,
    /// Whether every Journey that reaches the breakpoint pauses.
    pub all: bool,
    /// The only Journey the breakpoint is for.
    pub journey: Option<String>,
    pub section: u32,
    pub page: u32,
    /// Whether the next Journey to pause is waited for.
    pub wait: bool,
    /// Whether the argument is the scope of a breakpoint to set.
    pub set: bool,
}

/// Whether `option` is one of `debug`'s own.
#[must_use]
pub fn owns(option: &str) -> bool {
    VALUED.contains(&option) || FLAGS.contains(&option)
}

/// Take the option at `index`: `None` where it is none of `debug`'s; else
/// `Some`, with why where its value is missing or no whole number.
pub fn take(
    args: &[&str],
    index: &mut usize,
    ask: &mut Option<DebugAsk>,
) -> Option<Result<(), Refused>> {
    let option = args[*index];
    if !owns(option) {
        return None;
    }
    let ask = ask.get_or_insert_with(DebugAsk::default);
    match option {
        "--all" => ask.all = true,
        "--wait" => ask.wait = true,
        _ => {
            let value = args
                .get(*index + 1)
                .copied()
                .filter(|value| !value.trim().is_empty());
            if let Some(refused) = valued(option, value, ask) {
                return Some(Err(refused));
            }
            *index += 1;
        }
    }
    Some(Ok(()))
}

fn valued(option: &str, value: Option<&str>, ask: &mut DebugAsk) -> Option<Refused> {
    let needs = |what: &str| Some(Refused::from(format!("{option} needs {what}.")));
    let Some(value) = value else {
        return needs("a value");
    };
    let whole = "a whole number";
    match option {
        "--expression" => ask.expression = Some(value.to_string()),
        "--journey" => ask.journey = Some(value.to_string()),
        "--from-hit" => match value.parse() {
            Ok(hit) => ask.from_hit = hit,
            Err(_unread) => return needs(whole),
        },
        _ => match value.parse() {
            Ok(place) if option == "--section" => ask.section = place,
            Ok(place) => ask.page = place,
            Err(_unread) => return needs(whole),
        },
    }
    None
}

/// What the line asks of `debug`, from its argument, `named` or not, what
/// its options `asked`, whether it sets (`--set`) and whether it acts.
///
/// # Errors
///
/// An option of a breakpoint with no `--set`; `--set` naming no scope, or
/// beside an act; `--wait` beside anything else.
pub fn ask(
    asked: Option<DebugAsk>,
    (named, set, acts): (bool, bool, bool),
) -> Result<DebugAsk, Refused> {
    let ask = DebugAsk {
        set,
        ..asked.unwrap_or_default()
    };
    let breakpoint =
        ask.expression.is_some() || ask.from_hit > 0 || ask.journey.is_some() || ask.all;
    let opens = ask.section > 0 || ask.page > 0;
    let refused = if set && (!named || acts || opens || ask.wait) {
        "'debug <scope> --set' sets a breakpoint: name a Subscription's scope, with --expression, \
         --from-hit, --journey or --all and nothing else."
    } else if breakpoint && !set {
        "--expression, --from-hit, --journey and --all are a breakpoint's: 'debug <scope> --set'."
    } else if opens && (!named || acts) {
        "--section and --page choose what 'debug <journey>' opens."
    } else if ask.wait && (named || acts) {
        "--wait waits for the next Journey to pause: 'debug --wait'."
    } else {
        return Ok(ask);
    };
    Err(Refused::from(refused))
}

/// The refusal of `option` on `command`, where it is `debug`'s alone.
#[must_use]
pub fn stray(command: Command, option: &str) -> Option<Refused> {
    (command != Command::Debug && owns(option)).then(|| Refused::Applies {
        option: Cow::Owned(option.to_string()),
        to: "'debug'",
    })
}
