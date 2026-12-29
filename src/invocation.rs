//! One command line, parsed: the command, its one argument and its options.
//! Parsing knows nothing about the runtime or the console, which is what
//! lets it be tested with a list of words and nothing else. Options may sit
//! anywhere; the first bare word is the command and the second its
//! argument. A line that cannot be obeyed is its problem, which the caller
//! says and exits 2 for.

pub mod audit_arguments;
pub mod certificate_arguments;
pub mod database_arguments;
pub mod debug_arguments;
mod format;
pub mod noun_arguments;
pub mod process_arguments;
mod read;
pub mod refused;
pub mod report_arguments;
pub mod secret_arguments;

use std::borrow::Cow;

use action::ActionId;
use operate::surface::choice::SurfaceLine;
use operate::surface::listener::{local_refusal, remote_refusal};

use crate::command::Command;
use audit_arguments::AuditAsk;
use certificate_arguments::CertificateAsk;
use database_arguments::DatabaseAsk;
use debug_arguments::DebugAsk;
pub use format::Format;
use noun_arguments::Acting;
pub use noun_arguments::NounAsk;
use noun_arguments::Selectors;
use process_arguments::ProcessAsk;
use read::Read;
pub use refused::Refused;
use report_arguments::ReportAsk;
use secret_arguments::SecretAsk;

/// One line, parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    pub command: Command,
    /// The command's argument, or empty for none.
    pub argument: String,
    /// Positional file arguments and action for offline promotion.
    pub integration: Vec<String>,
    /// The output requested by the caller.
    pub format: Format,
    /// JSON Lines as they change, with `health` or `measure`.
    pub follow: bool,
    pub remote: Option<String>,
    pub local: Option<String>,
    pub snapshot: Option<String>,
    /// Who acts, where the line says.
    pub who: Option<String>,
    /// What `audit` asks.
    pub audit: Option<AuditAsk>,
    /// What a noun's list asks, for `event-subscriptions`,
    /// `subscriptions`, `dead-messages` and `instances`.
    pub noun: Option<NounAsk>,
    /// The action `--act` names on the type of what a list holds, by its
    /// typed identifier (ADR-0052, amendment 2026-12-09).
    pub act: Option<ActionId>,
    /// Whether the action is taken (`--yes`), not only previewed.
    pub yes: bool,
    /// Where `message`, `secret` and `debug` stand.
    pub location: Option<String>,
    /// Where each Send Port's page of `message`'s list starts.
    pub from: u64,
    /// The most Messages of each Send Port `message`'s list holds; 0 for a
    /// hundred.
    pub most: u32,
    pub certificate: Option<CertificateAsk>,
    pub database: Option<DatabaseAsk>,
    pub secret: Option<SecretAsk>,
    /// What `debug` asks of the debugger.
    pub debug: Option<DebugAsk>,
    pub report: Option<ReportAsk>,
    /// What `process` asks of a Work Process design.
    pub process: Option<ProcessAsk>,
}

impl Invocation {
    /// Help, and nothing else said.
    #[must_use]
    pub fn help() -> Self {
        Self {
            command: Command::Help,
            argument: String::new(),
            integration: Vec::new(),
            format: Format::Text,
            follow: false,
            remote: None,
            local: None,
            snapshot: None,
            who: None,
            audit: None,
            noun: None,
            act: None,
            yes: false,
            location: None,
            from: 0,
            most: 0,
            certificate: None,
            database: None,
            secret: None,
            debug: None,
            report: None,
            process: None,
        }
    }

    /// What the line states about the surface to read.
    #[must_use]
    pub fn line(&self) -> SurfaceLine {
        SurfaceLine {
            remote: self.remote.clone(),
            local: self.local.clone(),
            snapshot: self.snapshot.clone(),
        }
    }

    /// The line `args` says.
    ///
    /// # Errors
    ///
    /// Why the line cannot be obeyed.
    pub fn parse(args: &[impl AsRef<str>]) -> Result<Self, Refused> {
        let args: Vec<&str> = args.iter().map(AsRef::as_ref).collect();
        let mut read = Read::default();
        let mut index = 0;

        while index < args.len() {
            read.take(&args, &mut index)?;
            index += 1;
        }

        read.finish()
    }
}
