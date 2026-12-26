//! `xmip list`, `show`, `pause` and `resume` over a fake surface: a row per
//! child with its rolled mood and figures, the evidence beneath a row and
//! the leaf to drill to, what a node is for, and a refused pause on stderr.

#[path = "support/fake.rs"]
mod fake;

use configure::fixture::test_cluster;
use fake::{FakeSurface, leaf};
use observe::{Counted, Health};
use operate::surface::acted::{ActOutcome, ScopeAction};
use operate::surface::english;
use operate::surface::node_capability;
use serde_json::Value;
use xmip_core_cli::command::scope;

fn text(output: Vec<u8>) -> String {
    String::from_utf8_lossy_owned(output)
}

fn listed(surface: &FakeSurface, at: &str, json: bool) -> (i32, String) {
    let mut output = Vec::new();
    let exit = scope::list_scope(surface, at, json, &mut output, &mut std::io::sink());
    (exit, text(output))
}

fn shown(surface: &FakeSurface, at: &str, json: bool) -> (i32, String) {
    let mut output = Vec::new();
    let exit = scope::show_scope(surface, at, json, &mut output, &mut std::io::sink());
    (exit, text(output))
}

#[test]
fn list_shows_one_row_per_child_with_its_rolled_mood_and_figures() {
    let cluster = test_cluster();
    let surface = FakeSurface::new(vec![
        leaf(
            &format!("{}/ReceiveLocation/orders", cluster.node_scope(0)),
            Health::Fine,
            0,
            "",
        ),
        leaf(
            &format!("{}/SendPort/billing", cluster.node_scope(1)),
            Health::Working,
            0,
            "",
        ),
    ]);

    let (exit, output) = listed(&surface, &format!("{}/node", cluster.scope()), false);

    assert_eq!(exit, 0);
    assert!(
        output.contains(&format!("fine       {}", cluster.node_scope(0))),
        "{output}"
    );
    // A node is a container: a Working leaf beneath it rolls up as Holding
    // (ADR-0041), and the row says so.
    assert!(
        output.contains(&format!("holding    {}", cluster.node_scope(1))),
        "{output}"
    );
    assert!(output.contains("Retrying –"), "{output}");
}

#[test]
fn show_says_the_evidence_beneath_the_row() {
    let cluster = test_cluster();
    let at = format!("{}/ReceiveLocation/orders", cluster.node_scope(0));
    let surface = FakeSurface::new(vec![leaf(&at, Health::Holding, 70, "disk full")]);

    let (exit, output) = shown(&surface, &at, false);

    assert_eq!(exit, 0);
    assert!(output.contains(&format!("holding    {at}")), "{output}");
    assert!(output.contains("  disk full"), "{output}");
}

/// A pressure mood is a row like any other (ADR-0076 clause 5): `list`
/// says its figures on one line, `show` each with its meaning, then what
/// the mood means and its evidence beneath, and JSON carries them as
/// `pressure`.
#[test]
fn a_pressure_row_says_its_figures_and_show_says_what_each_means() {
    let cluster = test_cluster();
    let node = cluster.node_scope(0);
    let pool = format!("{node}/pressure/send-pool");
    let mut surface = FakeSurface::new(vec![
        leaf(&pool, Health::Stressed, 83, "holds 40 of 48 threads"),
        leaf(&format!("{node}/pressure/work-pool"), Health::Fine, 0, ""),
    ]);
    surface.measurements.push((Counted::Threads, 40));
    surface.measurements.push((Counted::ThreadsMost, 48));

    // The fine row says its figures on one line; the stressed one says why.
    let (_, listed) = listed(&surface, &format!("{node}/pressure"), false);
    assert!(
        listed.contains("  threads 40  threads_most 48\n"),
        "{listed}"
    );
    assert!(listed.contains("  holds 40 of 48 threads"), "{listed}");

    let (exit, shown_text) = shown(&surface, &pool, false);
    assert_eq!(exit, 0);
    let meaning = english::meaning(Counted::ThreadsMost);
    assert!(
        shown_text.contains(&format!("  threads_most 48  {meaning}")),
        "{shown_text}"
    );
    // The mood says what it means beside its evidence, the GUI's tooltip.
    let stressed = english::mood_meaning(Health::Stressed);
    assert!(
        shown_text.contains(&format!("  {stressed}\n  holds 40 of 48 threads")),
        "{shown_text}"
    );
    assert!(listed.contains(&format!("  {stressed}\n")), "{listed}");

    let (_, json) = shown(&surface, &pool, true);
    let row: Value = serde_json::from_str(&json).expect("JSON");
    assert_eq!(row["pressure"]["threads_most"], 48);
    assert_eq!(row["health"], "stressed");
}

/// A row that is not fine says which leaf explains it, so the next scope to
/// type is on the screen. Until 2026-09-26 `list` said "holding" and nothing
/// else, and `show` said the evidence and never whose it was.
#[test]
fn a_row_that_is_not_fine_names_the_leaf_to_drill_to() {
    let cluster = test_cluster();
    let node = cluster.node_scope(0);
    let surface = FakeSurface::new(vec![
        leaf(
            &format!("{node}/ReceiveLocation/http/json"),
            Health::Fine,
            0,
            "",
        ),
        leaf(
            &format!("{node}/ReceiveLocation/sftp/xml"),
            Health::Done,
            90,
            "refused: key",
        ),
    ]);
    let worst = format!("  worst {node}/ReceiveLocation/sftp/xml: refused: key");

    let (_, list) = listed(&surface, &format!("{}/node", cluster.scope()), false);
    let (_, show) = shown(&surface, &cluster.scope(), false);

    assert!(list.contains(&worst), "{list}");
    assert!(show.contains(&worst), "{show}");
}

/// A node's row says what the node is for, a role a line beneath it, from
/// what it published (the owner, 2026-11-12: *what are nodes purpose*), and
/// in `--toml` as its `purpose`; a row that is not a node's has none.
#[test]
fn a_node_s_row_says_what_the_node_is_for() {
    let cluster = test_cluster();
    let node = cluster.with_role("receiving").name.clone();
    let at = format!("{}/node/{node}", cluster.scope());
    let surface = FakeSurface::new(vec![
        leaf(
            &format!("{at}/capability"),
            Health::Fine,
            0,
            "declares receiving; Node capabilities online; x",
        ),
        leaf(&format!("{at}/ReceiveLocation/orders"), Health::Fine, 0, ""),
    ]);
    let purpose = node_capability::purpose(&["receiving"]);

    let (_, list) = listed(&surface, &format!("{}/node", cluster.scope()), false);
    let (_, show) = shown(&surface, &at, false);
    let (_, json) = shown(&surface, &at, true);
    let (_, stage) = shown(&surface, &format!("{at}/ReceiveLocation"), true);

    let lines: Vec<&str> = list.split('\n').collect();
    let row = lines
        .iter()
        .position(|line| line.contains(&at))
        .expect("the node's row");
    assert_eq!(lines[row + 1], format!("  {purpose}"));
    assert!(show.contains(&format!("  {purpose}")), "{show}");
    let said: Value = serde_json::from_str(&json).expect("JSON");
    assert_eq!(said["purpose"], purpose.as_str());
    let beneath: Value = serde_json::from_str(&stage).expect("JSON");
    assert!(beneath.get("purpose").is_none());
}

#[test]
fn a_refused_pause_goes_to_stderr_with_exit_one() {
    let surface = FakeSurface::new(Vec::new());
    let mut error = Vec::new();

    let exit = scope::apply_scope(
        &surface,
        &test_cluster().scope(),
        (ScopeAction::Pause, "test"),
        false,
        &mut std::io::sink(),
        &mut error,
    );

    assert_eq!(exit, 1);
    assert!(text(error).contains("a fake cannot be paused"));
}

/// A pause sent to a node that never answered may have been done: said
/// uncertain on stderr with an exit of its own, never as a refusal.
#[test]
fn a_pause_that_may_have_been_done_is_uncertain_and_not_refused() {
    let scope = test_cluster().node_scope(0);
    let mut surface = FakeSurface::new(Vec::new());
    surface.acted = (ActOutcome::Uncertain, "the line dropped".to_string());
    let pause = (ScopeAction::Pause, "test");
    let (mut output, mut error, mut json) = (Vec::new(), Vec::new(), Vec::new());

    let exit = scope::apply_scope(&surface, &scope, pause, false, &mut output, &mut error);
    let mut quiet = Vec::new();
    let documented = scope::apply_scope(&surface, &scope, pause, true, &mut json, &mut quiet);

    assert_eq!((exit, documented), (3, 3));
    assert_eq!(text(output), "");
    let said = text(error);
    assert_eq!(said.trim(), "UNCERTAIN: the line dropped");
    let told: Value = serde_json::from_str(&text(json)).expect("JSON");
    assert_eq!(told["outcome"], "uncertain");
    assert_eq!(told["applied"], false);
}

/// A pause its node took says OK, and one asked of a node that did not
/// take it within its door's bound says ASKED: each on stdout with exit
/// zero, and its outcome in the document (ADR-0014, amendment 2026-12-09).
#[test]
fn a_pause_taken_or_asked_goes_to_stdout_with_its_outcome() {
    let scope = test_cluster().node_scope(0);
    for (outcome, word, line) in [
        (ActOutcome::Taken, "taken", "OK. paused"),
        (ActOutcome::Asked, "asked", "ASKED. paused"),
    ] {
        let mut surface = FakeSurface::new(Vec::new());
        surface.acted = (outcome, "paused".to_string());
        let (mut output, mut json) = (Vec::new(), Vec::new());
        let pause = (ScopeAction::Pause, "test");
        let mut error = Vec::new();

        let exit = scope::apply_scope(&surface, &scope, pause, false, &mut output, &mut error);
        let documented = scope::apply_scope(&surface, &scope, pause, true, &mut json, &mut error);

        assert_eq!((exit, documented), (0, 0), "{word}");
        assert_eq!(text(output).trim(), line);
        let said: Value = serde_json::from_str(&text(json)).expect("JSON");
        assert_eq!(said["outcome"], word);
        assert_eq!(said["applied"], outcome == ActOutcome::Taken);
        assert!(error.is_empty(), "{word}");
    }
}
