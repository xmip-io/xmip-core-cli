//! Why a line cannot be obeyed, in the sentence the command line always
//! said: the executable says it on standard error and exits 2, and `mcp`
//! answers a tool with it.

use std::borrow::Cow;
use std::fmt;

/// Why a line cannot be obeyed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// A word that reads as an option and is none of `xmip`'s.
    NoOption(String),
    /// A first bare word that names no command.
    NoCommand(String),
    /// A command given more arguments than it takes, or fewer.
    Arguments {
        command: String,
        fewest: usize,
        most: usize,
    },
    /// An option the command does not take, and the commands that do.
    Applies {
        option: Cow<'static, str>,
        to: &'static str,
    },
    /// Any other rule of the line, in its sentence.
    Said(Cow<'static, str>),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoOption(word) => write!(f, "'{word}' is not a xmip option. Try 'xmip help'."),
            Self::NoCommand(word) => write!(f, "'{word}' is not a xmip command. Try 'xmip help'."),
            Self::Arguments {
                command,
                fewest,
                most,
            } => {
                if *most > 1 {
                    return write!(
                        f,
                        "'{command}' takes {fewest} to {most} arguments. Try 'xmip help'."
                    );
                }
                let takes = if *most == 0 {
                    "no argument"
                } else if *fewest == 0 {
                    "at most one argument"
                } else {
                    "exactly one argument"
                };
                write!(f, "'{command}' takes {takes}. Try 'xmip help'.")
            }
            Self::Applies { option, to } => write!(f, "{option} only applies to {to}."),
            Self::Said(words) => f.write_str(words),
        }
    }
}

impl std::error::Error for Refused {}

impl From<&'static str> for Refused {
    fn from(words: &'static str) -> Self {
        Self::Said(Cow::Borrowed(words))
    }
}

impl From<String> for Refused {
    fn from(words: String) -> Self {
        Self::Said(Cow::Owned(words))
    }
}
