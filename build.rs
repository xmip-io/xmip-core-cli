//! What the executable needs beside it and in it: `cli.toml`, the document
//! that says which surface a command reads (ADR-0052 clause 3), copied
//! beside the built `xmip` where it is newer than the one there, as the
//! .NET build kept the newest, so a developer's clone answers as shipped;
//! and, linked into it on Windows in one resource file, what it says it
//! is: the Xmip icon with the command line's badge, which the estate's
//! `Sync-XmipEstate -Brand` makes and copies to `src/icon`, and its version
//! resource, its description `xmip-core-node`'s `executable` (ADR-0053,
//! amendment 2026-12-06).

use std::path::{Path, PathBuf};

const DOCUMENT: &str = "cli.toml";

fn main() {
    println!("cargo::rerun-if-changed={DOCUMENT}");
    if let Err(problem) = node::executable::linked(
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        file::linked::icons("src/icon"),
        file::linked::link,
    ) {
        panic!("{problem}");
    }
    let Ok(root) = std::env::var("CARGO_MANIFEST_DIR") else {
        return;
    };
    let root = PathBuf::from(root);

    if let Some(beside) = executable_folder() {
        let placed = beside.join(DOCUMENT);
        let written = |path: &Path| {
            std::fs::metadata(path)
                .and_then(|file| file.modified())
                .ok()
        };
        if written(&root.join(DOCUMENT)) > written(&placed) {
            let _ = std::fs::copy(root.join(DOCUMENT), placed);
        }
    }
}

// The profile's folder the executable is built into: three above this
// build's own output, `<target>/<profile>/build/<package>/out`.
fn executable_folder() -> Option<PathBuf> {
    let out = std::env::var("OUT_DIR").ok()?;
    Path::new(&out).ancestors().nth(3).map(Path::to_path_buf)
}
