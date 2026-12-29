//! What `process` asks of a Work Process design (ADR-0066; open problem
//! 217): `view`, `edit`, `check` or `compile`, the design's file, and the
//! edit or the module's name where the act takes one; the format the design
//! is read by and the folder whose module libraries are looked in for it,
//! and for a compile the module's version. `--out` and `--format` are
//! `certificate`'s too, which reads their values.

use std::borrow::Cow;

use runtime::process_design::FIRST_VERSION;

use crate::invocation::Refused;

/// The options of `process` alone.
pub const OPTIONS: [&str; 2] = ["--path", "--version"];

/// What is done with the design.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// The design as its format draws it.
    View,
    /// One edit, JSON in the format's own shape, made to the file.
    Edit(String),
    /// What keeps it from compiling.
    Check,
    /// The Work Process unit of `module`, its folder written in `out`, else
    /// beside the design.
    Compile {
        module: String,
        version: (u32, u32, u32),
        out: Option<String>,
    },
}

/// What a line asks of `process`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessAsk {
    pub act: Act,
    /// The design's file.
    pub design: String,
    /// The word of the design's format, the default where none is named.
    pub format: Option<String>,
    /// The folder of module libraries looked in for the format.
    pub path: Option<String>,
}

/// The options of `process` alone, as the line gave them.
#[derive(Clone, Debug, Default)]
pub struct Given {
    path: Option<String>,
    version: Option<(u32, u32, u32)>,
}

/// Take the option at `index`: `None` where it is none of `process`'s;
/// else `Some`, with why where its value is missing or no version.
pub fn take(args: &[&str], index: &mut usize, given: &mut Given) -> Option<Result<(), Refused>> {
    let option = args[*index];

    if !OPTIONS.contains(&option) {
        return None;
    }

    let value = args
        .get(*index + 1)
        .filter(|value| !value.trim().is_empty());
    let said = if option == "--path" {
        given.path = value.map(ToString::to_string);
        value.map_or(
            Err("--path needs a folder of module libraries."),
            |_| Ok(()),
        )
    } else {
        given.version = value.and_then(|value| version(value));
        given.version.map_or(
            Err("--version needs a module's version, <major>.<minor>.<patch>."),
            |_| Ok(()),
        )
    };
    *index += 1;

    Some(said.map_err(Refused::from))
}

fn version(value: &str) -> Option<(u32, u32, u32)> {
    let mut parts = value.split('.').map(|part| part.parse().ok());
    let read = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(read)
}

/// What the line asks: `words` after the command, its options `given`, and
/// `format` and `out` from the options `certificate` shares.
///
/// # Errors
/// The act is none of the four, or it is given a word or an option it does
/// not take, or none where it needs one.
pub fn ask(
    words: &[&str],
    given: Given,
    format: Option<String>,
    out: Option<String>,
) -> Result<ProcessAsk, Refused> {
    let (act, design, rest) = match *words {
        [act, design] => (act, design, None),
        [act, design, rest] => (act, design, Some(rest.to_string())),
        _ => return Err(unread()),
    };
    if act != "compile" && (out.is_some() || given.version.is_some()) {
        let option = if out.is_some() { "--out" } else { "--version" };
        return Err(Refused::Applies {
            option: Cow::Borrowed(option),
            to: "'process compile', of what 'process' does",
        });
    }

    let act = match (act, rest) {
        ("view", None) => Act::View,
        ("check", None) => Act::Check,
        ("edit", Some(edit)) => Act::Edit(edit),
        ("compile", Some(module)) => Act::Compile {
            module,
            version: given.version.unwrap_or(FIRST_VERSION),
            out,
        },
        _ => return Err(unread()),
    };
    Ok(ProcessAsk {
        act,
        design: design.to_string(),
        format,
        path: given.path,
    })
}

fn unread() -> Refused {
    Refused::from(
        "'process' takes view <design>, edit <design> <edit>, check <design> or compile \
         <design> <module>.",
    )
}
