//! Why a tool call names no line: its error's message, in the words the
//! client reads.

use std::fmt;

use super::TOOLS;
use crate::command::joined;

/// Why a tool call names no line, said as its error's message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Uncalled {
    /// A name that is no tool.
    NoTool(String),
    /// Arguments that are no object.
    NoObject,
    /// The tool's argument given what reads as an option, or a value of
    /// another kind.
    Argument { named: String, counted: bool },
    /// An option given a value of another kind.
    Kind { named: String, counted: bool },
    /// A flag given what is not true or false.
    Flag(String),
    /// An argument the tool does not take.
    Foreign { named: String, tool: &'static str },
    /// A required argument missing.
    Missing {
        tool: &'static str,
        argument: &'static str,
    },
}

impl fmt::Display for Uncalled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTool(name) => {
                let tools = joined(TOOLS.iter().map(|tool| tool.name), ", ");
                write!(f, "'{name}' is not a tool. The tools are: {tools}.")
            }
            Self::NoObject => f.write_str("arguments is an object."),
            Self::Argument { named, counted } => {
                write!(f, "{named} is a {}, and not an option.", kind(*counted))
            }
            Self::Kind { named, counted } => write!(f, "{named} is a {}.", kind(*counted)),
            Self::Flag(named) => write!(f, "{named} is true or false."),
            Self::Foreign { named, tool } => write!(f, "'{named}' is not an argument of {tool}."),
            Self::Missing { tool, argument } => write!(f, "{tool} needs {argument}."),
        }
    }
}

impl std::error::Error for Uncalled {}

/// The kind of value an argument takes, as the message names it.
const fn kind(counted: bool) -> &'static str {
    if counted { "whole number" } else { "string" }
}
