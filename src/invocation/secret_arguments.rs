//! What `secret` asks (ADR-0019, amendment 2026-10-29): the secrets a node
//! keeps listed, or one set — its name the argument, `--set`, its `--kind`
//! and its value from `--file` or standard input, never the line. `--kind`
//! is read once for every noun that takes it, `instances` too
//! (`super::noun_arguments::KIND`).

use std::io::Read;

use crate::invocation::Refused;

/// The options of `secret` alone.
pub const OPTIONS: [&str; 1] = ["--file"];

/// What a line asks of `secret`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SecretAsk {
    pub name: String,
    pub kind: Option<String>,
    pub file: Option<String>,
    pub set: bool,
}

impl SecretAsk {
    /// The value to set: the file's whole text where `--file` names one,
    /// read into a buffer the file's length sizes, else standard input,
    /// its line end taken off where it was read.
    ///
    /// # Errors
    ///
    /// The file or the input could not be read.
    pub fn value(&self, input: &mut dyn Read) -> std::io::Result<String> {
        if let Some(path) = &self.file {
            return std::fs::read_to_string(path);
        }

        let mut text = String::new();
        input.read_to_string(&mut text)?;
        text.truncate(text.trim_end_matches(['\r', '\n']).len());
        Ok(text)
    }
}

/// Take the option at `index`: `None` where it is none of `secret`'s; else
/// `Some`, with why where its value is missing.
pub fn take(
    args: &[&str],
    index: &mut usize,
    ask: &mut Option<SecretAsk>,
) -> Option<Result<(), Refused>> {
    let option = args[*index];

    if !OPTIONS.contains(&option) {
        return None;
    }

    let Some(&value) = args
        .get(*index + 1)
        .filter(|value| !value.trim().is_empty())
    else {
        return Some(Err(Refused::from(
            "--file needs the path of the file holding the value.",
        )));
    };
    *index += 1;
    ask.get_or_insert_with(SecretAsk::default).file = Some(value.to_string());

    Some(Ok(()))
}

/// What the line asks of `secret`: a list, or one set where `set` (`--set`),
/// from its argument `name`, what its options `asked` and the `kind`
/// `--kind` names.
///
/// # Errors
///
/// A name or an option with no `--set`, or a set naming no secret or no
/// kind.
pub fn ask(
    set: bool,
    name: &str,
    (asked, kind): (Option<SecretAsk>, Option<&str>),
) -> Result<SecretAsk, Refused> {
    let ask = SecretAsk {
        kind: kind.map(str::to_string),
        ..asked.unwrap_or_default()
    };

    if !set {
        return if !name.is_empty() || ask.kind.is_some() || ask.file.is_some() {
            Err(Refused::from(
                "'secret <name>' needs --set, --kind and the value from --file or standard \
                 input; 'secret' alone lists.",
            ))
        } else {
            Ok(ask)
        };
    }

    if name.is_empty() || ask.kind.is_none() {
        return Err(Refused::from(
            "REFUSED: to set a secret, name it and its kind: 'secret <name> --set --kind \
             password|key|certificate'.",
        ));
    }

    Ok(SecretAsk {
        name: name.to_string(),
        set: true,
        ..ask
    })
}
