//! Rows as a person reads them: each column as wide as its widest cell, two
//! spaces between, the last cell as it is and nothing trailing.

use std::fmt;
use std::io::Write;

/// Write `rows`, each line opening with `indent`; nothing for none. A row is
/// any run of cells, an array or a `Vec`, and a cell any text, borrowed or
/// owned; each line is put together in one buffer kept for every row.
pub fn write<R, S>(output: &mut dyn Write, indent: &str, rows: &[R])
where
    R: AsRef<[S]>,
    S: AsRef<str>,
{
    let Some(first) = rows.first() else {
        return;
    };

    let widths: Vec<usize> = (0..first.as_ref().len())
        .map(|column| {
            rows.iter()
                .map(|row| {
                    row.as_ref()
                        .get(column)
                        .map_or(0, |cell| width(cell.as_ref()))
                })
                .max()
                .unwrap_or(0)
        })
        .collect();

    let mut line = String::new();
    for row in rows {
        let row = row.as_ref();
        line.clear();
        line.push_str(indent);
        for (column, cell) in row.iter().enumerate() {
            let cell = cell.as_ref();
            if column > 0 {
                line.push_str("  ");
            }
            line.push_str(cell);
            if column + 1 < row.len() {
                let pad = widths
                    .get(column)
                    .copied()
                    .unwrap_or(0)
                    .saturating_sub(width(cell));
                line.extend(std::iter::repeat_n(' ', pad));
            }
        }
        crate::say(output, line.trim_end());
    }
}

/// How wide a cell is, counted as .NET pads a column: in UTF-16 units.
#[must_use]
pub fn width(cell: &str) -> usize {
    cell.encode_utf16().count()
}

/// `text` padded with spaces to `width` UTF-16 units on its right, as
/// .NET's `{text,-width}` pads it, written as it is formatted.
#[must_use]
pub const fn left(text: &str, width: usize) -> Left<'_> {
    Left { text, width }
}

/// Text padded on its right to a width, as [`left`] says.
#[derive(Clone, Copy, Debug)]
pub struct Left<'a> {
    text: &'a str,
    width: usize,
}

impl fmt::Display for Left<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let pad = self.width.saturating_sub(width(self.text));
        write!(f, "{}{:pad$}", self.text, "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_are_as_wide_as_their_widest_and_the_last_trails_nothing() {
        let rows = [["a", "bb", "c"], ["aaa", "b", ""]];
        let mut out = Vec::new();

        write(&mut out, "  ", &rows);

        assert_eq!(
            String::from_utf8(out).expect("UTF-8"),
            "  a    bb  c\n  aaa  b\n"
        );
        assert_eq!(left("ab", 4).to_string(), "ab  ");
        assert_eq!(left("😀", 3).to_string(), "😀 ");
    }
}
