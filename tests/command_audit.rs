//! Every invocation audited as program `xmip` (ADR-0062): a command's end
//! as Finished or as a Failure with its exit, a line that could not be
//! obeyed as refused — and the executable itself recording a line it
//! refuses.

use std::path::Path;

use audit_file::FileSink;
use file::temporary::Folder;
use xaudit::program_audit::ProgramAudit;
use xmip_core_cli::command_audit::{self, PROGRAM};
use xmip_core_cli::invocation::Invocation;

fn scratch() -> Folder {
    Folder::new("cli-command-audit")
}

fn audit(directory: &Path) -> ProgramAudit {
    ProgramAudit::new(PROGRAM, FileSink::stated(Some(directory)))
}

#[expect(
    clippy::expect_used,
    reason = "an audit the test made that keeps no record fails the test"
)]
fn records(directory: &Path) -> String {
    std::fs::read_to_string(directory.join("audit.toml")).expect("the records should be kept")
}

#[expect(
    clippy::expect_used,
    reason = "a line the test wrote that does not parse fails the test"
)]
fn line(words: &[&str]) -> Invocation {
    Invocation::parse(words).expect("the line should be obeyed")
}

#[test]
fn a_failed_command_lands_as_a_failure_record_with_its_exit_code() {
    let directory = scratch();
    let audit = audit(&directory);
    let invocation = line(&["validate", "missing.xmip"]);

    command_audit::begun(&audit, &invocation);
    command_audit::ended(&audit, &invocation, 2, "No file at missing.xmip.\n");
    let text = records(&directory);

    assert!(text.contains("[[record]]"), "{text}");
    assert!(text.contains("program = \"xmip\""), "{text}");
    assert!(text.contains("action = \"validate\""), "{text}");
    assert!(text.contains("phase = \"Begin\""), "{text}");
    assert!(text.contains("phase = \"Failure\""), "{text}");
    assert!(
        text.contains("message = \"No file at missing.xmip.\""),
        "{text}"
    );
    assert!(text.contains("\"exit\" = \"2\""), "{text}");
}

#[test]
fn an_act_that_may_have_been_done_is_recorded_as_uncertain_and_not_as_failed() {
    let directory = scratch();
    let audit = audit(&directory);
    let scope = configure::fixture::test_cluster().node_scope(0);
    let invocation = line(&["pause", &scope, "--who", "alice"]);

    command_audit::ended(&audit, &invocation, 3, "UNCERTAIN: the line dropped.\n");
    command_audit::ended(&audit, &invocation, 3, "");
    let text = records(&directory);

    assert!(!text.contains("phase = \"Failure\""), "{text}");
    assert!(text.contains("phase = \"Execute\""), "{text}");
    assert!(text.contains("severity = \"Warning\""), "{text}");
    assert!(text.contains("\"outcome\" = \"uncertain\""), "{text}");
    assert!(
        text.contains("message = \"UNCERTAIN: the line dropped.\""),
        "{text}"
    );
    assert!(text.contains("check the state of its object"), "{text}");
}

#[test]
fn an_integration_line_is_recorded_with_its_files_and_never_what_they_hold() {
    let directory = scratch();
    let kept = |name: &str| directory.join(name).display().to_string();
    let said = |action: &str, second: &str| {
        let words = [
            "integration",
            action,
            &kept("site.xmip"),
            second,
            &kept("out.toml"),
        ];
        command_audit::properties(&line(&words))
    };
    std::fs::write(directory.join("package.toml"), "held = \"not told\"").expect("written");

    let imported = said("import", &kept("package.toml"));
    assert_eq!(imported["argument"], "import");
    assert_eq!(imported["cluster"], kept("site.xmip"));
    assert_eq!(imported["package"], kept("package.toml"));
    assert_eq!(imported["output"], kept("out.toml"));
    assert!(!format!("{imported:?}").contains("not told"));

    let exported = said("export", "Order to cash");
    assert_eq!(exported["cluster"], kept("site.xmip"));
    assert_eq!(exported["name"], "Order to cash");
    assert_eq!(exported["output"], kept("out.toml"));
    let filled = said("preprocess", &kept("values.toml"));
    assert_eq!(filled["values"], kept("values.toml"));
}

#[test]
fn a_command_that_exits_zero_is_finished() {
    let directory = scratch();

    command_audit::ended(&audit(&directory), &line(&["abi"]), 0, "");

    assert!(records(&directory).contains("phase = \"Finished\""));
}

#[test]
fn a_line_that_cannot_be_obeyed_is_recorded_as_refused() {
    let directory = scratch();

    command_audit::refused(&audit(&directory), "no such word");
    let text = records(&directory);

    assert!(text.contains("action = \"refused\""), "{text}");
    assert!(text.contains("phase = \"Failure\""), "{text}");
}

#[test]
fn the_executable_records_a_line_it_refuses() {
    let directory = scratch();
    // Both streams read together, to the end: reading one while the other
    // fills its pipe is how a child blocks forever.
    let ran = std::process::Command::new(env!("CARGO_BIN_EXE_xmip"))
        .arg("nonsense")
        .env("XMIP_AUDIT_DIRECTORY", &*directory)
        .output()
        .expect("ran");
    let error = String::from_utf8_lossy(&ran.stderr);

    assert_eq!(ran.status.code(), Some(2));
    assert!(
        error.contains("'nonsense' is not a xmip command"),
        "{error}"
    );
    let text = records(&directory);
    assert!(text.contains("program = \"xmip\""), "{text}");
    assert!(text.contains("action = \"refused\""), "{text}");
    assert!(text.contains("phase = \"Failure\""), "{text}");
}
