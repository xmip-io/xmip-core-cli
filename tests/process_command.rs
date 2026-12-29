//! `xmip process`: the line's act, design and options; a line that cannot
//! be obeyed refused in words; and a design viewed, edited in place,
//! checked and compiled to its unit's files, through the BPMN 2.0 the
//! command line carries.

use std::path::Path;

use file::temporary::Folder;
use xmip_core_cli::command::process;
use xmip_core_cli::command_audit;
use xmip_core_cli::invocation::Invocation;
use xmip_core_cli::invocation::process_arguments::{Act, ProcessAsk};

const DESIGN: &str = "<definitions xmlns=\"http://www.omg.org/spec/BPMN/20100524/MODEL\" \
                      id=\"D\" targetNamespace=\"urn:example\"><process id=\"Orders\" \
                      isExecutable=\"true\"><startEvent id=\"S\"/><endEvent id=\"E\"/>\
                      <sequenceFlow id=\"F\" sourceRef=\"S\" targetRef=\"E\"/></process>\
                      </definitions>";

const FLOW: &str = "<sequenceFlow id=\"F\" sourceRef=\"S\" targetRef=\"E\"/>";

#[expect(
    clippy::expect_used,
    reason = "a line the test wrote that does not parse fails the test"
)]
fn parse(words: &[&str]) -> Invocation {
    Invocation::parse(words).expect("the line should be obeyed")
}

#[expect(
    clippy::expect_used,
    reason = "a line the test wrote to be refused that parses fails the test"
)]
fn refused(words: &[&str]) -> String {
    Invocation::parse(words)
        .expect_err("the line should be refused")
        .to_string()
}

fn run(words: &[&str]) -> (i32, String, String) {
    let (mut output, mut error) = (Vec::new(), Vec::new());
    let exit = process::run(&parse(words), &mut output, &mut error);
    (
        exit,
        String::from_utf8_lossy_owned(output),
        String::from_utf8_lossy_owned(error),
    )
}

#[expect(clippy::expect_used, reason = "a design not written fails the test")]
fn design(folder: &Path, text: &str) -> String {
    let path = folder.join("orders.bpmn");
    std::fs::write(&path, text).expect("the design should be written");
    path.to_string_lossy().into_owned()
}

#[test]
fn the_line_names_the_act_the_design_and_what_the_act_takes() {
    assert_eq!(
        parse(&["process", "view", "a.bpmn", "--path", "modules"]).process,
        Some(ProcessAsk {
            act: Act::View,
            design: "a.bpmn".into(),
            format: None,
            path: Some("modules".into()),
        })
    );
    let line = [
        "process",
        "compile",
        "a.sw",
        "flow",
        "--version",
        "1.2.3",
        "--out",
        "units",
        "--format",
        "other",
    ];
    assert_eq!(
        parse(&line).process,
        Some(ProcessAsk {
            act: Act::Compile {
                module: "flow".into(),
                version: (1, 2, 3),
                out: Some("units".into()),
            },
            design: "a.sw".into(),
            format: Some("other".into()),
            path: None,
        })
    );
}

#[test]
fn a_line_that_cannot_be_obeyed_is_refused_in_words() {
    let node = configure::fixture::test_cluster().node(0).name.clone();
    for (words, said) in [
        (&["process", "view"][..], "takes 2 to 3 arguments"),
        (&["process", "draw", "a.bpmn"], "'process' takes view"),
        (&["process", "view", "a.bpmn", "b"], "'process' takes view"),
        (&["process", "edit", "a.bpmn"], "'process' takes view"),
        (&["process", "compile", "a.bpmn"], "'process' takes view"),
        (
            &["process", "check", "a.bpmn", "--out", "x"],
            "--out only applies to 'process compile'",
        ),
        (
            &["process", "check", "a.bpmn", "--version", "1.0.0"],
            "--version only applies to 'process compile'",
        ),
        (
            &["process", "compile", "a.bpmn", "m", "--version", "1.0"],
            "--version needs",
        ),
        (
            &["process", "compile", "a.bpmn", "m", "--version", "1.0.0.0"],
            "--version needs",
        ),
        (&["process", "view", "a.bpmn", "--path"], "--path needs"),
        (
            &["process", "view", "a.bpmn", "--node", &node],
            "only apply to 'certificate'",
        ),
        (
            &["process", "view", "a.bpmn", "--local", "xmip-node"],
            "no live target",
        ),
        (
            &["validate", "a.xmip", "--path", "modules"],
            "--path only applies to 'process'",
        ),
    ] {
        let why = refused(words);
        assert!(why.contains(said), "{words:?}: {why}");
    }
}

#[test]
fn a_design_is_viewed_and_edited_in_its_file() {
    let folder = Folder::new("cli-process-edit");
    let path = design(&folder, DESIGN);

    let (exit, drawn, error) = run(&["process", "view", &path]);
    assert_eq!(exit, 0, "{error}");
    let drawn: serde_json::Value = serde_json::from_str(&drawn).expect("one document");
    assert_eq!(drawn["process"], "Orders");

    let rename = r#"{"edit":"rename","id":"S","name":"Order in"}"#;
    let (exit, said, error) = run(&["process", "edit", &path, rename]);
    assert_eq!(exit, 0, "{error}");
    assert!(said.starts_with("Wrote "), "{said}");
    let edited = std::fs::read_to_string(&path).expect("the design");
    assert!(edited.contains("name=\"Order in\""), "{edited}");
    assert!(edited.contains(FLOW), "the rest as it was: {edited}");

    for edit in ["rename", r#"{"edit":"explode"}"#] {
        let (exit, _, why) = run(&["process", "edit", &path, edit]);
        assert_eq!(exit, 1);
        assert!(why.starts_with("not a design edit: "), "{why}");
    }
    let kept = std::fs::read_to_string(&path).expect("the design");
    assert_eq!(kept, edited, "a refused edit writes nothing");
}

#[test]
fn a_check_exits_by_whether_the_design_compiles() {
    let folder = Folder::new("cli-process-check");
    let path = design(&folder, DESIGN);
    assert_eq!(
        run(&["process", "check", &path]),
        (0, format!("{path} compiles\n"), String::new())
    );

    let path = design(&folder, &DESIGN.replace(FLOW, ""));
    let (exit, _, why) = run(&["process", "check", &path]);
    assert_eq!(exit, 1);
    assert!(why.contains("S: leads nowhere"), "{why}");
    let (exit, said, _) = run(&["process", "check", &path, "--toml"]);
    let said: serde_json::Value = serde_json::from_str(&said).expect("one document");
    assert_eq!((exit, &said["compiles"]), (1, &false.into()));
    assert!(
        said["problems"]
            .as_array()
            .is_some_and(|all| all.iter().any(|one| one["at"] == "S")),
        "{said}"
    );

    let (exit, _, why) = run(&["process", "check", "no-such.bpmn"]);
    assert_eq!((exit, why.as_str()), (2, "No file at no-such.bpmn.\n"));
}

#[test]
fn a_compile_writes_the_unit_and_writes_it_again() {
    let folder = Folder::new("cli-process-compile");
    let path = design(&folder, DESIGN);
    let line = ["process", "compile", &path, "orders-flow"];
    for _ in 0..2 {
        let (exit, said, error) = run(&line);
        assert_eq!(exit, 0, "{error}");
        assert_eq!(said.lines().count(), 3, "{said}");
    }
    let unit = folder.join("orders-flow");
    for (file, holds) in [
        ("Cargo.toml", "[package]"),
        ("src/lib.rs", "export_work_process!"),
        ("module.toml", "offline = true"),
    ] {
        let text = std::fs::read_to_string(unit.join(file)).expect(file);
        assert!(text.contains(holds), "{file}: {text}");
    }

    let elsewhere = folder.join("units");
    let out = elsewhere.to_string_lossy();
    let (exit, _, error) = run(&["process", "compile", &path, "m", "--out", &out]);
    assert_eq!(exit, 0, "{error}");
    assert!(elsewhere.join("m").join("module.toml").is_file());

    let (exit, _, why) = run(&["process", "compile", &path, "1st"]);
    assert_eq!(exit, 1);
    assert!(why.contains("cannot begin with a digit"), "{why}");
}

#[test]
fn a_format_nobody_provides_is_refused_naming_what_there_is() {
    let folder = Folder::new("cli-process-format");
    let path = design(&folder, DESIGN);
    let (exit, _, why) = run(&["process", "view", &path, "--format", "none-such"]);
    assert_eq!(exit, 1);
    assert!(why.contains("there is bpmn"), "{why}");
}

/// The audit says what was asked of which file, and never an edit's words.
#[test]
fn the_audit_names_the_design_and_never_what_the_edit_says() {
    let edit = r#"{"edit":"rename","id":"S","name":"Order in"}"#;
    let said = command_audit::properties(&parse(&["process", "edit", "a.bpmn", edit]));
    assert_eq!(said["argument"], "edit");
    assert!(said["design"].ends_with("a.bpmn"), "{said:?}");
    assert!(
        said.values().all(|value| !value.contains("Order in")),
        "{said:?}"
    );
}
