//! `xmip subscriptions`: the line is the query and the action an option;
//! the list says each Subscription as text and as a document; an action is
//! previewed on what the query selects and taken with --yes; an act its
//! node has not taken yet is said ASKED and is no failure.

#[path = "support/fake.rs"]
mod fake;
#[path = "support/noun.rs"]
mod noun_support;

use configure::fixture::{TestCluster, test_cluster};
use observe::{PauseState, Subscription};
use operate::surface::acted::ActOutcome;
use operate::surface::snapshot::NOT_ACTED;
use xmip_core_cli::command::Command;

use fake::FakeSurface;
use noun_support::{Published, document, in_order, line, refused, run};

fn entry(
    cluster: &TestCluster,
    node: &str,
    (name, state): (&str, &str),
    counted: (u32, u32),
) -> String {
    format!(
        "[[subscriptions]]\nnode = \"{}/node/{node}\"\nname = \"{name}\"\n\
         application = \"RoundTrip\"\nfilter = 'message.MessageType == \"{name}\"'\n\
         destination = \"the Send Port 'RoundTripOut'\"\nstate = \"{state}\"\n\
         picked_up = {}\nheld = {}\n",
        cluster.scope(),
        counted.0,
        counted.1
    )
}

// The test cluster's first two nodes, by place: the first routes by two
// Subscriptions, the second by one.
fn published() -> (TestCluster, Published) {
    let cluster = test_cluster();
    let (first, second) = (cluster.node(0).name.clone(), cluster.node(1).name.clone());
    let text = format!(
        "node = \"{}\"\n{}{}{}",
        cluster.scope(),
        entry(&cluster, &first, ("structured", "active"), (12, 0)),
        entry(&cluster, &first, ("edi", "paused"), (3, 9)),
        entry(&cluster, &second, ("flat", "active"), (40, 0)),
    );
    let published = Published::new("subscriptions", &cluster.name, &text);
    (cluster, published)
}

#[test]
fn the_line_is_the_query_and_the_act_an_option() {
    let cluster = test_cluster();
    let first = &cluster.node(0).name;
    let pattern = format!("*/{first}");
    let location = cluster.node_scope(0);
    let parsed = line(&[
        "subscriptions",
        &pattern,
        "--location",
        &location,
        "--name",
        "edi",
        "--sort",
        "held",
        "--order",
        "descending",
        "--act",
        "Resume",
        "--who",
        "alice",
    ]);

    assert_eq!(parsed.command, Command::Subscriptions);
    let asked =
        xmip_core_cli::command::noun::subscription::query(&parsed.noun.clone().expect("a query"));
    assert_eq!(asked.pattern.as_deref(), Some(pattern.as_str()));
    assert_eq!(asked.location.as_deref(), Some(location.as_str()));
    assert_eq!(asked.name.as_deref(), Some("edi"));
    assert_eq!(asked.sort.as_deref(), Some("held"));
    assert_eq!(asked.order.as_deref(), Some("descending"));
    let named = parsed.act.and_then(action::ActionId::declared);
    assert_eq!(
        named.map(|(of, action)| (of.word, action.name)),
        Some(("subscription", "Resume"))
    );
    assert_eq!(parsed.who.as_deref(), Some("alice"));
}

#[test]
fn a_line_that_cannot_be_obeyed_is_said_so() {
    for (said, expected) in [
        (
            "subscriptions --act pause --act resume",
            "--act names one action",
        ),
        ("subscriptions --yes", "--yes takes the action --act names"),
        ("subscriptions --pause", "'--pause' is not a xmip option"),
        ("subscriptions --name", "--name needs"),
        (
            "subscriptions --id 3",
            "--id only applies to 'event-subscriptions'",
        ),
        (
            "event-subscriptions --name edi",
            "--name only applies to 'subscriptions'",
        ),
        (
            "list --act pause",
            "--act only applies to 'event-subscriptions',",
        ),
        (
            "subscriptions --program xmip",
            "--program only applies to 'audit'",
        ),
        ("subscriptions --who alice", "--who only applies"),
    ] {
        let words: Vec<&str> = said.split(' ').collect();
        let problem = refused(&words);
        assert!(problem.contains(expected), "{said}: {problem}");
    }
}

#[test]
fn remove_is_refused_naming_the_actions_a_subscription_declares() {
    let cluster = test_cluster();
    let location = cluster.node_scope(0);
    let problem = refused(&[
        "subscriptions",
        "--location",
        &location,
        "--name",
        "edi",
        "--act",
        "remove",
    ]);

    assert_eq!(
        problem,
        "REFUSED: 'remove' is no action of a Subscription; its actions are Pause, Resume, Debug"
    );
}

#[test]
fn the_list_says_name_cluster_node_filter_and_what_is_held_as_text_and_as_a_document() {
    let (cluster, published) = published();
    let surface = published.surface();
    let first = &cluster.node(0).name;

    let (exit, text, _) = run(&surface, &line(&["subscriptions"]), "");
    assert_eq!(exit, 0);
    assert!(
        text.contains("3 Subscription(s), 1 paused, 9 held"),
        "{text}"
    );
    assert!(
        in_order(
            &text,
            &[
                "edi",
                &cluster.name,
                first,
                "message.MessageType == \"edi\"",
                "the Send Port"
            ]
        ),
        "{text}"
    );

    let location = cluster.node_scope(0);
    let (_, json, _) = run(
        &surface,
        &line(&["subscriptions", "--location", &location, "--toml"]),
        "",
    );
    let read = document(&json);
    let listed = read["subscriptions"].as_array().expect("a list");
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0]["name"], "edi");
    assert_eq!(listed[0]["paused"], true);
    assert_eq!(listed[0]["held"], 9);
    assert_eq!(listed[0]["application"], "RoundTrip");
}

#[test]
fn the_pattern_drills_and_the_sort_orders() {
    let (_, published) = published();
    let surface = published.surface();

    let (_, drilled, _) = run(
        &surface,
        &line(&["subscriptions", "*/subscription/fl*", "--toml"]),
        "",
    );
    let one = document(&drilled);
    let listed = one["subscriptions"].as_array().expect("a list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["name"], "flat");

    let (_, sorted, _) = run(
        &surface,
        &line(&[
            "subscriptions",
            "--sort",
            "picked-up",
            "--order",
            "descending",
            "--toml",
        ]),
        "",
    );
    let all = document(&sorted);
    let names: Vec<&str> = all["subscriptions"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|entry| entry["name"].as_str().expect("a name"))
        .collect();
    assert_eq!(names, ["flat", "structured", "edi"]);

    let (exit, _, error) = run(&surface, &line(&["subscriptions", "--sort", "queued"]), "");
    assert_eq!(exit, 2);
    assert!(error.starts_with("REFUSED"), "{error}");
}

#[test]
fn an_action_is_previewed_on_what_the_query_selects_and_taken_only_with_yes() {
    let (cluster, published) = published();
    let surface = published.surface();
    let node = format!("{}/node/{}", cluster.scope(), cluster.node(0).name);

    let (exit, said, error) = run(&surface, &line(&["subscriptions", "--act", "pause"]), "");
    assert_eq!((exit, error.as_str()), (0, ""));
    assert!(
        said.starts_with("Pause 2 of the 3 Subscriptions selected? 1 does not apply."),
        "{said}"
    );
    assert!(
        in_order(&said, &["edi", &node, "paused", "no: already paused"]),
        "{said}"
    );
    // A snapshot takes no act, so its preview says why in place of --yes.
    assert!(
        said.contains(&format!("Nothing is taken here: {NOT_ACTED}")),
        "{said}"
    );
    assert!(!said.contains("add --yes"), "{said}");

    let second = cluster.node_scope(1);
    let (exit, _, error) = run(
        &surface,
        &line(&[
            "subscriptions",
            "--location",
            &second,
            "--name",
            "edi",
            "--act",
            "pause",
            "--yes",
        ]),
        "",
    );
    assert_eq!(exit, 1);
    assert!(
        error.starts_with("REFUSED: Pause: no Subscriptions selected."),
        "{error}"
    );

    let first = cluster.node_scope(0);
    let (exit, _, error) = run(
        &surface,
        &line(&[
            "subscriptions",
            "--location",
            &first,
            "--name",
            "edi",
            "--act",
            "resume",
            "--yes",
            "--who",
            "alice",
        ]),
        "",
    );
    // Refused once, up front, in the snapshot's words: nothing is sent.
    assert_eq!(exit, 1);
    assert_eq!(error.trim_end(), format!("REFUSED: {NOT_ACTED}"));
}

#[test]
fn an_act_its_node_did_not_take_yet_is_said_asked_and_is_no_failure() {
    // ADR-0014, amendment 2026-11-13: the door wrote it to Xmip Storage and
    // its node takes it as soon as it runs.
    let cluster = test_cluster();
    let node = cluster.node_scope(0);
    let first = &cluster.node(0).name;
    let sentence = format!("asked of {first}; not taken yet; {first} takes it as soon as it runs");
    let orders = Subscription {
        node: node.clone(),
        name: "edi".into(),
        application: "RoundTrip".into(),
        filter: "true".into(),
        destination: "the Send Port 'Out'".into(),
        state: PauseState::Active,
        ..Subscription::default()
    };
    let mut surface = FakeSurface::new(Vec::new());
    surface.listed = vec![orders];
    surface.acted = (ActOutcome::Asked, sentence.clone());
    let pause: [&str; 8] = [
        "subscriptions",
        "--location",
        &node,
        "--name",
        "edi",
        "--act",
        "pause",
        "--yes",
    ];

    let (exit, said, error) = run(&surface, &line(&pause), "");
    assert_eq!(exit, 0);
    assert_eq!(error, "");
    assert!(
        said.starts_with(&format!("ASKED. Subscription 'edi' on {node}: {sentence}")),
        "{said}"
    );

    let mut json = pause.to_vec();
    json.push("--toml");
    let (exit, said, _) = run(&surface, &line(&json), "");
    assert_eq!(exit, 0);
    let read = document(&said);
    assert_eq!(read["acted"], true);
    assert_eq!(read["results"][0]["outcome"], "asked");
    assert_eq!(read["results"][0]["applied"], false);
    assert_eq!(read["results"][0]["type"], "subscription");
    assert_eq!(read["results"][0]["action"], "Pause");
}
