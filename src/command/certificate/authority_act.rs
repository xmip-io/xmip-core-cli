//! What each act on the cluster's authority says (ADR-0034, amendment
//! 2026-10-22): the authority set up or inspected with everything it
//! signed, a certificate's standing, a revocation, an export or a backup,
//! and a node's certificate carried across an air gap — requested, signed
//! and imported. Each act is `operate::authority`'s; this renders the
//! answer it gave, `it`, where it did the act.

use std::borrow::Cow;
use std::fmt;
use std::io::Write;

use serde_json::Value;

use super::answer::{Answer, day, document_moment, moment, names, text, texts, upper};
use crate::command::joined;
use crate::json::Json;
use crate::text_table;

/// The authority, set up or inspected: `done` says which.
pub(crate) fn inspected(it: &Value, answer: &mut Answer<'_>, done: &str) -> i32 {
    let list = &it["list"];
    let issued = it["issued"].as_array().map_or_default(Vec::as_slice);
    let revoked = list["revoked"].as_i64().unwrap_or(0);
    let published = text(it, "published");
    let publishing = fmt::from_fn(|f| {
        if published.is_empty() {
            f.write_str("It publishes at no address; give one with --publish http://host:port. ")
        } else {
            write!(f, "Its list and certificate are published at {published}. ")
        }
    });

    answer.said(
        |json| {
            json.string("authority", text(it, "authority"));
            json.string("subject", text(it, "subject"));
            json.moment("notAfter", &document_moment(moment(it, "notAfter")));
            json.string("fingerprint", text(it, "fingerprint"));
            json.string("published", published);
            json.number("listNumber", list["number"].as_i64().unwrap_or(0));
            json.moment(
                "listNextUpdate",
                &document_moment(moment(list, "nextUpdate")),
            );
            json.number("revoked", revoked);
            json.array("issued", |json| {
                for record in issued {
                    json.object_value(|json| fields(json, record));
                }
            });
        },
        &format_args!(
            "{done} {}: {}, valid until {}, SHA-256 {}. {publishing}{} certificate(s) signed, \
             {revoked} revoked.",
            text(it, "authority"),
            text(it, "subject"),
            day(moment(it, "notAfter")),
            text(it, "fingerprint"),
            issued.len(),
        ),
        |output: &mut dyn Write| {
            let mut rows = Vec::with_capacity(issued.len() + 1);
            rows.push(["SERIAL", "SUBJECT", "PURPOSE", "UNTIL", "STANDING"].map(Cow::Borrowed));
            rows.extend(issued.iter().map(|record| {
                [
                    Cow::Borrowed(text(record, "serial")),
                    Cow::Borrowed(text(record, "subject")),
                    Cow::Borrowed(text(record, "purpose")),
                    Cow::Owned(day(moment(record, "notAfter")).to_string()),
                    Cow::Borrowed(standing(record)),
                ]
            }));
            text_table::write(output, "  ", &rows);
        },
    )
}

/// A certificate file's leaf and its standing.
pub(crate) fn read(it: &Value, answer: &mut Answer<'_>) -> i32 {
    let named = texts(it, "names");

    answer.said(
        |json| {
            json.string("certificate", text(it, "certificate"));
            json.string("serial", text(it, "serial"));
            json.string("subject", text(it, "subject"));
            names(json, &named);
            json.moment("notAfter", &document_moment(moment(it, "notAfter")));
            json.moment("renewAt", &document_moment(moment(it, "renewAt")));
            json.string("standing", text(it, "standing"));
        },
        &format_args!(
            "{}: {} ({}), serial {}, valid until {}, renewal due {}: {}.",
            text(it, "certificate"),
            text(it, "subject"),
            joined(&named, ", "),
            text(it, "serial"),
            day(moment(it, "notAfter")),
            day(moment(it, "renewAt")),
            upper(text(it, "standing")),
        ),
        |_: &mut dyn Write| {},
    )
}

/// A certificate revoked.
pub(crate) fn revoked(it: &Value, answer: &mut Answer<'_>) -> i32 {
    answer.said(
        |json| fields(json, it),
        &format_args!(
            "Revoked {} ({}) for {}; the authority's list names it from now.",
            text(it, "serial"),
            text(it, "subject"),
            text(&it["revoked"], "reason"),
        ),
        |_: &mut dyn Write| {},
    )
}

/// The authority's certificate or list written out, or the authority
/// backed up: `written` and `format` as asked, where the runtime said none.
pub(crate) fn written(it: &Value, (written, format): (&str, &str), answer: &mut Answer<'_>) -> i32 {
    let backup = format == "backup";
    let (written, format) = if backup {
        (written, format)
    } else {
        (text(it, "written"), text(it, "format"))
    };
    let copied = texts(it, "copied");
    let sentence = fmt::from_fn(|f| {
        if backup {
            write!(
                f,
                "Backed up the authority into {written}: {} file(s), its key among them. Keep \
                 the copy as the key is kept.",
                copied.len()
            )
        } else {
            write!(f, "Wrote {written} ({format}).")
        }
    });

    answer.said(
        |json| {
            json.string("written", written);
            json.string("format", format);
            json.array("copied", |json| {
                for one in &copied {
                    json.string_value(one);
                }
            });
        },
        &sentence,
        |_: &mut dyn Write| {},
    )
}

/// A node's request made for its certificate, to carry to the authority.
pub(crate) fn requested(it: &Value, node: &str, answer: &mut Answer<'_>) -> i32 {
    let named = texts(it, "names");

    answer.said(
        |json| {
            json.string("node", node);
            json.string("request", text(it, "request"));
            json.string("key", text(it, "key"));
            names(json, &named);
        },
        &format_args!(
            "Made {} for {}. Carry it to the machine that keeps the cluster's authority; {} \
             stays here.",
            text(it, "request"),
            joined(&named, ", "),
            text(it, "key"),
        ),
        |_: &mut dyn Write| {},
    )
}

/// A node's carried `request` signed, its chain written to `written`
/// where one was named.
pub(crate) fn signed(
    it: &Value,
    (request, written): (&str, Option<&str>),
    answer: &mut Answer<'_>,
) -> i32 {
    let named = texts(it, "names");
    let chain = text(it, "chain");
    let tail = fmt::from_fn(|f| match written {
        None => write!(f, ":\n{}", chain.trim_end()),
        Some(path) => write!(f, ": carry {path} back to the node."),
    });

    answer.said(
        |json| {
            json.string("request", request);
            json.string("serial", text(it, "serial"));
            names(json, &named);
            json.moment("notAfter", &document_moment(moment(it, "notAfter")));
            json.string_or_null("written", written);
            json.string("chain", chain);
        },
        &format_args!(
            "Signed {request} for {}, serial {}, valid until {}{tail}",
            joined(&named, ", "),
            text(it, "serial"),
            day(moment(it, "notAfter")),
        ),
        |_: &mut dyn Write| {},
    )
}

/// A carried certificate imported on its node.
pub(crate) fn imported(it: &Value, answer: &mut Answer<'_>) -> i32 {
    let taken = it["anchorTaken"].as_bool().unwrap_or(false);
    let anchor = fmt::from_fn(|f| {
        if taken {
            write!(
                f,
                " The node held no anchor: {} is the authority with SHA-256 {}; compare it by \
                 another way.",
                text(it, "anchors"),
                text(it, "anchorFingerprint")
            )
        } else {
            Ok(())
        }
    });

    answer.said(
        |json| {
            for name in ["certificate", "key", "anchors", "serial"] {
                json.string(name, text(it, name));
            }
            json.moment("notAfter", &document_moment(moment(it, "notAfter")));
            json.moment("renewAt", &document_moment(moment(it, "renewAt")));
            json.string("anchorFingerprint", text(it, "anchorFingerprint"));
            json.boolean("anchorTaken", taken);
        },
        &format_args!(
            "Imported {} as {} and {}, valid until {}; its renewal is due {}.{anchor}",
            text(it, "serial"),
            text(it, "certificate"),
            text(it, "key"),
            day(moment(it, "notAfter")),
            day(moment(it, "renewAt")),
        ),
        |_: &mut dyn Write| {},
    )
}

// One signed certificate's record: its standing where the authority said
// one, revoked where it is, else none.
fn standing(record: &Value) -> &str {
    record["standing"].as_str().unwrap_or_else(|| {
        if record["revoked"].is_object() {
            "revoked"
        } else {
            ""
        }
    })
}

fn fields(json: &mut Json, record: &Value) {
    json.string("serial", text(record, "serial"));
    json.string("subject", text(record, "subject"));
    names(json, &texts(record, "names"));
    json.string("purpose", text(record, "purpose"));
    for name in ["notBefore", "notAfter", "renewAt"] {
        json.moment(name, &document_moment(moment(record, name)));
    }
    json.string("standing", standing(record));
    let revoked = &record["revoked"];
    if revoked.is_object() {
        json.moment("revokedAt", &document_moment(moment(revoked, "at")));
        json.string("reason", text(revoked, "reason"));
    }
}
