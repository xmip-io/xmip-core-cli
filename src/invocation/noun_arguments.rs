//! What the lists of objects a node publishes share on the line:
//! `event-subscriptions`, `subscriptions`, `dead-messages` and `message`, a
//! Work Process's `instances`, and a node's `secret`. The action — `--act
//! <action>`, its word looked up on the type of the objects the list holds
//! (`xmip-core-action`; ADR-0052, amendment 2026-12-09: an action belongs to
//! the type of an object, never to a list) — previewed, and taken with
//! `--yes`; `--set`, a secret's; each list's own selector, `--id`,
//! `--name`, `--message`, or `--instance` and `--kind`; and which of
//! audit's words each takes.

use action::ActionId;
use action::{Action, Actionable, ObjectType};
use observe::{DeadMessage, EventSubscription, FailedMessage, Subscription};

use crate::command::Command;

/// The option that names an action, its word after it.
pub const ACT: &str = "--act";

/// The option that takes a previewed action.
pub const YES: &str = "--yes";

/// The option that sets a secret.
pub const SET: &str = "--set";

/// Where `--act` applies, as a refusal names them.
const LISTS: &str = "'event-subscriptions', 'subscriptions', 'dead-messages', 'message' and \
                     'instances'";

/// The query options every noun shares with `audit`.
pub const SHARED: [&str; 3] = ["--location", "--sort", "--order"];

/// What a failed Message's list takes of audit's options.
pub const MESSAGE_SHARED: [&str; 3] = ["--location", "--offset", "--limit"];

/// What `secret` takes of audit's options.
pub const SECRET_SHARED: [&str; 1] = ["--location"];

/// What `database` takes of audit's options.
pub const DATABASE_SHARED: [&str; 2] = ["--from", "--to"];

/// Each noun's own option.
pub const ID: &str = "--id";
pub const NAME: &str = "--name";
pub const MESSAGE: &str = "--message";
pub const INSTANCE: &str = "--instance";
pub const KIND: &str = "--kind";

/// What a noun's selectors hold.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selectors {
    pub id: Option<u64>,
    pub name: Option<String>,
    pub message: Option<String>,
    /// The Instance `instances` opens, by its identifier.
    pub instance: Option<String>,
    /// The kind `--kind` names: of the Instances `instances` lists, by the
    /// runtime's word, or of the secret `secret` sets.
    pub kind: Option<String>,
}

/// Take a noun's own option at `index` into `selectors`: `None` where it is
/// none of them; else `Some`, with why the line cannot be obeyed where its
/// value is missing.
pub fn take_selector(
    args: &[String],
    index: &mut usize,
    selectors: &mut Selectors,
) -> Option<Result<(), String>> {
    let option = args[*index].as_str();
    let next = args.get(*index + 1);

    let taken = match option {
        ID => match next.and_then(|value| digits(value)) {
            Some(number) => {
                selectors.id = Some(number);
                Ok(())
            }
            None => Err("--id needs an Event subscription's number.".to_string()),
        },
        NAME | MESSAGE | INSTANCE | KIND => match next.filter(|value| !value.trim().is_empty()) {
            Some(value) if option == NAME => {
                selectors.name = Some(value.clone());
                Ok(())
            }
            Some(value) if option == INSTANCE => {
                selectors.instance = Some(value.clone());
                Ok(())
            }
            Some(value) if option == KIND => {
                selectors.kind = Some(value.clone());
                Ok(())
            }
            Some(value) => {
                selectors.message = Some(value.clone());
                Ok(())
            }
            None if option == NAME => Err("--name needs a Subscription's name.".to_string()),
            None if option == INSTANCE => {
                Err("--instance needs an Instance's identifier.".to_string())
            }
            None if option == KIND => Err("--kind needs a kind: of an Instance, work-process, \
                 receive-location or send-location; of a secret, password, key or certificate."
                .to_string()),
            None => Err("--message needs a Message's identifier.".to_string()),
        },
        _ => return None,
    };

    if taken.is_ok() {
        *index += 1;
    }
    Some(taken)
}

// A whole number with no sign, no space and no separator.
fn digits(text: &str) -> Option<u64> {
    (!text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

/// What a line asks to do to what it lists: the action's word, whether it
/// is taken or only previewed, and whether a secret is set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Acting {
    pub act: Option<String>,
    pub yes: bool,
    pub set: bool,
}

/// Take `--act <action>`, `--yes` or `--set` at `index` into `acting`:
/// `None` where it is none of them; else `Some`, with why where `--act`
/// names no action or a second one.
pub fn take_act(
    args: &[String],
    index: &mut usize,
    acting: &mut Acting,
) -> Option<Result<(), String>> {
    match args[*index].as_str() {
        YES => acting.yes = true,
        SET => acting.set = true,
        ACT => {
            let Some(word) = args.get(*index + 1).filter(|word| !word.trim().is_empty()) else {
                return Some(Err(
                    "--act needs an action: its name on the type of what is listed, as \
                     'xmip help' says."
                        .to_string(),
                ));
            };
            if acting.act.as_ref().is_some_and(|before| before != word) {
                return Some(Err("--act names one action; name one.".to_string()));
            }
            *index += 1;
            acting.act = Some(word.clone());
        }
        _ => return None,
    }
    Some(Ok(()))
}

/// The type of the objects `command` lists, where it lists objects an
/// action is taken on: each list's own, by the trait its objects implement
/// (`action::Actionable`). An Instance has no action of its own: what
/// `instances` acts on are the Journeys of the Messages that failed in its
/// Work Process's queue, as `message` does.
#[must_use]
pub fn listed_type(command: Command) -> Option<&'static ObjectType> {
    match command {
        Command::DeadMessages => Some(<DeadMessage as Actionable>::TYPE),
        Command::Subscriptions => Some(<Subscription as Actionable>::TYPE),
        Command::EventSubscriptions => Some(<EventSubscription as Actionable>::TYPE),
        Command::Message | Command::Instances => Some(<FailedMessage as Actionable>::TYPE),
        _ => None,
    }
}

/// The action `--act` names on the type `command` lists, by its typed
/// identifier.
///
/// # Errors
///
/// An action its type does not declare, refused naming the type's actions.
pub fn action(command: Command, word: Option<&str>) -> Result<Option<ActionId>, String> {
    let (Some(word), Some(of)) = (word, listed_type(command)) else {
        return Ok(None);
    };
    of.action(word).map(|action| Some(action.id))
}

/// Why a Journey named to `message` with no action cannot be obeyed: it is
/// named only for an action on it, and `message` alone lists.
#[must_use]
pub fn unacted(command: Command, named: bool, act: Option<ActionId>) -> Option<String> {
    (command == Command::Message && named && act.is_none()).then(|| {
        let of = <FailedMessage as Actionable>::TYPE;
        let words: Vec<String> = of.actions.iter().map(Action::word).collect();
        format!(
            "'message <journey>' needs --act: {}; 'message' alone lists.",
            words.join(" or ")
        )
    })
}

/// The first of audit's options `command` does not take, said as the line's
/// problem.
#[must_use]
pub fn foreign(command: Command, audit_options: &[String]) -> Option<String> {
    let takes = |option: &str| match command {
        Command::Message => MESSAGE_SHARED.contains(&option),
        Command::Secret => SECRET_SHARED.contains(&option),
        Command::Database => DATABASE_SHARED.contains(&option),
        Command::EventSubscriptions
        | Command::Subscriptions
        | Command::DeadMessages
        | Command::Instances => SHARED.contains(&option),
        Command::Audit => true,
        _ => false,
    };

    audit_options
        .iter()
        .find(|option| !takes(option))
        .map(|option| format!("{option} only applies to 'audit'."))
}

/// The first of the nouns' options `command` does not take, said as the
/// line's problem; `certificate`'s are its own to judge.
#[must_use]
pub fn stray(command: Command, noun_options: &[String]) -> Option<String> {
    use crate::invocation::{certificate_arguments, report_arguments, secret_arguments};

    for option in noun_options
        .iter()
        .filter(|option| !certificate_arguments::OPTIONS.contains(&option.as_str()))
    {
        let option = option.as_str();
        let owner = if option == ID {
            (command != Command::EventSubscriptions).then_some("'event-subscriptions'")
        } else if option == NAME {
            (command != Command::Subscriptions).then_some("'subscriptions'")
        } else if option == MESSAGE {
            (command != Command::DeadMessages).then_some("'dead-messages'")
        } else if option == INSTANCE {
            (command != Command::Instances).then_some("'instances'")
        } else if option == KIND {
            // One option, read once: the kind of an Instance or of a secret.
            (command != Command::Secret && command != Command::Instances)
                .then_some("'secret' and 'instances'")
        } else if secret_arguments::OPTIONS.contains(&option) {
            (command != Command::Secret).then_some("'secret'")
        } else if report_arguments::OPTIONS.contains(&option) {
            (command != Command::Report).then_some("'report'")
        } else {
            (!command.is_noun()).then_some(LISTS)
        };

        if let Some(owner) = owner {
            return Some(format!("{option} only applies to {owner}."));
        }
    }

    None
}

/// Why what `acting` asks does not apply to `command`: `--act` and `--yes`
/// to a list of objects alone, `--yes` with `--act` alone, `--set` to
/// `secret` alone.
#[must_use]
pub fn misplaced(command: Command, acting: &Acting) -> Option<String> {
    if acting.act.is_some() && listed_type(command).is_none() {
        return Some(format!("--act only applies to {LISTS}."));
    }
    if acting.yes && acting.act.is_none() {
        return Some("--yes takes the action --act names; name one.".to_string());
    }
    (acting.set && command != Command::Secret)
        .then(|| "--set only applies to 'secret'.".to_string())
}
