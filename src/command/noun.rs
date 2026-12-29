//! The nouns a node publishes for an operator to act on, and a node's
//! secrets: `xmip event-subscriptions` (ADR-0065, amendment 2026-09-29),
//! `subscriptions` (ADR-0013, amendment 2026-09-30), `dead-messages`
//! (ADR-0052, amendment 2026-10-01), `message` (runtime-model.md section
//! 13), `instances` (runtime-model.md section 22; ADR-0066, amendment
//! 2026-11-25), `secret` (ADR-0019, amendment 2026-10-29) and `debug`. Each lists what the
//! line's query selects, or previews the action `--act` names on what it
//! selects and, with `--yes`, takes it (ADR-0052, amendment 2026-12-09,
//! [`acting`]); what they share — a refused query, an age — is said here
//! once.

pub mod acting;
pub mod dead_message;
pub mod debug;
pub mod event_subscription;
pub mod instance;
pub mod message;
pub mod secret;
pub mod subscription;

use std::fmt::Display;
use std::io::Write;

use operate::surface::OperatorSurface;
use xcore::Clock;

use crate::command::Command;
use crate::invocation::debug_arguments::DebugAsk;
use crate::invocation::{Invocation, NounAsk};
use crate::run::Writers;

/// Answer a noun's line over `surface`, as `who` where it acts.
pub fn answer(
    surface: &dyn OperatorSurface,
    invocation: &Invocation,
    who: &str,
    to: &mut Writers<'_>,
) -> i32 {
    let json = invocation.format.structured();
    let unasked;
    let asked = if let Some(asked) = &invocation.noun {
        asked
    } else {
        unasked = NounAsk::default();
        &unasked
    };
    let location = invocation.location.as_deref();
    let act = invocation.act;
    let how = (who, invocation.yes, json);
    let page = (invocation.from, invocation.most);

    match invocation.command {
        Command::EventSubscriptions => {
            event_subscription::over(surface, &event_subscription::query(asked), act, how, to)
        }
        Command::Subscriptions => {
            subscription::over(surface, &subscription::query(asked), act, how, to)
        }
        Command::DeadMessages => {
            dead_message::over(surface, &dead_message::query(asked), act, how, to)
        }
        Command::Instances => instance::over(surface, asked, act, how, to),
        Command::Message => match act {
            Some(action) => message::over(
                surface,
                (location, &invocation.argument),
                page,
                action,
                how,
                to,
            ),
            None => message::list(surface, location, page, json, to),
        },
        Command::Debug => {
            let unasked = DebugAsk::default();
            let asked = invocation.debug.as_ref().unwrap_or(&unasked);
            let at = (location.unwrap_or_default(), invocation.argument.as_str());
            debug::over(surface, at, asked, act, how, to)
        }
        _ => match invocation.secret.as_ref().filter(|asked| asked.set) {
            Some(asked) => secret::set(
                surface,
                location.unwrap_or_default(),
                asked,
                (who, json),
                to,
            ),
            None => secret::list(surface, location.unwrap_or_default(), json, to),
        },
    }
}

/// A query the list does not take, said on `error` — as a document under
/// `--toml` — and exit 2.
pub(crate) fn refused(said: &(impl Display + ?Sized), json: bool, error: &mut dyn Write) -> i32 {
    crate::refuse(error, said, json);
    2
}

/// How long ago `observed` was, now.
pub(crate) fn age(observed: i64) -> String {
    let now = i64::try_from(xcore::SystemClock.unix_timestamp_nanos()).unwrap_or(i64::MAX);
    operate::surface::english::age(observed, now)
}

/// A count as a document writes it.
pub(crate) fn count(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

/// The query words every noun shares, from the line.
pub(crate) fn words(
    asked: &NounAsk,
) -> (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
) {
    (
        asked.pattern.clone(),
        asked.location.clone(),
        asked.sort.clone(),
        asked.order.clone(),
    )
}
