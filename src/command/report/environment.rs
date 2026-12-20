//! Resolve a folder once, before opening a report. A node file can still
//! be supplied explicitly. Only cluster documents enter the folder menu.

use std::fs;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

use crate::say;

pub(super) fn select(
    folder: &Path,
    interactive: bool,
    error: &mut dyn Write,
) -> Result<String, String> {
    let stdin = io::stdin();
    if interactive
        && stdin.is_terminal()
        && io::stderr().is_terminal()
        && io::stdout().is_terminal()
    {
        choose(folder, Some(&mut stdin.lock()), error)
    } else {
        choose(folder, None, error)
    }
}

fn environment(path: &Path) -> Result<Option<String>, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return Ok(None);
    };
    Ok(operate::design::environment_name(text))
}

fn xmip(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("xmip"))
}

fn choose(
    folder: &Path,
    input: Option<&mut dyn BufRead>,
    error: &mut dyn Write,
) -> Result<String, String> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if xmip(&path)
            && path.is_file()
            && let Some(name) = environment(&path)?
        {
            files.push((path, name));
        }
    }
    files.sort();
    let file = if let [(path, _)] = files.as_slice() {
        path.clone()
    } else {
        let labels: Vec<_> = files
            .iter()
            .enumerate()
            .map(|(i, (path, name))| format!("{}. {name} ({})", i + 1, path.display()))
            .collect();
        let Some(input) = input else {
            return Err(format!(
                "Found {} environments in {}. Supply --configuration <file>. {}",
                files.len(),
                folder.display(),
                labels.join(", ")
            ));
        };
        for label in labels {
            say(error, &label);
        }
        say(
            error,
            if files.is_empty() {
                "Load an .xmip file (Enter cancels)"
            } else {
                "Select a number or load an .xmip file (Enter cancels)"
            },
        );
        error.flush().map_err(|e| e.to_string())?;
        let mut line = String::new();
        input.read_line(&mut line).map_err(|e| e.to_string())?;
        let answer = line.trim();
        if answer.is_empty() {
            return Err("No environment selected.".into());
        }
        if let Ok(number) = answer.parse::<usize>() {
            let index = number.checked_sub(1).and_then(|i| files.get(i));
            index.ok_or("Invalid environment number.")?.0.clone()
        } else {
            let path = PathBuf::from(answer);
            if !xmip(&path) || environment(&path)?.is_none() {
                return Err("Select an .xmip cluster file.".into());
            }
            path
        }
    };
    file.to_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("The file path is not UTF-8: {}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_cluster_documents_are_choices_and_a_filename_breaks_a_name_tie() {
        let folder = file::temporary::Folder::new("cli-environment");
        let dir = folder.join("environments");
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("node.xmip"), "[service]\nshort_name = 'example'").unwrap();
        fs::write(dir.join("snapshot.xmip"), "{}").unwrap();
        let mut output = Vec::new();
        assert!(choose(&dir, None, &mut output).is_err());
        let first = dir.join("A renamed.XMIP");
        fs::copy(configure::fixture::test_cluster().path, &first).unwrap();
        assert_eq!(
            choose(&dir, None, &mut output).unwrap(),
            first.to_string_lossy()
        );
        let other = dir.join("Other.xmip");
        fs::copy(&first, &other).unwrap();
        assert!(choose(&dir, None, &mut output).is_err());
        assert_eq!(output, b"");
        let selected = choose(&dir, Some(&mut &b"2\n"[..]), &mut output).unwrap();
        assert_eq!(selected, other.to_string_lossy());
        assert!(choose(&dir, Some(&mut &b"\n"[..]), &mut output).is_err());
    }
}
