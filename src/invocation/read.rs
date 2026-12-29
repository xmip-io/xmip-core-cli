//! What a line says, read option by option and then judged whole (`super`).

use super::{
    Acting, AuditAsk, CertificateAsk, Command, Cow, DebugAsk, Format, Invocation, NounAsk, Refused,
    ReportAsk, SecretAsk, Selectors, audit_arguments, certificate_arguments, database_arguments,
    debug_arguments, local_refusal, noun_arguments, process_arguments, remote_refusal,
    report_arguments, secret_arguments,
};

/// What the line said, option by option, before it is judged whole: its
/// words borrowed, and a value owned once it is kept.
#[derive(Default)]
pub(super) struct Read<'a> {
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
    debug: Option<DebugAsk>,
    report: Option<ReportAsk>,
    noun_options: Vec<&'a str>,
    process: process_arguments::Given,
}

impl<'a> Read<'a> {
    pub(super) fn take(&mut self, args: &[&'a str], index: &mut usize) -> Result<(), Refused> {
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
            .or_else(|| debug_arguments::take(args, index, &mut self.debug))
            .or_else(|| report_arguments::take(args, index, &mut self.report))
            .or_else(|| process_arguments::take(args, index, &mut self.process));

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

    pub(super) fn finish(self) -> Result<Invocation, Refused> {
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
                     'dead-messages', 'message', 'instances' or 'debug', and to --set on \
                     'secret' or 'debug'",
            });
        }

        let refused = noun_arguments::misplaced(command, &self.acting)
            .or_else(|| noun_arguments::foreign(command, &self.audit_options))
            .or_else(|| noun_arguments::stray(command, &self.noun_options))
            .or_else(|| certificate_arguments::refusal(command, self.certificate.as_ref(), named));
        if let Some(refused) = refused {
            return Err(refused);
        }

        let files = matches!(command, Command::Integration | Command::Process);
        if files && (self.local.is_some() || self.remote.is_some() || self.snapshot.is_some()) {
            return Err(Refused::from(
                "integration and process read the files they name, no live target.",
            ));
        }
        let mut integration = Vec::new();
        if command == Command::Integration {
            integration = self.words[1..].iter().copied().map(String::from).collect();
        }
        let argument = if named || files {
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
        let debug = (command == Command::Debug)
            .then(|| {
                let how = (named, self.acting.set, noun_act.is_some());
                debug_arguments::ask(self.debug, how)
            })
            .transpose()?;
        let node = self
            .certificate
            .as_ref()
            .and_then(|ask| ask.node.as_deref());
        let report = (command == Command::Report)
            .then(|| report_arguments::ask(&argument, self.report, node))
            .transpose()?;

        let process = (command == Command::Process)
            .then(|| {
                let shared = self.certificate.clone().unwrap_or_default();
                process_arguments::ask(&self.words[1..], self.process, shared.format, shared.out)
            })
            .transpose()?;

        // What audit's words ask goes to the one command that reads them:
        // `audit` itself, a noun's list, or where `message`, `secret`
        // and `debug` stand.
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
            Command::Message | Command::Secret | Command::Debug => (None, None, audit.location),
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
            debug,
            report,
            process,
            argument,
            integration,
        })
    }
}
