//! `xmip report`'s line read (ADR-0072, amendment 2026-11-10): the
//! Report's name, `--configuration`, `--parameter`, `--row` and
//! `--publication` its own, and `--node` shared with `certificate`. What the
//! command answers is `report_command.rs`'s.

use xmip_core_cli::command::Command;
use xmip_core_cli::invocation::Invocation;
use xmip_core_cli::invocation::report_arguments::ReportAsk;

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

#[test]
fn the_line_names_the_report_and_what_its_quest_probes() {
    let all = parse(&["report"]);
    assert_eq!(all.command, Command::Report);
    assert_eq!(all.report, Some(ReportAsk::default()));
    assert_eq!(all.report.and_then(|ask| ask.configuration), None);

    let cluster = configure::fixture::test_cluster();
    let node = cluster.node(0).name.clone();
    let probing = parse(&[
        "report",
        "q",
        "--configuration",
        "cluster.xmip",
        "--node",
        &node,
        "--parameter",
        "p",
        "--row",
        "r",
        "--publication",
        "published.xmip",
        "--json",
    ]);
    assert_eq!(
        probing.report,
        Some(ReportAsk {
            name: "q".into(),
            configuration: Some("cluster.xmip".into()),
            parameter: Some("p".into()),
            row: Some("r".into()),
            node: Some(node),
            publication: Some("published.xmip".into()),
        })
    );
    assert_eq!(probing.certificate, None);
}

#[test]
fn a_line_that_cannot_be_obeyed_is_refused_in_words() {
    let cluster = configure::fixture::test_cluster();
    let node = cluster.node(0).name.clone();

    assert!(refused(&["report", "--configuration", "c"]).contains("needs the Report to open"));
    assert!(refused(&["report", "Q", "--parameter", "GDPR"]).contains("--configuration <path>"));
    assert!(refused(&["report", "Q", "--node", &node]).contains("--configuration <path>"));
    assert!(refused(&["report", "Q", "--publication", "p"]).contains("--configuration <path>"));
    assert!(refused(&["report", "Q", "--publication"]).contains("the path of a publication"));
    assert_eq!(
        refused(&["health", "x", "--row", "r"]),
        "--row only applies to 'report'."
    );
    assert_eq!(
        refused(&["health", "x", "--publication", "p"]),
        "--publication only applies to 'report'."
    );
    assert_eq!(
        refused(&[
            "certificate",
            "--configuration",
            "c",
            "--operator",
            "a@example.org"
        ]),
        "--configuration only applies to 'report'."
    );
    assert!(
        refused(&["report", "--act", "pause"]).contains("only applies to 'event-subscriptions'")
    );
    assert_eq!(
        refused(&["report", "--severity", "x"]),
        "--severity only applies to 'audit'."
    );
    assert!(refused(&["report", "a", "b"]).contains("at most one argument"));
}
