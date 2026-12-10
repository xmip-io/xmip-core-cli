//! A moment as the command line writes it, from Unix nanoseconds, to the
//! tenth of a microsecond its readers have always been given: in a
//! document, `2026-09-11T12:00:00+00:00` with a fraction only where there
//! is one, its trailing zeros dropped; on a line for a person, the
//! round-trip form `2026-09-11T12:00:00.0000000+00:00`. Each is written as
//! it is formatted, into the line or the document that says it.

use std::fmt;

use codec::civil::CivilTime;

/// Ticks of a hundred nanoseconds in a second.
const TICKS_A_SECOND: i64 = 10_000_000;

/// The digits of a second's ticks.
const TICK_DIGITS: usize = 7;

/// The whole seconds and the ticks past them of `unix_nanos`, cut toward
/// zero to the tick as it always was.
fn split(unix_nanos: i64) -> (CivilTime, i64) {
    let ticks = unix_nanos / 100;
    let seconds = ticks.div_euclid(TICKS_A_SECOND);

    (
        CivilTime::from_unix(seconds),
        ticks.rem_euclid(TICKS_A_SECOND),
    )
}

// The date and the time of day, `between` them.
fn date_and_time(f: &mut fmt::Formatter<'_>, at: &CivilTime, between: char) -> fmt::Result {
    write!(
        f,
        "{:04}-{:02}-{:02}{between}{:02}:{:02}:{:02}",
        at.year, at.month, at.day, at.hour, at.minute, at.second
    )
}

/// `unix_nanos` as a document writes a moment.
#[must_use]
pub const fn document(unix_nanos: i64) -> InDocument {
    InDocument(unix_nanos)
}

/// `unix_nanos` in the round-trip form a line for a person says.
#[must_use]
pub const fn round_trip(unix_nanos: i64) -> RoundTrip {
    RoundTrip(unix_nanos)
}

/// `unix_nanos` as `yyyy-MM-dd HH:mm:ss`, to the second, in UTC.
#[must_use]
pub const fn to_the_second(unix_nanos: i64) -> ToTheSecond {
    ToTheSecond(unix_nanos)
}

/// A moment as a document writes it: [`document`].
#[derive(Clone, Copy, Debug)]
pub struct InDocument(i64);

impl fmt::Display for InDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (at, ticks) = split(self.0);
        date_and_time(f, &at, 'T')?;
        if ticks != 0 {
            // The fraction with its trailing zeros dropped.
            let (mut fraction, mut digits) = (ticks, TICK_DIGITS);
            while fraction % 10 == 0 {
                fraction /= 10;
                digits -= 1;
            }
            write!(f, ".{fraction:0digits$}")?;
        }
        f.write_str("+00:00")
    }
}

/// A moment in the round-trip form: [`round_trip`].
#[derive(Clone, Copy, Debug)]
pub struct RoundTrip(i64);

impl fmt::Display for RoundTrip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (at, ticks) = split(self.0);
        date_and_time(f, &at, 'T')?;
        write!(f, ".{ticks:0TICK_DIGITS$}+00:00")
    }
}

/// A moment to the second: [`to_the_second`].
#[derive(Clone, Copy, Debug)]
pub struct ToTheSecond(i64);

impl fmt::Display for ToTheSecond {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (at, _) = split(self.0);
        date_and_time(f, &at, ' ')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEEN: i64 = 1_789_128_000 * 1_000_000_000;

    #[test]
    fn a_moment_is_written_as_a_document_and_a_line_always_wrote_it() {
        assert_eq!(document(SEEN).to_string(), "2026-09-11T12:00:00+00:00");
        assert_eq!(
            document(SEEN + 123_400).to_string(),
            "2026-09-11T12:00:00.0001234+00:00"
        );
        assert_eq!(
            document(SEEN + 123_000).to_string(),
            "2026-09-11T12:00:00.000123+00:00"
        );
        assert_eq!(
            round_trip(SEEN).to_string(),
            "2026-09-11T12:00:00.0000000+00:00"
        );
        assert_eq!(
            round_trip(SEEN + 199).to_string(),
            "2026-09-11T12:00:00.0000001+00:00"
        );
        assert_eq!(to_the_second(SEEN).to_string(), "2026-09-11 12:00:00");
    }
}
