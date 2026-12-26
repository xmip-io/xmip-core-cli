//! One command line, parsed: the command, its one argument and its options.
//! Parsing knows nothing about the runtime or the console, which is what
//! lets it be tested with a list of words and nothing else. Options may sit
//! anywhere; the first bare word is the command and the second its
//! argument. A line that cannot be obeyed is its problem, which the caller
//! says and exits 2 for.

pub mod audit_arguments;
pub mod certificate_arguments;
pub mod database_arguments;
pub mod noun_arguments;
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
use noun_arguments::{Acting, Selectors};
pub use refused::Refused;
use report_arguments::ReportAsk;
use secret_arguments::SecretAsk;

/// What a noun's list asks, in the words every surface uses: the pattern,
/// where, which one, and in what order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NounAsk {
    pub pattern: Option<String>,
    pub location: Option<String>,
    pub sort: Option<String>,
    pub order: Option<String>,
    pub selectors: Selectors,
}

/// One reply for a person or script, or records for an established protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Text,
    Toml,
    Transport,
}

impl Format {
    #[must_use]
    pub fn structured(self) -> bool {
        self != Self::Text
    }
}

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
    /// Where `message` and `secret` stand.
    pub location: Option<String>,
    /// Where each Send Port's page of `message`'s list starts.
    pub from: u64,
    /// The most Messages of each Send Port `message`'s list holds; 0 for a
    /// hundred.
    pub most: u32,
    pub certificate: Option<CertificateAsk>,
    pub database: Option<DatabaseAsk>,
    pub secret: Option<SecretAsk>,
    pub report: Option<ReportAsk>,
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
            report: None,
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

/// What the line said, option by option, before it is judged whole: its
/// words borrowed, and a value owned once it is kept.
#[derive(Default)]
struct Read<'a> {
    words: Vec<&'a str>,
    toml: bool,
    follow: bool,
    remote: Option<String>,
    local: Option<String>,
    snapshot: Option<String>,
    who: Option<String>,
    audit: Option<AuditAsk>,
    audit_options: Vec<&'a str>,
    selectors: Selectors,
    acting: Acting<'a>,
    certificate: Option<CertificateAsk>,
    secret: Option<SecretAsk>,
    report: Option<ReportAsk>,
    noun_options: Vec<&'a str>,
}

impl<'a> Read<'a> {
    fn take(&mut self, args: &[&'a str], index: &mut usize) -> Result<(), Refused> {
        let arg = args[*index];

        if let Some(taken) = audit_arguments::take(args, index, &mut self.audit) {
            taken?;
            self.audit_options.push(arg);
            return Ok(());
        }

        let taken = noun_arguments::take_selector(args, index, &mut self.selectors)
            .or_else(|| noun_arguments::take_act(args, index, &mut self.acting))
            .or_else(|| certificate_arguments::take(args, index, &mut self.certificate))
            .or_else(|| secret_arguments::take(args, index, &mut self.secret))
            .or_else(|| report_arguments::take(args, index, &mut self.report));

        if let Some(taken) = taken {
            taken?;
            self.noun_options.push(arg);
            return Ok(());
        }

        let next = args.get(*index + 1).copied();

        match arg {
            "--toml" => self.toml = true,
            "--follow" => self.follow = true,
            "--remote" => {
                if let Some(refused) = remote_refusal(next) {
                    return Err(Refused::from(refused));
                }
                *index += 1;
                self.remote = next.map(str::to_string);
            }
            "--local" => {
                if let Some(refused) = local_refusal(next) {
                    return Err(Refused::from(refused));
                }
                *index += 1;
                self.local = next.map(str::to_string);
            }
            "--who" => {
                let Some(who) = next.filter(|who| !who.trim().is_empty()) else {
                    return Err(Refused::from("--who needs a name."));
                };
                *index += 1;
                self.who = Some(who.to_string());
            }
            "--snapshot" => {
                let Some(path) = next else {
                    return Err(Refused::from("--snapshot needs a path."));
                };
                *index += 1;
                self.snapshot = Some(path.to_string());
            }
            "--help" | "-h" => self.words.insert(0, "help"),
            // A status code is zero or negative, so '-22' is a word, not an
            // option.
            _ if arg.starts_with('-') && arg.parse::<i32>().is_err() => {
                return Err(Refused::NoOption(arg.to_string()));
            }
            _ => self.words.push(arg),
        }

        Ok(())
    }

    fn finish(self) -> Result<Invocation, Refused> {
        let Some(&word) = self.words.first() else {
            return Ok(Invocation {
                format: Format::Text,
                follow: self.follow,
                remote: self.remote,
                local: self.local,
                snapshot: self.snapshot,
                who: self.who,
                ..Invocation::help()
            });
        };

        let Some((command, fewest, most)) = Command::named(word) else {
            return Err(Refused::NoCommand(word.to_string()));
        };
        let arguments = self.words.len() - 1;

        if arguments < fewest || arguments > most {
            return Err(Refused::Arguments {
                command: word.to_string(),
                fewest,
                most,
            });
        }

        self.judged(command, arguments == 1)
    }

    fn judged(self, command: Command, named: bool) -> Result<Invocation, Refused> {
        if self.toml && (self.follow || command == Command::Mcp) {
            return Err(Refused::from(
                "--toml is for one answer. It cannot accompany --follow or mcp.",
            ));
        }
        if self.follow && !matches!(command, Command::Health | Command::Measure) {
            return Err(Refused::Applies {
                option: Cow::Borrowed("--follow"),
                to: "'health' or 'measure'",
            });
        }
        if self.who.is_some()
            && command != Command::Pause
            && !(command.is_noun() && (self.acting.act.is_some() || self.acting.set))
        {
            return Err(Refused::Applies {
                option: Cow::Borrowed("--who"),
                to: "'pause', to --act on 'event-subscriptions', 'subscriptions', \
                     'dead-messages', 'message' or 'instances', and to --set on 'secret'",
            });
        }

        let refused = noun_arguments::misplaced(command, &self.acting)
            .or_else(|| noun_arguments::foreign(command, &self.audit_options))
            .or_else(|| noun_arguments::stray(command, &self.noun_options))
            .or_else(|| certificate_arguments::refusal(command, self.certificate.as_ref(), named));
        if let Some(refused) = refused {
            return Err(refused);
        }

        let mut integration = Vec::new();
        if command == Command::Integration {
            if self.local.is_some() || self.remote.is_some() || self.snapshot.is_some() {
                return Err(Refused::from(
                    "Integration uses explicit files, no live target.",
                ));
            }
            integration = self.words[1..].iter().copied().map(String::from).collect();
        }
        let argument = if named || command == Command::Integration {
            self.words[1].to_string()
        } else {
            String::new()
        };
        let noun_act = noun_arguments::action(command, self.acting.act)?;
        if let Some(refused) = noun_arguments::unacted(command, named, noun_act) {
            return Err(refused);
        }
        let audit = self.audit.unwrap_or_default();
        let out = self.certificate.as_ref().and_then(|ask| ask.out.as_deref());
        let database = (command == Command::Database)
            .then(|| {
                database_arguments::ask(&argument, audit.from.as_deref(), audit.to.as_deref(), out)
            })
            .transpose()?;
        let secret = (command == Command::Secret)
            .then(|| {
                let kind = self.selectors.kind.as_deref();
                secret_arguments::ask(self.acting.set, &argument, (self.secret, kind))
            })
            .transpose()?;
        let node = self
            .certificate
            .as_ref()
            .and_then(|ask| ask.node.as_deref());
        let report = (command == Command::Report)
            .then(|| report_arguments::ask(&argument, self.report, node))
            .transpose()?;

        // What audit's words ask goes to the one command that reads them:
        // `audit` itself, a noun's list, or where `message` and `secret`
        // stand.
        let pattern = named.then(|| argument.clone());
        let message = command == Command::Message;
        let (from, most) = if message {
            (u64::from(audit.offset), audit.limit)
        } else {
            (0, 0)
        };
        let (asked, noun, location) = match command {
            Command::Audit => (Some(AuditAsk { pattern, ..audit }), None, None),
            Command::EventSubscriptions
            | Command::Subscriptions
            | Command::DeadMessages
            | Command::Instances => {
                let listed = NounAsk {
                    pattern,
                    location: audit.location,
                    sort: audit.sort,
                    order: audit.order,
                    selectors: self.selectors,
                };
                (None, Some(listed), None)
            }
            Command::Message | Command::Secret => (None, None, audit.location),
            _ => (None, None, None),
        };

        Ok(Invocation {
            command,
            format: if self.follow {
                Format::Transport
            } else if self.toml {
                Format::Toml
            } else {
                Format::Text
            },
            follow: self.follow,
            remote: self.remote,
            local: self.local,
            snapshot: self.snapshot,
            who: self.who,
            audit: asked,
            noun,
            act: noun_act,
            yes: self.acting.yes,
            location,
            from,
            most,
            certificate: (command == Command::Certificate)
                .then(|| self.certificate.unwrap_or_default()),
            database,
            secret,
            report,
            argument,
            integration,
        })
    }
}
