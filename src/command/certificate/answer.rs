//! What every certificate act says: its record as a document, or its
//! sentence for a person and what follows it; a refusal on stderr, as a
//! document where one was asked for; and a moment as an act says it.

use std::fmt::{self, Display, Write as _};
use std::io::Write;

use codec::civil::CivilTime;
use serde_json::Value;

use crate::json::Json;
use crate::say;
use crate::time::{self, InDocument};

/// Where an act's answer goes, and in which form.
pub(crate) struct Answer<'a> {
    pub(crate) json: bool,
    pub(crate) output: &'a mut dyn Write,
    pub(crate) error: &'a mut dyn Write,
}

impl Answer<'_> {
    /// Refused: `refused` on stderr, as a document where one was asked for;
    /// exit 1.
    pub(crate) fn refused(&mut self, refused: &(impl Display + ?Sized)) -> i32 {
        if self.json {
            say(
                self.error,
                &Json::document(|json| json.string("refused", refused)),
            );
        } else {
            say(self.error, refused);
        }
        1
    }

    /// Said: the document `fields` writes, or `sentence` and what `more`
    /// writes after it; exit 0.
    pub(crate) fn said(
        &mut self,
        fields: impl FnOnce(&mut Json),
        sentence: &(impl Display + ?Sized),
        more: impl FnOnce(&mut dyn Write),
    ) -> i32 {
        if self.json {
            say(self.output, &Json::document(fields));
        } else {
            say(self.output, sentence);
            more(self.output);
        }
        0
    }
}

/// A text member of an answer; empty where it is none.
pub(crate) fn text<'v>(answer: &'v Value, name: &str) -> &'v str {
    answer[name].as_str().unwrap_or_default()
}

/// A list of texts of an answer, borrowed from it; empty where it is none.
pub(crate) fn texts<'v>(answer: &'v Value, name: &str) -> Vec<&'v str> {
    answer[name].as_array().map_or_default(|all| {
        all.iter()
            .map(|one| one.as_str().unwrap_or_default())
            .collect()
    })
}

/// A text in capitals, as a sentence says a standing.
pub(crate) fn upper(text: &str) -> impl Display + '_ {
    fmt::from_fn(move |f| {
        text.chars()
            .flat_map(char::to_uppercase)
            .try_for_each(|capital| f.write_char(capital))
    })
}

/// A moment of an answer, Unix seconds.
pub(crate) fn moment(answer: &Value, name: &str) -> i64 {
    answer[name].as_i64().unwrap_or(0)
}

/// A moment, Unix seconds, as a document writes it.
pub(crate) const fn document_moment(seconds: i64) -> InDocument {
    time::document(seconds.saturating_mul(1_000_000_000))
}

/// A moment, Unix seconds, as a person reads it: `2026-10-22 12:00 UTC`.
pub(crate) fn day(seconds: i64) -> impl Display {
    let at = CivilTime::from_unix(seconds);

    fmt::from_fn(move |f| {
        write!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02} UTC",
            at.year, at.month, at.day, at.hour, at.minute
        )
    })
}

/// The names, as a document writes them.
pub(crate) fn names(json: &mut Json, names: &[&str]) {
    json.array("names", |json| {
        for name in names {
            json.string_value(name);
        }
    });
}
