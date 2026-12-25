//! Every invocation audited as program `xmip` through the audit capability
//! (ADR-0062): the command as it begins — action its command's name, phase
//! Begin, the arguments and options as properties — its end, a non-zero
//! exit as a Failure with what it said on stderr, a line that could not be
//! obeyed as `refused`, and anything unhandled before the process ends as
//! it would have. Records go to `AuditDirectory` in `cli.toml`, else where
//! the capability decides: `XMIP_AUDIT_DIRECTORY`, else the operating
//! system's log, which also takes a record the directory cannot.

use std::borrow::Cow;
use std::collections::BTreeMap;

use audit_file::FileSink;
use xaudit::AuditError;
use xaudit::emit::AuditOutcome;
use xaudit::program_audit::ProgramAudit;
use xcore::{ExecutionPhase, Severity};

use crate::command::Command;
use crate::invocation::Invocation;
use crate::invocation::audit_arguments::AuditAsk;
use crate::surface_open;
use crate::system::user;

/// The program every record names.
pub const PROGRAM: &str = "xmip";

/// The action a line that could not be obeyed is recorded under.
pub const REFUSAL: &str = "refused";

/// The audit of this executable, its records where its document says, the
/// operating system's log handed to the capability for when they cannot
/// persist.
#[must_use]
pub fn open() -> ProgramAudit {
    #[cfg(windows)]
    xaudit::operating_system_log::hand(audit_windows_event_log::WindowsEventLog);
    #[cfg(unix)]
    xaudit::operating_system_log::hand(audit_syslog::Syslog);

    let directory = surface_open::audit_directory(&surface_open::document());
    ProgramAudit::new(PROGRAM, FileSink::stated(directory.as_deref()))
}

/// The action a command is recorded under: its name, lower case, as the
/// command line always recorded it.
#[must_use]
pub fn action(command: Command) -> &'static str {
    match command {
        Command::EventSubscriptions => "eventsubscriptions",
        Command::DeadMessages => "deadmessages",
        other => other.word(),
    }
}

/// What a line said, as a record's properties: the user, the argument, each
/// option stated, and what `audit` asked in its query's words.
#[must_use]
pub fn properties(invocation: &Invocation) -> BTreeMap<String, String> {
    let mut said = BTreeMap::from([("user".to_string(), user::name().to_owned())]);
    let mut stated = |key: &str, value: Option<&str>| {
        if let Some(value) = value {
            said.insert(key.to_string(), value.to_string());
        }
    };

    stated(
        "argument",
        Some(invocation.argument.as_str()).filter(|it| !it.is_empty()),
    );
    stated(
        "toml",
        (invocation.format == crate::invocation::Format::Toml).then_some("yes"),
    );
    stated("follow", invocation.follow.then_some("yes"));
    stated("remote", invocation.remote.as_deref());
    stated("snapshot", invocation.snapshot.as_deref());
    stated("who", invocation.who.as_deref());

    stated("location", invocation.location.as_deref());
    if let Some(action) = invocation.act {
        stated("act", action.declared().map(|(_, act)| act.name));
        stated("action_id", Some(&action.wire().to_string()));
        stated("yes", Some(if invocation.yes { "yes" } else { "no" }));
    }
    if let Some(noun) = &invocation.noun {
        let target = &noun.selectors;
        stated("location", noun.location.as_deref());
        stated("id", target.id.map(|id| id.to_string()).as_deref());
        stated("name", target.name.as_deref());
        stated("instance", target.instance.as_deref());
        stated("message", target.message.as_deref());
        stated("kind", target.kind.as_deref());
    }
    if let Some(certificate) = &invocation.certificate {
        stated("revoke", certificate.revoke.as_deref());
        stated("reason", certificate.reason.as_deref());
        stated("node", certificate.node.as_deref());
        stated("authority", certificate.authority.as_deref());
    }
    if let Some(secret) = &invocation.secret {
        stated("set", secret.set.then_some("yes"));
        stated("name", Some(&secret.name));
        stated("kind", secret.kind.as_deref());
    }

    for (key, value) in invocation.audit.iter().flat_map(AuditAsk::pairs) {
        if key != "pattern" {
            said.insert(key, value);
        }
    }

    said
}

/// The command as it begins.
pub fn begun(audit: &ProgramAudit, invocation: &Invocation) {
    kept(audit.record(
        action(invocation.command),
        ExecutionPhase::Begin,
        Severity::Information,
        None,
        properties(invocation),
    ));
}

/// Its end: Finished at 0, else a Failure saying what it said on stderr or,
/// where it said nothing, its exit.
pub fn ended(audit: &ProgramAudit, invocation: &Invocation, exit: i32, complaint: &str) {
    let mut said = properties(invocation);
    said.insert("exit".to_string(), exit.to_string());

    kept(if exit == 0 {
        audit.record(
            action(invocation.command),
            ExecutionPhase::Finished,
            Severity::Information,
            None,
            said,
        )
    } else {
        let words = complaint.trim();
        let failure: Cow<'_, str> = if words.is_empty() {
            Cow::Owned(format!("exit {exit}"))
        } else {
            Cow::Borrowed(words)
        };
        audit.record(
            action(invocation.command),
            ExecutionPhase::Failure,
            Severity::Error,
            Some(&failure),
            said,
        )
    });
}

/// A line that could not be obeyed, with why.
pub fn refused(audit: &ProgramAudit, problem: &str) {
    let said = BTreeMap::from([
        ("user".to_string(), user::name().to_owned()),
        ("exit".to_string(), "2".to_string()),
    ]);

    kept(audit.record(
        REFUSAL,
        ExecutionPhase::Failure,
        Severity::Error,
        Some(problem),
        said,
    ));
}

// What became of a record is the capability's to say: a record the sink
// cannot keep is the operating system's log's, said there. One neither
// keeps is lost to the audit alone: the answer and its exit stand as they
// are, and a line about it on the console would be read as the answer's.
#[expect(
    clippy::needless_pass_by_value,
    reason = "each record's outcome is taken whole here, so that its loss is said once"
)]
fn kept(outcome: Result<AuditOutcome, AuditError>) {
    #[expect(
        clippy::let_underscore_must_use,
        reason = "a record neither the sink nor the operating system's log kept is the audit's \
                  loss, said by the capability; the command's answer does not change for it"
    )]
    let _ = outcome;
}
