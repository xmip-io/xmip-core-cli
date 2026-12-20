//! `xmip instances`: the line names a Work Process and where, and opens one
//! Instance with `--instance`; the list says each Instance's state, what it
//! waits for, its keys and values, and the Messages that failed in its
//! queue with the action that resumes one, as text and as a document; an
//! Instance declares no action, so --act takes a Journey's on the Journeys
//! that failed there (ADR-0066, amendment 2026-11-25; ADR-0052, amendment
//! 2026-12-09). The list is newest started first, or as `--sort` and
//! `--order` ask (ADR-0066, amendment 2026-12-08); it holds a Receive
//! Location's and a Send Location's Instances too, `--kind` choosing one
//! kind, and each says the path its Messages took; each is named by its
//! complete Xmip URI, every step of it a `--location` (ADR-0066, amendment
//! 2026-12-09).

#[path = "support/instances.rs"]
mod instances_support;
#[path = "support/noun.rs"]
mod noun_support;

use configure::fixture::test_cluster;
use operate::surface::snapshot::NOT_ACTED;
use xmip_core_cli::command::Command;

use instances_support::{first_node, order_in_parts, orders_in, published, row, rows};
use noun_support::{document, in_order, line, refused, run};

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
        "--toml",
    ]);
    assert_eq!(parsed.command, Command::Instances);
    let asked = parsed.noun.expect("a query");
    assert_eq!(asked.pattern.as_deref(), Some("Order in parts"));
    assert_eq!(asked.location.as_deref(), Some(location.as_str()));
    assert_eq!(asked.selectors.instance.as_deref(), Some("i-1"));
    assert!(parsed.format.structured());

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
    let kind = line(&["instances", "--kind", "receive-location"]);
    let kind = kind.noun.expect("a query");
    assert_eq!(kind.selectors.kind.as_deref(), Some("receive-location"));
    assert_eq!(
        refused(&["message", "--kind", "send-location"]),
        "--kind only applies to 'secret' and 'instances'."
    );
}

#[test]
fn the_list_holds_a_receive_locations_instances_and_kind_chooses_one_kind() {
    let (_, published) = published();
    let surface = published.surface();
    let location = orders_in();
    let (exit, every, error) = run(&surface, &line(&["instances"]), "");
    assert_eq!(exit, 0, "{error}");
    assert!(
        every.contains(&format!("{location}/Instance/m-1 ")),
        "named by its URI, beneath its Receive Port: {every}"
    );
    assert!(
        every.contains(&format!(
            "Receive Location {location}: 1 Instance(s), 0 failed in its queue"
        )),
        "{every}"
    );
    let received = line(&["instances", "--kind", "receive-location"]);
    let (exit, received, _) = run(&surface, &received, "");
    assert_eq!(exit, 0);
    assert!(
        received.contains(&format!("{location}/Instance/m-1 ")),
        "{received}"
    );
    assert!(!received.contains("/WorkProcess/"), "{received}");
    // Any step of its URI is a location: its Receive Port holds it alone.
    let port = location.replace("/ReceiveLocation/OrdersIn", "");
    let (exit, at_port, _) = run(&surface, &line(&["instances", "--location", &port]), "");
    assert_eq!(exit, 0);
    assert!(at_port.contains("/Instance/m-1 "), "{at_port}");
    assert!(!at_port.contains("/WorkProcess/"), "{at_port}");
    let (exit, _, refusal) = run(&surface, &line(&["instances", "--kind", "dead"]), "");
    assert_eq!(exit, 2, "a kind no Instance has");
    assert!(
        refusal.contains(
            "'dead' is no kind of Instance; the kinds are receive-location, \
                          work-process, send-location"
        ),
        "{refusal}"
    );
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
            "Work Process {}: 2 Instance(s), 1 failed in its queue",
            order_in_parts()
        )),
        "{output}"
    );
    assert!(
        output.contains("xmip instances --location <a step's URI> drills"),
        "how a step is drilled: {output}"
    );
    // Each named by its URI (ADR-0066, amendment 2026-12-09).
    assert!(
        in_order(row(&output, "i-1"), &["waiting", "2026-09-11 11:43:20"]),
        "{output}"
    );
    assert!(row(&output, "i-1").contains("message or time"), "{output}");
    let name = first_node(&cluster);
    assert!(
        in_order(
            &output,
            &[
                "Order A-1001",
                "Ordered 3, Delivered 1",
                &format!("{name} › {name}")
            ]
        ),
        "its path, node by node: {output}"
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
    assert!(
        elsewhere.starts_with("No Work Process, Receive Location or Send Location runs"),
        "{elsewhere}"
    );
}

#[test]
fn the_list_as_a_document_names_each_instance_by_its_uri() {
    let (cluster, published) = published();
    let name = first_node(&cluster);
    let surface = published.surface();
    let (exit, output, _) = run(
        &surface,
        &line(&["instances", "Order in parts", "--toml"]),
        "",
    );
    assert_eq!(exit, 0);
    let read = document(&output);
    assert_eq!(read["matched"], 1);
    let list = &read["work_process_instances"][0];
    assert_eq!(list["kind"], "work-process");
    assert_eq!(list["kind_name"], "Work Process");
    assert_eq!(list["failed_count"], 1);
    assert_eq!(list["failed"][0]["journey"], "j-1");
    assert_eq!(
        list["instances"][0]["state"], "failed",
        "newest started first"
    );
    assert_eq!(list["instances"][0]["duration_nanos"], 100_000_000_000_u64);
    assert_eq!(list["instances"][0]["duration"], "1m");
    assert_eq!(list["instances"][1]["values"][1]["value"], "1");
    assert_eq!(list["instances"][1]["path"][0]["step"], "received");
    assert_eq!(
        list["instances"][1]["path"][1]["said"],
        format!("work-processed by Order in parts on {name}")
    );
    assert_eq!(
        list["instances"][1]["path_shown"],
        format!("{name} › {name}")
    );
    assert_eq!(
        list["instances"][1]["path_title"],
        format!("received at OrdersIn on {name} › work-processed by Order in parts on {name}")
    );
    assert_eq!(
        list["instances"][1].get("turns"),
        None,
        "the path replaces the count"
    );
    let process = order_in_parts();
    assert_eq!(list["uri"], process.as_str());
    let one = &list["instances"][1];
    assert_eq!(one["uri"], format!("{process}/Instance/i-1"));
    assert_eq!(one.get("heading"), None, "the URI replaces the heading");
    let steps: Vec<&str> = one["uri_steps"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|step| step["kind"].as_str())
        .collect();
    assert_eq!(steps, ["cluster", "node", "WorkProcess", "Instance"]);
    assert_eq!(one["uri_steps"][2]["uri"], process.as_str());
    assert_eq!(one["uri_steps"][2]["shown"], "WorkProcess/Order in parts");
    assert_eq!(
        one["path"][0]["uri"],
        orders_in(),
        "a hop by its Definition's URI"
    );
}

#[test]
fn one_instance_opened_says_its_uri_its_path_and_its_history() {
    let (cluster, published) = published();
    let name = first_node(&cluster);
    let surface = published.surface();
    let process = order_in_parts();
    let (exit, opened, _) = run(&surface, &line(&["instances", "--instance", "i-1"]), "");
    assert_eq!(exit, 0);
    assert!(
        opened.starts_with(&format!("{process}/Instance/i-1: waiting")),
        "{opened}"
    );
    // A text surface lists beneath the URI each step and what it is, as a
    // GUI's tooltip says it.
    assert!(
        in_order(
            &opened,
            &[
                "WorkProcess/Order in parts",
                "The Work Process Order in parts, by its configured name: each Instance a run \
                 of it, which keeps its own values and waits for Messages of its key",
                &process,
                "Instance/i-1",
                "The Instance i-1: its identifier, the Journey of the Message that started it",
            ]
        ),
        "{opened}"
    );
    assert!(
        opened.contains("waits for a message or time until"),
        "{opened}"
    );
    assert!(opened.contains("history:"), "{opened}");
    assert!(in_order(&opened, &["started", "m-1", "j-0"]), "{opened}");
    // Beneath its path, each step in words, each on a line of its own with
    // when it was taken and its Message.
    let at = |part: &str| {
        opened
            .find(part)
            .unwrap_or_else(|| panic!("{part}: {opened}"))
    };
    let said = [
        at(&format!("path: {name} › {name}")),
        at(&format!("received at OrdersIn on {name}")),
        at(&format!("work-processed by Order in parts on {name}")),
        at("history:"),
    ];
    assert!(said.is_sorted(), "beneath its path, each step: {opened}");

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
