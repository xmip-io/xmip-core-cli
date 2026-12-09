//! `xmip instances`: the line names a Work Process and where, and opens one
//! Instance with `--instance`; the list says each Instance's state, what it
//! waits for, its keys and values, and the Messages that failed in its
//! queue with the action that resumes one, as text and as a document; an
//! Instance declares no action, so --act takes a Journey's on the Journeys
//! that failed there (ADR-0066, amendment 2026-11-25; ADR-0052, amendment
//! 2026-12-09). The list is newest started first, or as `--sort` and
//! `--order` ask (ADR-0066, amendment 2026-12-08).

#[path = "support/noun.rs"]
mod noun_support;

use configure::fixture::{TestCluster, test_cluster};
use operate::surface::snapshot::NOT_ACTED;
use xmip_core_cli::command::Command;

use noun_support::{Published, document, in_order, line, refused, run};

/// The test cluster's first node runs `Order in parts`: one Instance
/// waiting for the rest of its order, one failed by a Message that waits in
/// its queue.
fn published() -> (TestCluster, Published) {
    let cluster = test_cluster();
    let text = format!(
        "node = \"{}\"\n\
         [[work_process_instances]]\n\
         node = \"{}\"\n\
         work_process = \"Order in parts\"\n\
         failed_count = 1\n\
         [[work_process_instances.instances]]\n\
         instance = \"i-1\"\n\
         state = \"waiting\"\n\
         waits_for = \"message or time\"\n\
         until_unix_nanos = 1789128000000000000\n\
         correlations = [[\"Order\", \"A-1001\"]]\n\
         values = [[\"Ordered\", \"3\"], [\"Delivered\", \"1\"]]\n\
         turns = 2\n\
         updated_unix_nanos = 5\n\
         started_unix_nanos = 1789127000000000000\n\
         [[work_process_instances.instances.history]]\n\
         at_unix_nanos = 1789127000000000000\n\
         what = \"started\"\n\
         message = \"m-1\"\n\
         journey = \"j-0\"\n\
         [[work_process_instances.instances]]\n\
         instance = \"i-2\"\n\
         state = \"failed\"\n\
         code = \"offline\"\n\
         reason = \"the unit cannot reach its stock\"\n\
         failed_by = \"j-1\"\n\
         turns = 4\n\
         updated_unix_nanos = 4\n\
         started_unix_nanos = 1789127500000000000\n\
         stopped_unix_nanos = 1789127600000000000\n\
         [[work_process_instances.failed]]\n\
         journey = \"j-1\"\n\
         sequence = 7\n\
         reason = \"Order in parts threw offline: the unit cannot reach its stock\"\n",
        cluster.scope(),
        cluster.node_scope(0),
    );
    let published = Published::new("instances", &cluster.name, &text);
    (cluster, published)
}

/// The places of the rows the Instances `ids` head, in the list written.
#[expect(
    clippy::panic,
    reason = "a list without a row the test wrote fails the test, with the list"
)]
fn rows(text: &str, ids: &[&str]) -> Vec<usize> {
    ids.iter()
        .map(|id| {
            text.lines()
                .position(|row| row.contains(&format!("Work Process Order in parts · {id} ")))
                .unwrap_or_else(|| panic!("no row of {id}: {text}"))
        })
        .collect()
}

/// The row the Instance `id` heads.
fn row<'a>(text: &'a str, id: &str) -> &'a str {
    text.lines().nth(rows(text, &[id])[0]).unwrap_or_default()
}

#[test]
fn the_line_names_the_work_process_where_and_the_instance_and_a_journey_s_action() {
    let cluster = test_cluster();
    let location = cluster.node_scope(0);
    let parsed = line(&[
        "instances",
        "Order in parts",
        "--location",
        &location,
        "--instance",
        "i-1",
        "--json",
    ]);
    assert_eq!(parsed.command, Command::Instances);
    let asked = parsed.noun.expect("a query");
    assert_eq!(asked.pattern.as_deref(), Some("Order in parts"));
    assert_eq!(asked.location.as_deref(), Some(location.as_str()));
    assert_eq!(asked.selectors.instance.as_deref(), Some("i-1"));
    assert!(parsed.json);

    assert_eq!(
        refused(&["instances", "--retry"]),
        "'--retry' is not a xmip option. Try 'xmip help'."
    );
    assert!(
        refused(&["instances", "--act", "pause"])
            .contains("'pause' is no action of a Journey; its actions are Resume, Dismiss")
    );
    assert_eq!(
        refused(&["message", "--instance", "i-1"]),
        "--instance only applies to 'instances'."
    );
    let sorted = line(&["instances", "--sort", "state", "--order", "descending"]);
    let sorted = sorted.noun.expect("a query");
    assert_eq!(
        (sorted.sort.as_deref(), sorted.order.as_deref()),
        (Some("state"), Some("descending"))
    );
    assert!(refused(&["instances", "--offset", "2"]).contains("only applies to 'audit'"));
}

#[test]
fn the_list_is_newest_started_first_or_as_the_line_sorts_it() {
    let (_, published) = published();
    let surface = published.surface();
    let (exit, newest, error) = run(&surface, &line(&["instances"]), "");
    assert_eq!(exit, 0, "{error}");
    let ascending = |places: Vec<usize>| places.windows(2).all(|two| two[0] < two[1]);
    assert!(ascending(rows(&newest, &["i-2", "i-1"])), "{newest}");
    assert!(
        in_order(
            row(&newest, "i-2"),
            &["failed", "2026-09-11 11:51:40", "1m"]
        ),
        "when it started and how long it ran: {newest}"
    );
    let oldest_first = line(&["instances", "--sort", "started", "--order", "ascending"]);
    let (_, oldest, _) = run(&surface, &oldest_first, "");
    assert!(ascending(rows(&oldest, &["i-1", "i-2"])), "{oldest}");
    let (_, by_state, _) = run(&surface, &line(&["instances", "--sort", "state"]), "");
    assert!(
        ascending(rows(&by_state, &["i-2", "i-1"])),
        "failed before waiting: {by_state}"
    );
    let (exit, _, refusal) = run(&surface, &line(&["instances", "--sort", "turns"]), "");
    assert_eq!(exit, 2, "a query the list does not take");
    assert!(
        refusal.contains("'turns' is no column; the columns are started, name, state, duration"),
        "{refusal}"
    );
}

#[test]
fn the_list_says_each_instance_and_the_failed_messages_with_the_action_that_resumes_one() {
    let (cluster, published) = published();
    let surface = published.surface();
    let (exit, output, error) = run(&surface, &line(&["instances"]), "");
    assert_eq!(exit, 0, "{error}");
    let node = cluster.node_scope(0);
    assert!(
        output.contains(&format!(
            "{node} Work Process Order in parts: 2 Instance(s), 1 failed in its queue"
        )),
        "{output}"
    );
    // Headed by its kind, its Work Process and its identifier (ADR-0066,
    // amendment 2026-12-08).
    assert!(
        in_order(row(&output, "i-1"), &["waiting", "2026-09-11 11:43:20"]),
        "{output}"
    );
    assert!(row(&output, "i-1").contains("message or time"), "{output}");
    assert!(
        in_order(&output, &["Order A-1001", "Ordered 3, Delivered 1", "2"]),
        "{output}"
    );
    assert!(in_order(&output, &["FAILED", "j-1", "place 7"]), "{output}");
    assert!(
        output.contains(&format!(
            "xmip message j-1 --location {node} --act resume|dismiss"
        )),
        "{output}"
    );

    let other = cluster.node_scope(1);
    let (_, elsewhere, _) = run(&surface, &line(&["instances", "--location", &other]), "");
    assert!(elsewhere.starts_with("No Work Process runs"), "{elsewhere}");
}

#[test]
fn the_list_as_a_document_and_one_instance_opened_with_its_history() {
    let (_, published) = published();
    let surface = published.surface();
    let (exit, output, _) = run(
        &surface,
        &line(&["instances", "Order in parts", "--json"]),
        "",
    );
    assert_eq!(exit, 0);
    let read = document(&output);
    assert_eq!(read["matched"], 1);
    let list = &read["work_process_instances"][0];
    assert_eq!(list["failed_count"], 1);
    assert_eq!(list["failed"][0]["journey"], "j-1");
    assert_eq!(
        list["instances"][0]["state"], "failed",
        "newest started first"
    );
    assert_eq!(list["instances"][0]["duration_nanos"], 100_000_000_000_u64);
    assert_eq!(list["instances"][0]["duration"], "1m");
    assert_eq!(list["instances"][1]["values"][1]["value"], "1");
    assert_eq!(
        list["instances"][1]["heading"],
        "Work Process Order in parts · i-1"
    );
    assert!(
        list["instances"][1]["heading_title"]
            .as_str()
            .is_some_and(|title| title.starts_with("Work Process: ")),
        "{list}"
    );

    let (exit, opened, _) = run(&surface, &line(&["instances", "--instance", "i-1"]), "");
    assert_eq!(exit, 0);
    assert!(
        opened.contains("Work Process Order in parts · i-1 on "),
        "{opened}"
    );
    // A text surface says beside the heading what its tooltip would.
    assert!(
        opened.contains("(Work Process: what it is, a run of a Work Process"),
        "{opened}"
    );
    assert!(
        opened.contains("waits for a message or time until"),
        "{opened}"
    );
    assert!(opened.contains("history:"), "{opened}");
    assert!(in_order(&opened, &["started", "m-1", "j-0"]), "{opened}");

    let (exit, failed, _) = run(&surface, &line(&["instances", "--instance", "i-2"]), "");
    assert_eq!(exit, 0);
    assert!(
        failed.contains("threw offline: the unit cannot reach its stock"),
        "{failed}"
    );
    assert!(failed.contains("xmip message j-1 --location"), "{failed}");

    let (exit, _, error) = run(&surface, &line(&["instances", "--instance", "none"]), "");
    assert_eq!(exit, 1);
    assert!(error.starts_with("REFUSED: no Instance none"), "{error}");
}

#[test]
fn an_action_on_instances_takes_the_journeys_that_failed_there_or_the_one_that_failed_one() {
    let (cluster, published) = published();
    let surface = published.surface();
    let node = cluster.node_scope(0);

    let (exit, said, error) = run(&surface, &line(&["instances", "--act", "resume"]), "");
    assert_eq!((exit, error.as_str()), (0, ""));
    assert!(said.starts_with("Resume the Journey 'j-1'?"), "{said}");
    assert!(in_order(&said, &["j-1", &node, "Failed", "yes"]), "{said}");

    let (exit, said, _) = run(
        &surface,
        &line(&["instances", "--instance", "i-1", "--act", "dismiss"]),
        "",
    );
    assert_eq!(exit, 0);
    assert!(said.starts_with("Dismiss: no "), "{said}");

    let (exit, _, error) = run(
        &surface,
        &line(&[
            "instances",
            "--instance",
            "i-2",
            "--act",
            "dismiss",
            "--yes",
        ]),
        "",
    );
    // A snapshot refuses it once, up front, in its words: nothing is sent.
    assert_eq!(exit, 1);
    assert_eq!(error.trim_end(), format!("REFUSED: {NOT_ACTED}"));

    let (exit, _, error) = run(
        &surface,
        &line(&["instances", "--instance", "none", "--act", "resume"]),
        "",
    );
    assert_eq!(exit, 1);
    assert!(error.starts_with("REFUSED: no Instance none"), "{error}");
}
