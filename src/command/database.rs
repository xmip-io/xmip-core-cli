//! `xmip database <server> --from <version> [--to <version>] [--out
//! <folder>]`: the scripts that upgrade each database on a server from the
//! schema version it holds to a later one (ADR-0015, amendment 2026-10-20),
//! said or written into a folder, never over a file. The scripts are
//! `operate::database`'s, over Xmip Storage's schema; only the rendering is
//! here.

use std::fmt::Display;
use std::io::Write;
use std::path::PathBuf;

use operate::database::{self, Upgrade};

use crate::command;
use crate::invocation::Invocation;
use crate::invocation::database_arguments::DatabaseAsk;
use crate::json::Json;
use crate::say;

/// Answer the line's `database`.
pub fn run(invocation: &Invocation, output: &mut dyn Write, error: &mut dyn Write) -> i32 {
    let unasked;
    let asked = if let Some(asked) = &invocation.database {
        asked
    } else {
        unasked = DatabaseAsk {
            server: invocation.argument.clone(),
            from: 0,
            to: 0,
            out: None,
        };
        &unasked
    };

    answer(asked, invocation.format.structured(), output, error)
}

/// Answer `asked`: exit 0 with the scripts, 1 where the upgrade or its
/// writing is refused.
pub fn answer(
    asked: &DatabaseAsk,
    json: bool,
    output: &mut dyn Write,
    error: &mut dyn Write,
) -> i32 {
    let upgrade = match database::upgrade(&asked.server, asked.from, asked.to) {
        Ok(upgrade) => upgrade,
        Err(refused) => return refuse(&refused, json, error),
    };
    let written = match &asked.out {
        Some(folder) => match database::write(&upgrade, &command::full(folder)) {
            Ok(paths) => Some(paths),
            Err(refused) => return refuse(&refused, json, error),
        },
        None => None,
    };

    if json {
        say(
            output,
            &Json::document(|json| document(json, &asked.server, &upgrade, written.as_deref())),
        );
        return 0;
    }

    for (at, (name, text)) in upgrade.scripts.iter().enumerate() {
        match &written {
            None => say(output, &format_args!("-- {name}\n{text}")),
            Some(paths) => say(output, &format_args!("Wrote {}", paths[at].display())),
        }
    }
    0
}

// Why the upgrade or its writing was refused, on the error writer: its
// words, or a document saying them. Exit 1.
fn refuse(refused: &impl Display, json: bool, error: &mut dyn Write) -> i32 {
    crate::refuse(error, refused, json);
    1
}

fn document(json: &mut Json, server: &str, upgrade: &Upgrade, written: Option<&[PathBuf]>) {
    json.string("server", server);
    json.number("version", upgrade.version);
    json.array("scripts", |json| {
        for (at, (name, text)) in upgrade.scripts.iter().enumerate() {
            json.object_value(|json| {
                json.string("name", name);
                match written {
                    None => json.string("text", text),
                    Some(paths) => json.string("written", &paths[at].display()),
                }
            });
        }
    });
}
