//! `--act <action>` on every list of objects (ADR-0052, amendment
//! 2026-12-09), over a surface a test writes: the action is looked up on
//! the type of what the list holds and refused naming its actions where
//! the type does not declare it; without `--yes` it is previewed and
//! nothing is asked; with `--yes` the surface is asked once, carrying
//! every object it applies to with the state it was listed in; what no
//! node takes is grayed and never asked; the old per-act options are
//! unknown options.

#[path = "support/fake.rs"]
mod fake;
#[path = "support/noun.rs"]
mod noun_support;

use std::sync::Arc;

use action::{IDENTITY, IdentityObject, SETTING, SettingObject};
use configure::fixture::test_cluster;
use observe::{
    EventSubscription, PauseState, Subscription, WorkProcessInstances, XmipDeadMessage,
    XmipFailedMessage,
};
use operate::surface::Asked;
use operate::surface::acted::ActOutcome;
use operate::surface::failed_message_list::{FailedPort, XmipFailedMessageList};
use xcore::wake::Revision;
use xmip_core_cli::command::noun::acting::{self, Selected};
use xmip_core_cli::run::Writers;

use fake::FakeSurface;
use noun_support::{document, line, refused, run};

/// The scope of the test cluster's node at `at`, by place.
fn node_scope(at: usize) -> String {
    let cluster = test_cluster();
    format!("{}/node/{}", cluster.scope(), cluster.node(at).name)
}

/// A fake listing two objects of every type, on the test cluster's first
/// two nodes: one an action applies to and, for the paused, one it does not.
fn surface() -> FakeSurface {
    let (first, second) = (node_scope(0), node_scope(1));
    let mut surface = FakeSurface::new(Vec::new());
    let subscription = |node: &str, name: &str, state| Subscription {
        node: node.into(),
        name: name.into(),
        state,
        ..Subscription::default()
    };
    surface.listed = vec![
        subscription(&first, "orders", PauseState::Active),
        subscription(&second, "edi", PauseState::Paused),
    ];
    let event = |node: &str, id, state| EventSubscription {
        node: node.into(),
        id,
        state,
        ..EventSubscription::default()
    };
    surface.events = vec![
        event(&first, 1, PauseState::Active),
        event(&second, 2, PauseState::Paused),
    ];
    let dead = |node: &str, message: &str| XmipDeadMessage {
        node: node.into(),
        message: message.into(),
        ..XmipDeadMessage::default()
    };
    surface.dead = vec![dead(&first, "m-1"), dead(&second, "m-2")];
    let failed = |journey: &str| XmipFailedMessage {
        journey: journey.into(),
        ..XmipFailedMessage::default()
    };
    surface.failed = XmipFailedMessageList::listed(vec![FailedPort {
        node: first,
        send_port: "invoices".into(),
        count: 2,
        next: None,
        messages: vec![failed("j-1"), failed("j-2")],
        blocked: false,
    }]);
    surface.instances = vec![WorkProcessInstances {
        node: second,
        work_process: "orders".into(),
        failed_count: 1,
        failed: vec![failed("j-3")],
        ..WorkProcessInstances::default()
    }];
    surface.acted = (ActOutcome::Taken, "done".into());
    surface
}

/// Each list, an action of its type, and the objects with the state each
/// is asked with where the action applies to it.
fn lists() -> [(&'static str, &'static str, Vec<Asked>); 5] {
    let (first, second) = (node_scope(0), node_scope(1));
    let asked = |node: &str, target: &str, expected: &str| Asked {
        node: node.into(),
        target: target.into(),
        expected: expected.into(),
    };
    [
        (
            "subscriptions",
            "pause",
            vec![asked(&first, "orders", "active")],
        ),
        (
            "event-subscriptions",
            "resume",
            vec![asked(&second, "2", "paused")],
        ),
        (
            "dead-messages",
            "replay",
            vec![
                asked(&first, "m-1", "no Journey"),
                asked(&second, "m-2", "no Journey"),
            ],
        ),
        (
            "message",
            "dismiss",
            vec![
                asked(&first, "j-1", "Failed"),
                asked(&first, "j-2", "Failed"),
            ],
        ),
        ("instances", "resume", vec![asked(&second, "j-3", "Failed")]),
    ]
}

#[test]
fn a_preview_without_yes_asks_no_node() {
    let surface = surface();
    for (list, action, applies) in lists() {
        let (exit, said, error) = run(&surface, &line(&[list, "--act", action]), "");
        assert_eq!((exit, error.as_str()), (0, ""), "{list}");
        assert!(said.contains("add --yes"), "{list}: {said}");
        for one in &applies {
            assert!(said.contains(&one.target), "{list}: {said}");
        }

        let (exit, said, _) = run(&surface, &line(&[list, "--act", action, "--toml"]), "");
        assert_eq!(exit, 0, "{list}");
        let read = document(&said);
        assert_eq!(read["acted"], false, "{list}");
        assert_eq!(read["applies"], applies.len(), "{list}");
        assert_eq!(read["declines"], "", "{list}: a surface that asks nodes");
    }
    assert!(surface.asked.lock().expect("asked").is_empty());
}

#[test]
fn yes_asks_the_surface_once_with_every_object_the_action_applies_to() {
    for (list, action, applies) in lists() {
        let surface = surface();
        let (exit, said, error) = run(
            &surface,
            &line(&[list, "--act", action, "--yes", "--who", "alice"]),
            "",
        );

        let asked = std::mem::take(&mut *surface.asked.lock().expect("asked"));
        assert_eq!(asked.len(), 1, "{list}: one call");
        let (id, objects, who) = &asked[0];
        let declared = id.declared().map(|(_, declared)| declared.word());
        assert_eq!(declared.as_deref(), Some(action), "{list}");
        assert_eq!(objects, &applies, "{list}");
        assert_eq!(who, "alice", "{list}");

        let taken = said.lines().filter(|one| one.starts_with("OK. ")).count();
        assert_eq!(taken, applies.len(), "{list}: {said}");
        // Where one listed does not apply, it is said not asked: exit 1.
        let skipped = error
            .lines()
            .filter(|one| one.contains("not asked: "))
            .count();
        assert_eq!(exit, i32::from(skipped > 0), "{list}: {error}");
    }
}

#[test]
fn an_act_that_may_have_been_done_is_uncertain_and_exits_three() {
    let mut surface = surface();
    surface.acted = (ActOutcome::Uncertain, "the line dropped".into());

    // edi is paused already and refused: uncertain wins over it.
    let act = ["subscriptions", "--act", "pause", "--yes"];
    let (exit, said, error) = run(&surface, &line(&act), "");
    assert_eq!((exit, said.as_str()), (3, ""));
    assert!(
        error.contains("UNCERTAIN: Subscription 'orders'"),
        "{error}"
    );

    let mut documented = act.to_vec();
    documented.push("--toml");
    let (exit, said, _) = run(&surface, &line(&documented), "");
    assert_eq!(exit, 3);
    let read = document(&said);
    let results = read["results"].as_array().expect("results");
    let orders = results.iter().find(|one| one["target"] == "orders");
    let outcome = orders.map(|one| one["outcome"].clone());
    assert_eq!(outcome, Some("uncertain".into()));
}

#[test]
fn yes_as_a_document_says_a_result_for_every_object() {
    let surface = surface();
    let (exit, said, _) = run(
        &surface,
        &line(&["subscriptions", "--act", "pause", "--yes", "--toml"]),
        "",
    );
    assert_eq!(exit, 1, "edi is paused already");
    let read = document(&said);
    let results = read["results"].as_array().expect("results");
    assert_eq!(results.len(), 2);
    for one in results {
        assert_eq!(one["type"], "subscription");
        assert_eq!(one["action"], "Pause");
    }
    let outcome = |target: &str| {
        results
            .iter()
            .find(|one| one["target"] == target)
            .map(|one| one["outcome"].clone())
    };
    assert_eq!(outcome("orders"), Some("taken".into()));
    assert_eq!(outcome("edi"), Some("refused".into()));
}

#[test]
fn yes_over_a_surface_that_declines_every_act_is_refused_once_and_sends_nothing() {
    // A snapshot says so before anything is asked (ADR-0052, amendment
    // 2026-12-09): one refusal in its words, not one per object.
    const WHY: &str = "a test's surface is never acted on";
    for (list, action, _) in lists() {
        let mut surface = surface();
        surface.declines = Some(WHY.into());

        let (exit, said, error) = run(
            &surface,
            &line(&[list, "--act", action, "--yes", "--who", "alice"]),
            "",
        );
        assert_eq!(exit, 1, "{list}");
        assert_eq!(said, "", "{list}");
        assert_eq!(error.trim_end(), format!("REFUSED: {WHY}"), "{list}");

        let (exit, said, error) = run(
            &surface,
            &line(&[list, "--act", action, "--yes", "--toml"]),
            "",
        );
        assert_eq!((exit, said.as_str()), (1, ""), "{list}");
        assert_eq!(document(&error)["refused"], WHY, "{list}");

        assert!(surface.asked.lock().expect("asked").is_empty(), "{list}");
    }
}

#[test]
fn an_action_the_type_does_not_declare_is_refused_naming_its_actions() {
    for (said, expected) in [
        (
            "subscriptions --act remove",
            "REFUSED: 'remove' is no action of a Subscription; its actions are Pause, \
             Resume, Debug",
        ),
        (
            "event-subscriptions --act replay",
            "REFUSED: 'replay' is no action of an Event subscription; its actions are Pause, \
             Resume, Remove",
        ),
        (
            "dead-messages --act resume",
            "REFUSED: 'resume' is no action of a Message; its actions are Replay",
        ),
        (
            "message --act retry",
            "REFUSED: 'retry' is no action of a Journey; its actions are Resume, Dismiss",
        ),
        (
            "instances --act pause",
            "REFUSED: 'pause' is no action of a Journey; its actions are Resume, Dismiss",
        ),
    ] {
        let words: Vec<&str> = said.split(' ').collect();
        assert_eq!(refused(&words), expected, "{said}");
    }
}

#[test]
fn the_old_options_of_each_act_are_unknown_options() {
    for (list, old) in [
        ("subscriptions", "--pause"),
        ("subscriptions", "--resume"),
        ("event-subscriptions", "--remove"),
        ("dead-messages", "--replay"),
        ("message", "--retry"),
        ("message", "--dismiss"),
        ("instances", "--retry"),
    ] {
        assert_eq!(
            refused(&[list, old]),
            format!("'{old}' is not a xmip option. Try 'xmip help'."),
            "{list}"
        );
    }
}

/// `action` on `selected` over `surface` with `yes`: exit and output.
fn acted(
    surface: &FakeSurface,
    action: action::ActionId,
    selected: &[Selected],
    yes: bool,
) -> (i32, String) {
    let (mut output, mut error) = (Vec::new(), Vec::new());
    let stop = Arc::new(Revision::new());
    let exit = acting::over(
        surface,
        action,
        selected,
        ("alice", yes, false),
        &mut Writers {
            output: &mut output,
            error: &mut error,
            input: &mut std::io::empty(),
            stop: &stop,
        },
    );
    let said = String::from_utf8_lossy_owned([output, error].concat());
    (exit, said)
}

#[test]
fn what_no_node_takes_is_previewed_grayed_and_never_asked() {
    let surface = surface();
    let node = node_scope(0);
    let subject = IdentityObject {
        subject: "a data subject".into(),
    };
    let export = IDENTITY.action("export").expect("declared");
    let selected = [Selected::of(&node, &subject)];

    let (exit, said) = acted(&surface, export.id, &selected, false);
    assert_eq!(exit, 0);
    assert!(
        said.starts_with("Export is not taken at a node: "),
        "{said}"
    );
    assert!(said.contains(&format!("no: {}", export.says)), "{said}");
    assert!(!said.contains("add --yes"), "{said}");

    let (exit, said) = acted(&surface, export.id, &selected, true);
    assert_eq!(exit, 1);
    assert!(
        said.starts_with("REFUSED: Export is not taken at a node"),
        "{said}"
    );

    let setting = SettingObject {
        key: "tuning.failed_window".into(),
        value: "100".into(),
    };
    let configure = SETTING.action("configure").expect("declared");
    let (exit, said) = acted(
        &surface,
        configure.id,
        &[Selected::of(&node, &setting)],
        false,
    );
    assert_eq!(exit, 0);
    assert!(said.contains(&format!("no: {}", configure.says)), "{said}");

    assert!(surface.asked.lock().expect("asked").is_empty());
}
