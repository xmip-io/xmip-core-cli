//! What the executable needs beside it and in it: `cli.toml`, the document
//! that says which surface a command reads (ADR-0052 clause 3), copied
//! beside the built `xmip` where it is newer than the one there, as the
//! .NET build kept the newest, so a developer's clone answers as shipped;
//! and, linked into it on Windows in one resource file, what it says it
//! is: the Xmip icon with the command line's badge, which the estate's
//! `Sync-XmipEstate -Brand` makes and copies to `src/icon`, and its version
//! resource, its description `xmip-core-node`'s `executable` (ADR-0053,
//! amendment 2026-12-06).

use std::error::Error;
use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};

const DOCUMENT: &str = "cli.toml";

// A build script speaks to cargo on its standard output, an instruction a
// line, locked once for all of them; a resource that cannot be linked fails
// the build in its words.
fn main() -> Result<(), Box<dyn Error>> {
    let mut cargo = std::io::stdout().lock();
    writeln!(cargo, "cargo::rerun-if-changed={DOCUMENT}")?;
    node::executable::linked(
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        file::linked::icons("src/icon"),
        file::linked::link,
    )?;
    let Ok(root) = std::env::var("CARGO_MANIFEST_DIR") else {
        return Ok(());
    };
    let root = PathBuf::from(root);

    if let Some(beside) = executable_folder() {
        let placed = beside.join(DOCUMENT);
        let written = |path: &Path| {
            std::fs::metadata(path)
                .and_then(|file| file.modified())
                .ok()
        };
        if written(&root.join(DOCUMENT)) > written(&placed)
            && let Err(problem) = std::fs::copy(root.join(DOCUMENT), &placed)
        {
            writeln!(
                cargo,
                "cargo::warning={DOCUMENT} was not copied to {}: {problem}",
                placed.display()
            )?;
        }
    }
    Ok(())
}

// The profile's folder the executable is built into: the one holding the
// `build` folder this build's own output is under, whatever cargo's layout
// beneath it — `<target>/<profile>/build/<package>-<hash>/out` before cargo
// 1.100, `<target>/<profile>/build/<package>/<hash>/out` since — for a
// custom profile and a `--target` triple alike. Counting a fixed number of
// folders up put the document in `build/` once the layout deepened.
fn executable_folder() -> Option<PathBuf> {
    let out = PathBuf::from(std::env::var_os("OUT_DIR")?);
    out.ancestors()
        .find(|folder| folder.file_name() == Some(OsStr::new("build")))
        .and_then(Path::parent)
        .map(Path::to_path_buf)
}
