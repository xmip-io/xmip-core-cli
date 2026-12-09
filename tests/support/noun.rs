//! What the nouns' tests share: a publication written to a folder of its
//! own and read as a snapshot, a line answered by the noun it names, and
//! the words a person reads found in their order whatever the spacing.
//!
//! A helper here fails the test that called it where what the test wrote
//! does not hold — a folder it cannot write, a line it wrote that does not
//! parse — as an `expect` in the test itself would.

// `allow`, not `expect`: each test file mounts this module and uses its own
// part, so what is dead differs from one test crate to the next, and an
// `expect` would go unfulfilled in a crate that uses every part.
#![allow(dead_code, reason = "each test file uses its own part")]

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use file::temporary::Folder;
use operate::surface::OperatorSurface;
use operate::surface::snapshot::SnapshotSurface;
use xmip_core_cli::command::noun;
use xmip_core_cli::invocation::Invocation;
use xmip_core_cli::run::Writers;
use xmip_core_cli::system::user;

/// A publication in a folder of its own, gone with it.
pub(crate) struct Published {
    folder: Folder,
    pub(crate) file: PathBuf,
}

impl Published {
    /// `text` written as `<cluster>-snapshot.xmip` in a new folder.
    #[expect(
        clippy::expect_used,
        reason = "a test's own folder that takes no file fails the test"
    )]
    pub(crate) fn new(kind: &str, cluster: &str, text: &str) -> Self {
        let folder = Folder::new(&format!("cli-{kind}"));
        let file = folder.join(format!("{cluster}-snapshot.xmip"));
        std::fs::write(&file, text).expect("the publication should be written");

        Self { folder, file }
    }

    /// The publication's surface.
    pub(crate) fn surface(&self) -> SnapshotSurface {
        SnapshotSurface::new(&self.file, Arc::new(xcore::SystemClock))
    }

    /// Another file in its folder, written with `text`.
    #[expect(
        clippy::expect_used,
        reason = "a test's own folder that takes no file fails the test"
    )]
    pub(crate) fn beside(&self, name: &str, text: &str) -> PathBuf {
        let file = self.folder.join(name);
        std::fs::write(&file, text).expect("the file should be written");
        file
    }
}

/// The line `args` says, which must parse.
#[expect(
    clippy::panic,
    reason = "a line the test wrote that does not parse fails the test, with its refusal"
)]
pub(crate) fn line(args: &[&str]) -> Invocation {
    Invocation::parse(args).unwrap_or_else(|problem| panic!("{problem}"))
}

/// Why the line `args` cannot be obeyed.
#[expect(
    clippy::expect_used,
    reason = "a line the test wrote to be refused that parses fails the test"
)]
pub(crate) fn refused(args: &[&str]) -> String {
    Invocation::parse(args)
        .expect_err("the line should be refused")
        .to_string()
}

/// What `invocation`'s noun answered over `surface`, its input `input`:
/// its exit, its output and its error.
pub(crate) fn run(
    surface: &dyn OperatorSurface,
    invocation: &Invocation,
    input: &str,
) -> (i32, String, String) {
    let who = operate::surface::acted::who(invocation.who.as_deref(), user::name());
    let (mut output, mut error) = (Vec::new(), Vec::new());
    let mut input = input.as_bytes();
    let stop = AtomicBool::new(false);
    let exit = noun::answer(
        surface,
        invocation,
        &who,
        &mut Writers {
            output: &mut output,
            error: &mut error,
            input: &mut input,
            stop: &stop,
        },
    );

    (
        exit,
        String::from_utf8_lossy_owned(output),
        String::from_utf8_lossy_owned(error),
    )
}

/// Whether `parts` stand in `text` in their order, each run of white space
/// between them of any length, as a person's columns hold them.
pub(crate) fn in_order(text: &str, parts: &[&str]) -> bool {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let wanted = parts
        .iter()
        .map(|part| part.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join(" ");
    collapsed.contains(&wanted)
}

/// A JSON document, read.
#[expect(
    clippy::panic,
    reason = "an answer that is no JSON document fails the test, with the text"
)]
pub(crate) fn document(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap_or_else(|unread| panic!("{unread}: {text}"))
}
