//! What `certificate` asks, option by option (ADR-0034, amendments
//! 2026-10-15 and 2026-10-22): a person's key and request, its signing, a
//! node's certificate from the cluster's authority or across an air gap,
//! and the authority set up, inspected, revoked from, exported and backed
//! up. `--out` is `database`'s and `process`'s too, `--format`
//! `process`'s and `--node` `report`'s.

use crate::command::Command;
use crate::invocation::Refused;

/// Every option of `certificate`.
pub const OPTIONS: [&str; 15] = [
    "--operator",
    "--sign",
    "--out",
    "--node",
    "--cluster",
    "--authority",
    "--names",
    "--publish",
    "--inspect",
    "--revoke",
    "--reason",
    "--export",
    "--format",
    "--backup",
    "--import",
];

/// What a line asks of `certificate`, each option's value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CertificateAsk {
    pub operator: Option<String>,
    pub sign: Option<String>,
    pub out: Option<String>,
    pub node: Option<String>,
    pub cluster: Option<String>,
    pub authority: Option<String>,
    pub names: Option<String>,
    pub publish: Option<String>,
    pub inspect: Option<String>,
    pub revoke: Option<String>,
    pub reason: Option<String>,
    pub export: Option<String>,
    pub format: Option<String>,
    pub backup: Option<String>,
    pub import: Option<String>,
}

impl CertificateAsk {
    /// The acts the line names, as typed, in the order an act is told.
    #[must_use]
    pub fn acts(&self) -> Vec<&'static str> {
        [
            (&self.operator, "--operator"),
            (&self.sign, "--sign"),
            (&self.node, "--node"),
            (&self.inspect, "--inspect"),
            (&self.revoke, "--revoke"),
            (&self.export, "--export"),
            (&self.backup, "--backup"),
            (&self.import, "--import"),
        ]
        .into_iter()
        .filter(|(value, _)| value.is_some())
        .map(|(_, option)| option)
        .collect()
    }

    // The options the line gave a value, each as `OPTIONS` names it.
    fn given(&self) -> impl Iterator<Item = &'static str> {
        let values = [
            self.operator.is_some(),
            self.sign.is_some(),
            self.out.is_some(),
            self.node.is_some(),
            self.cluster.is_some(),
            self.authority.is_some(),
            self.names.is_some(),
            self.publish.is_some(),
            self.inspect.is_some(),
            self.revoke.is_some(),
            self.reason.is_some(),
            self.export.is_some(),
            self.format.is_some(),
            self.backup.is_some(),
            self.import.is_some(),
        ];
        OPTIONS
            .into_iter()
            .zip(values)
            .filter_map(|(option, given)| given.then_some(option))
    }
}

/// Take the option at `index`: `None` where it is none of `certificate`'s;
/// else `Some`, with why where its value is missing.
pub fn take(
    args: &[&str],
    index: &mut usize,
    ask: &mut Option<CertificateAsk>,
) -> Option<Result<(), Refused>> {
    let option = args[*index];

    if !OPTIONS.contains(&option) {
        return None;
    }

    let Some(value) = args
        .get(*index + 1)
        .filter(|value| !value.trim().is_empty())
    else {
        return Some(Err(match option {
            "--operator" => Refused::from("--operator needs the person's name."),
            "--node" | "--cluster" => Refused::from(format!("{option} needs a name.")),
            "--names" => Refused::from("--names needs the names, comma separated."),
            "--publish" => Refused::from("--publish needs the address, http://host:port."),
            "--revoke" => Refused::from("--revoke needs the certificate's serial."),
            "--reason" => Refused::from("--reason needs a word: keyCompromise, superseded, ..."),
            "--format" => Refused::from(
                "--format needs a word: pem, der or crl, or a Work Process design's format.",
            ),
            _ => Refused::from(format!("{option} needs a path.")),
        }));
    };
    *index += 1;

    let taken = ask.get_or_insert_with(CertificateAsk::default);
    let value = Some((*value).to_string());

    match option {
        "--operator" => taken.operator = value,
        "--sign" => taken.sign = value,
        "--node" => taken.node = value,
        "--cluster" => taken.cluster = value,
        "--authority" => taken.authority = value,
        "--names" => taken.names = value,
        "--publish" => taken.publish = value,
        "--inspect" => taken.inspect = value,
        "--revoke" => taken.revoke = value,
        "--reason" => taken.reason = value,
        "--export" => taken.export = value,
        "--format" => taken.format = value,
        "--backup" => taken.backup = value,
        "--import" => taken.import = value,
        _ => taken.out = value,
    }

    Some(Ok(()))
}

/// Why `certificate`'s options cannot be obeyed as given — or, for another
/// command, that they are `certificate`'s — where `named` says whether the
/// line names an argument; `None` where they can.
#[must_use]
pub fn refusal(command: Command, ask: Option<&CertificateAsk>, named: bool) -> Option<Refused> {
    if command != Command::Certificate {
        // `database` takes `--out` alone of them, `report` `--node`, and
        // `process` `--out` and `--format`.
        let allowed = ask.is_none_or(|ask| {
            ask.given().all(|option| {
                (command == Command::Database && option == "--out")
                    || (command == Command::Report && option == "--node")
                    || (command == Command::Process && matches!(option, "--out" | "--format"))
            })
        });

        return (!allowed).then_some(Refused::from(
            "The options of 'certificate' only apply to 'certificate', --out to 'certificate', \
             'database' and 'process', --format to 'certificate' and 'process', and --node to \
             'certificate' and 'report'.",
        ));
    }

    let unasked = CertificateAsk::default();
    let asked = ask.unwrap_or(&unasked);
    let acts = asked.acts();

    if acts.len() > 1 {
        return Some(Refused::from(format!(
            "'certificate' takes one act a line; {} given.",
            acts.join(" and ")
        )));
    }

    let none = asked.authority.is_none();
    match acts.first().copied() {
        Some("--operator") if named => Some(Refused::from(
            "'certificate --operator <person>' takes no argument: the request is made.",
        )),
        Some("--sign") if !named => Some(Refused::from(
            "'certificate <request> --sign <configuration>' needs the request.",
        )),
        Some("--node") if named => Some(Refused::from(
            "'certificate --node <node>' takes no argument.",
        )),
        Some("--node") if !none && asked.cluster.is_none() => Some(Refused::from(
            "'certificate --node <node> --authority <folder>' needs --cluster <cluster>.",
        )),
        Some(act @ ("--revoke" | "--export" | "--backup")) if none => Some(Refused::from(format!(
            "'certificate {act}' needs --authority <folder>."
        ))),
        Some("--import") if !named => Some(Refused::from(
            "'certificate <chain> --import <folder>' needs the chain the authority signed.",
        )),
        Some(act @ ("--inspect" | "--revoke" | "--export" | "--backup")) if named => Some(
            Refused::from(format!("'certificate {act}' takes no argument.")),
        ),
        None if none => Some(
            "'certificate' needs an act: --operator, --sign, --node, --inspect, --revoke, \
             --export, --backup or --import, a carried request with --authority, or \
             --authority with --cluster to set the authority up."
                .into(),
        ),
        None if !named && asked.cluster.is_none() => Some(
            "'certificate --authority <folder>' needs --cluster <cluster> to set it up, or a \
             carried request to sign."
                .into(),
        ),
        None if named && asked.cluster.is_some() => Some(
            "'certificate <request> --authority <folder>' signs a carried request and takes no \
             --cluster."
                .into(),
        ),
        _ => None,
    }
}
