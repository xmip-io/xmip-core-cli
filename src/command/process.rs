//! `xmip process <act> <design>`: a Work Process design viewed, edited,
//! checked or compiled (ADR-0066; open problem 217), by the runtime's one
//! rule for every surface (`runtime::process_design`, which
//! `xmip_operate.h` section 31 answers by). The files are read and written
//! here and the answer rendered; what a design means is its format's.
//!
//! The command line links BPMN 2.0 and carries it as any program does; a
//! format on `--path` is found the same way.

use std::io::Write;
use std::path::Path;

use process_bpmn::Bpmn;
use runtime::process_design::{self as design, Format, Named, Unit};
use serde_json::json;

use crate::command;
use crate::invocation::Invocation;
use crate::invocation::process_arguments::{Act, ProcessAsk};
use crate::say;

/// Answer the line's `process`: exit 2 where there is no design, 1 where
/// it, the edit or the compile is refused or its check found a problem.
pub fn run(invocation: &Invocation, output: &mut dyn Write, error: &mut dyn Write) -> i32 {
    let toml = invocation.format.structured();
    let Some(asked) = &invocation.process else {
        crate::refuse(error, "'process' needs an act and a design.", toml);
        return 2;
    };
    if !Path::new(&asked.design).is_file() {
        let none = format_args!("No file at {}.", asked.design);
        crate::refuse(error, &none, toml);
        return 2;
    }

    match answered(asked, toml, output, error) {
        Ok(exit) => exit,
        Err(refused) => {
            crate::refuse(error, &refused, toml);
            1
        }
    }
}

fn answered(
    asked: &ProcessAsk,
    toml: bool,
    output: &mut dyn Write,
    error: &mut dyn Write,
) -> Result<i32, String> {
    runtime::provided::carry(process::export::design_format::<Bpmn>)?;
    let text = std::fs::read_to_string(&asked.design)
        .map_err(|failure| format!("{}: {failure}", asked.design))?;
    let format = Format {
        named: asked.format.as_deref(),
        path: asked.path.as_deref().map(Path::new),
    };

    match &asked.act {
        Act::View => {
            let drawn = design::view(&text, format)?;
            let drawn: serde_json::Value = serde_json::from_str(&drawn)
                .map_err(|unread| format!("the design format answered no JSON: {unread}"))?;
            say(output, &format_args!("{drawn:#}"));
        }
        Act::Edit(edit) => {
            let edited = design::edit(&text, edit, format)?;
            keep(&asked.design, &edited)?;
            let file = command::full(&asked.design);
            if toml {
                say(output, &json!({ "file": file }));
            } else {
                say(output, &format_args!("Wrote {}", file.display()));
            }
        }
        Act::Check => {
            let problems = design::check(&text, format)?;
            return Ok(checked(&asked.design, &problems, toml, output, error));
        }
        Act::Compile {
            module,
            version,
            out,
        } => {
            let path = Path::new(&asked.design);
            let file = path.file_name().unwrap_or_default().to_string_lossy();
            let named = Named {
                design: &file,
                module,
                version: *version,
            };
            let unit = design::compile(&text, &named, format)?;
            let beside = path.parent().unwrap_or_else(|| Path::new(""));
            let within = out.as_deref().map_or(beside, Path::new);
            written(&unit, within, toml, output)?;
        }
    }
    Ok(0)
}

// What a check found, as `validate` says a verdict: on the output where
// there is nothing wrong, else each problem on the error writer; the whole
// record on the output for a program.
fn checked(
    design: &str,
    problems: &[process::Refusal],
    toml: bool,
    output: &mut dyn Write,
    error: &mut dyn Write,
) -> i32 {
    if toml {
        let said: Vec<_> = problems
            .iter()
            .map(|problem| json!({ "at": problem.at, "why": problem.why }))
            .collect();
        let compiles = problems.is_empty();
        say(
            output,
            &json!({ "design": design, "compiles": compiles, "problems": said }),
        );
    } else if problems.is_empty() {
        say(output, &format_args!("{design} compiles"));
    } else {
        for problem in problems {
            say(error, problem);
        }
    }
    i32::from(!problems.is_empty())
}

// The unit's folder in `within`, made where it is missing, and each of its
// files written whole: a design compiled again replaces what it generated.
fn written(unit: &Unit, within: &Path, toml: bool, output: &mut dyn Write) -> Result<(), String> {
    let folder = within.join(&unit.folder);
    let mut files = Vec::new();
    for (name, text) in &unit.files {
        let path = folder.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|failure| format!("{}: {failure}", parent.display()))?;
        }
        let path = path.to_string_lossy();
        keep(&path, text)?;
        files.push(command::full(&path));
    }

    if toml {
        say(output, &json!({ "crate": unit.folder, "files": files }));
    } else {
        for file in files {
            say(output, &format_args!("Wrote {}", file.display()));
        }
    }
    Ok(())
}

fn keep(path: &str, text: &str) -> Result<(), String> {
    operate::document::keep(path, text.as_bytes(), || true).map_err(|refused| refused.to_string())
}
