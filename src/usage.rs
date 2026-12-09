//! The text behind `xmip help`: every command and option, each list of
//! objects and the action on them, which surface a line reads, and every
//! Report.

mod commands;
mod nouns;
mod reports;
mod surfaces;

use std::fmt::{self, Display};
use std::io::Write;

/// The usage text whole.
#[must_use]
pub fn text() -> String {
    whole().to_string()
}

/// Print the usage text: exit 0.
pub fn print(output: &mut dyn Write) -> i32 {
    crate::say(output, &whole());
    0
}

// The usage text whole, its parts a blank line apart, written as it is
// formatted.
fn whole() -> impl Display {
    fmt::from_fn(|f| {
        write!(
            f,
            "{}\n\n{}\n\n{}\n\n{}",
            commands::USAGE,
            nouns::USAGE,
            surfaces::USAGE,
            reports::USAGE
        )
    })
}
