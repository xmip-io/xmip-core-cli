//! The `xmip` command line over a running Xmip (ADR-0014; ADR-0052 clause
//! 5), in Rust and needing no .NET (the owner, 2026-10-12: *the CLI has to
//! be usable without .NET*). Text for a person on stdout, `--toml` one
//! document and `--follow` JSON Lines (ADR-0014 clause 10); every complaint
//! on stderr with a non-zero exit, 2 when the line could not be obeyed and
//! 1 when the thing asked about is wrong.
//!
//! It is argument parsing and rendering over `operate::surface`, the
//! surface every operator surface reads, and the runtime's crates beneath
//! it, called Rust to Rust (ADR-0014, amendment 2026-10-12): [`invocation`]
//! parses the line, each [`command`] renders over the writers it is handed,
//! so every rendering is tested without a console, [`run`] answers a parsed
//! line — the executable's, or an MCP tool's ([`mcp`]) — and
//! [`command_audit`] records each one through the audit capability.

pub mod command;
pub mod command_audit;
pub mod invocation;
pub mod json;
pub mod mcp;
pub mod run;
pub mod surface_open;
pub mod system;
pub mod text_table;
pub mod time;
mod toml_output;
pub mod usage;

use std::fmt::Display;
use std::io::Write;

/// One line on `writer`, ended by a line feed, written as it is formatted:
/// a sentence a caller composes is handed as `format_args!`, never built in
/// a `String` first. A writer that fails takes nothing more, as a closed
/// pipe does.
pub fn say(writer: &mut dyn Write, text: &(impl Display + ?Sized)) {
    #[expect(
        clippy::let_underscore_must_use,
        reason = "every line the command line says is written here: a writer that fails, as a \
                  closed pipe does, takes nothing more, and the exit is the answer's, not the \
                  console's"
    )]
    let _ = writeln!(writer, "{text}");
}

/// A refusal on `error`: its words, or under `--toml` the one document
/// `{"refused": words}`, so a program reads a refusal as it reads an
/// answer.
pub fn refuse(error: &mut dyn Write, refused: &(impl Display + ?Sized), json: bool) {
    if json {
        say(
            error,
            &json::Json::document(|document| document.string("refused", refused)),
        );
    } else {
        say(error, refused);
    }
}
