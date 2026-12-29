//! `xmip debug`: every paused Journey on a line of its own and as a
//! document, the next to pause waited for, one opened, a breakpoint set and
//! each action taken at the node that answered.

#[path = "support/fake.rs"]
mod fake;
#[path = "support/noun.rs"]
mod noun_support;

use action::{Act, BREAKPOINT, DEBUGGER, JOURNEY};
use operate::surface::acted::ActOutcome;
use runtime::plane::DebuggerAsk;
use serde_json::{Value, json};
use xcore::lock::Locked;

use fake::FakeSurface;
use noun_support::{document, line, refused, run};

const NODE: &str = "the node that answered";

fn state(revision: u64, paused: &[u64]) -> Value {
    let paused: Vec<Value> = paused
        .iter()
        .map(|place| {
            json!({
                "journey": format!("journey-{place}"),
                "state": "Paused",
                "breakpoint": "b1",
                "message": format!("message-{place}"),
                "node": "a node that is gone",
                "subscription": "direct",
                "place": place,
                "paused_unix_nanos": 0,
            })
        })
        .collect();
    json!({
        "cluster": "the cluster",
        "node": NODE,
        "revision": revision,
        "active": true,
        "by": "CN=alice",
        "since_unix_nanos": 0,
        "breakpoints": [{
            "id": "b1", "scope": "the scope", "expression": null, "from_hit": 1,
            "all": true, "journey": null, "by": "CN=alice", "set_unix_nanos": 0, "hits": 7,
        }],
        "paused": paused,
    })
}

fn over(answers: impl IntoIterator<Item = Value>) -> FakeSurface {
    let mut surface = FakeSurface::new(Vec::new());
    surface.acted = (ActOutcome::Taken, "done".to_string());
    *surface.debugger.locked() = answers.into_iter().collect();
    surface
}

#[test]
fn every_paused_journey_is_a_line_and_every_page_is_read() {
    let pages = || [state(3, &[1, 2]), state(3, &[5]), state(3, &[])];
    let surface = over(pages());
    let (exit, said, error) = run(&surface, &line(&["debug"]), "");
    assert_eq!((exit, error.as_str()), (0, ""));
    let rows = |start: &str| {
        let starts = |row: &&str| row.trim_start().starts_with(start);
        said.lines().filter(starts).count()
    };
    assert_eq!((rows("journey-"), rows("b1")), (3, 1), "{said}");
    assert!(
        said.starts_with("3 Journey(s) paused, 1 breakpoint(s)"),
        "{said}"
    );
    let asked = surface.debugged.locked().clone();
    let after: Vec<&Value> = asked
        .iter()
        .map(|(_, asked)| &asked["paused_after"])
        .collect();
    assert_eq!(after, [&json!(0), &json!(2), &json!(5)]);

    let (_, said, _) = run(&over(pages()), &line(&["debug", "--toml"]), "");
    let said = document(&said);
    assert_eq!(said["paused"][2]["journey"], "journey-5");
    assert_eq!(said["source"], fake::SOURCE);
}

#[test]
fn the_next_journey_to_pause_is_waited_for_past_what_was_seen() {
    // The third answer is a change that paused nothing: waited on again.
    let surface = over([state(3, &[4]), state(3, &[]), state(4, &[]), state(5, &[9])]);
    let (exit, said, _) = run(&surface, &line(&["debug", "--wait", "--toml"]), "");
    assert_eq!(exit, 0);
    let paused = document(&said)["paused"].clone();
    assert_eq!(paused.as_array().map(Vec::len), Some(1), "{paused}");
    assert_eq!(paused[0]["journey"], "journey-9");
    let asked = surface.debugged.locked().clone();
    assert_eq!(asked[2].1["after"], 3);
    assert_eq!(
        (&asked[3].1["after"], &asked[3].1["paused_after"]),
        (&json!(4), &json!(4))
    );
}

#[test]
fn an_action_is_taken_at_the_node_that_answered_on_what_its_type_is() {
    for (words, action, target, found) in [
        (
            vec!["debug", "--act", "deactivate"],
            DEBUGGER.actions[1].id,
            "the cluster",
            "active",
        ),
        (
            vec!["debug", "b1", "--act", "remove"],
            BREAKPOINT.actions[0].id,
            "b1",
            "",
        ),
        (
            vec!["debug", "journey-2", "--act", "resume"],
            JOURNEY.actions[0].id,
            "journey-2",
            "Paused",
        ),
    ] {
        let mut words = words;
        let previewed = over([state(3, &[1, 2]), state(3, &[])]);
        let (exit, _, error) = run(&previewed, &line(&words), "");
        assert_eq!((exit, error.as_str()), (0, ""), "{words:?}");
        assert_eq!(previewed.asked.locked().len(), 0, "previewed, not taken");

        words.extend(["--yes", "--who", "alice"]);
        let surface = over([state(3, &[1, 2]), state(3, &[])]);
        let (exit, said, error) = run(&surface, &line(&words), "");
        assert_eq!((exit, error.as_str()), (0, ""), "{words:?}: {said}");
        let asked = surface.asked.locked().clone();
        let (taken, objects, who) = &asked[0];
        assert_eq!((*taken, who.as_str(), objects.len()), (action, "alice", 1));
        let one = &objects[0];
        assert_eq!(
            (
                one.node.as_str(),
                one.target.as_str(),
                one.expected.as_str()
            ),
            (NODE, target, found)
        );
    }
    assert_eq!(DEBUGGER.actions[1].act, Some(Act::Deactivate));
}

#[test]
fn one_journey_is_opened_and_what_a_terminal_would_obey_is_never_written() {
    let opened = |content: &[u8]| {
        json!({
            "paused": state(1, &[1])["paused"][0],
            "context": [{ "name": "party", "value": "alice" }],
            "properties": [],
            "sections": [{ "name": "body", "media_type": codec::mime::PLAIN_TEXT, "length": 5 }],
            "content": {
                "section": 0, "page": 2, "pages": 3,
                "base64": codec::base64::encode(content),
            },
        })
    };
    let words = ["debug", "journey-1", "--page", "2"];
    let surface = over([opened(b"plain")]);
    let (exit, said, _) = run(&surface, &line(&words), "");
    assert_eq!(exit, 0);
    assert!(
        said.contains("party") && said.ends_with("page 2 of 3:\nplain\n"),
        "{said}"
    );
    let asked = surface.debugged.locked().clone();
    assert_eq!(asked[0].0, DebuggerAsk::PausedJourney);
    assert_eq!(
        (&asked[0].1["journey"], &asked[0].1["page"]),
        (&json!("journey-1"), &json!(2))
    );

    let (_, said, _) = run(&over([opened(b"\x1b]0;title\x07")]), &line(&words), "");
    assert!(!said.contains('\x1b'), "{said:?}");
}

#[test]
fn a_breakpoint_is_set_as_the_line_says_and_a_refusal_exits_one() {
    let surface = over([json!({ "id": "b2", "said": "set" })]);
    let words = [
        "debug",
        "the scope",
        "--set",
        "--expression",
        "a = 1",
        "--from-hit",
        "3",
        "--all",
    ];
    let (exit, said, _) = run(&surface, &line(&words), "");
    assert_eq!((exit, said.as_str()), (0, "OK. set\n"));
    let asked = surface.debugged.locked().clone();
    let expected = json!({
        "node": "", "scope": "the scope", "expression": "a = 1", "from_hit": 3, "all": true,
    });
    assert_eq!(asked[0], (DebuggerAsk::SetBreakpoint, expected));

    let (exit, _, error) = run(&over([]), &line(&words), "");
    assert_eq!(exit, 1);
    assert!(error.contains("has no debugger"), "{error}");
}

#[test]
fn a_line_that_mixes_what_debug_does_is_refused() {
    for (words, why) in [
        (vec!["debug", "--set"], "name a Subscription's scope"),
        (
            vec!["debug", "x", "--set", "--act", "remove"],
            "nothing else",
        ),
        (vec!["debug", "x", "--all"], "are a breakpoint's"),
        (vec!["debug", "--page", "1"], "'debug <journey>' opens"),
        (vec!["debug", "x", "--wait"], "--wait waits"),
        (vec!["debug", "x", "--from-hit", "-1"], "a whole number"),
        (vec!["debug", "x", "--expression"], "needs a value"),
        (vec!["debug", "--act", "pause"], "no action of"),
        (vec!["message", "--wait"], "only applies to 'debug'"),
    ] {
        let said = refused(&words);
        assert!(said.contains(why), "{words:?}: {said}");
    }
}
