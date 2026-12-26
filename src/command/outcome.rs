//! What came of an act, as a line ends: the stream it is said on and the
//! exit it is, once for every command that acts. An act that may have been
//! done is not a refusal: it has an exit of its own, so that a script never
//! takes it for one and repeats it.

use std::io::Write;

use operate::surface::acted::ActOutcome;

use crate::run::Writers;

/// The exit of a line that acted where an act may have been done: neither a
/// refusal, 1, nor a line that cannot be obeyed, 2.
pub const UNCERTAIN: i32 = 3;

/// The exit of a line that acted: 3 where anything is uncertain, else 1
/// where anything was refused, else 0.
pub fn exit(outcomes: impl IntoIterator<Item = ActOutcome>) -> i32 {
    outcomes
        .into_iter()
        .map(|outcome| match outcome {
            ActOutcome::Taken | ActOutcome::Asked => 0,
            ActOutcome::Refused => 1,
            ActOutcome::Uncertain => UNCERTAIN,
        })
        .max()
        .unwrap_or(0)
}

/// Whether `outcome` is said on the error stream: refused or uncertain.
#[must_use]
pub const fn complains(outcome: ActOutcome) -> bool {
    matches!(outcome, ActOutcome::Refused | ActOutcome::Uncertain)
}

/// The stream `outcome` is said on.
pub fn stream<'a>(outcome: ActOutcome, to: &'a mut Writers<'_>) -> &'a mut dyn Write {
    if complains(outcome) {
        &mut *to.error
    } else {
        &mut *to.output
    }
}
