//! How a reply is written, as the line asks: for a person, or a program.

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
