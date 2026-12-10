//! An action on the objects a noun's query selects (ADR-0052, amendment
//! 2026-12-09): looked up on their type, never in a table of the command
//! line's own; previewed — the one sentence a confirmation asks, then each
//! object, whether it applies and why not — and only with `--yes` taken,
//! on those it applies to, in one ask of the surface, which asks each node
//! once; then what came of each object. Every object carries the state it
//! was listed in, so the node that owns it refuses where it moved since.
//! Over a surface that declines every act — a snapshot — `--yes` is refused
//! once, in its words, and nothing is sent.

use std::borrow::Cow;

use action::preview::{self, Found, Preview};
use action::{ActionId, Actionable};
use operate::surface::acted::{ActOutcome, Acted};
use operate::surface::{Asked, OperatorSurface};

use crate::command::noun::count;
use crate::json::Json;
use crate::run::Writers;
use crate::text_table;

/// One object a query selected: the node that owns it, what an act names
/// it by there, and the state it was listed in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selected {
    pub node: String,
    pub target: String,
    pub state: String,
}

impl Selected {
    /// `object`, owned by the node at `node`, as its type names it.
    #[must_use]
    pub fn of<T: Actionable>(node: &str, object: &T) -> Self {
        Self {
            node: node.to_string(),
            target: object.key(),
            state: object.state(),
        }
    }
}

/// The action `action` on each of `chosen`, owned by the node `node` names
/// for it: [`over`].
pub fn on<T: Actionable>(
    surface: &dyn OperatorSurface,
    action: ActionId,
    chosen: &[T],
    node: fn(&T) -> &str,
    how: (&str, bool, bool),
    to: &mut Writers<'_>,
) -> i32 {
    let selected: Vec<Selected> = chosen
        .iter()
        .map(|one| Selected::of(node(one), one))
        .collect();
    over(surface, action, &selected, how, to)
}

/// The action `action` on `selected` over `surface`: previewed, and taken
/// as `who` only where `yes`; as a document where `json`. Exit 0 for a
/// preview; else 1 where any object was not taken or asked.
pub fn over(
    surface: &dyn OperatorSurface,
    action: ActionId,
    selected: &[Selected],
    (who, yes, json): (&str, bool, bool),
    to: &mut Writers<'_>,
) -> i32 {
    let found: Vec<Found<'_>> = selected
        .iter()
        .map(|one| Found {
            target: &one.target,
            state: &one.state,
        })
        .collect();
    let Some(seen) = preview::preview(action, &found) else {
        crate::say(to.error, "REFUSED: no action Xmip declares.");
        return 2;
    };

    if yes {
        taken(surface, &seen, selected, (who, json), to)
    } else {
        previewed(surface, &seen, selected, json, to)
    }
}

/// One refusal for the whole action, nothing asked: as a line on the error
/// stream, or as a document.
fn refused(why: &str, json: bool, to: &mut Writers<'_>) {
    if json {
        crate::say(
            to.error,
            &Json::document(|json| json.string("refused", why)),
        );
    } else {
        crate::say(to.error, &format_args!("REFUSED: {why}"));
    }
}

/// The preview, and nothing taken; over a surface that declines every act
/// — a snapshot — why, in place of how to take it.
fn previewed(
    surface: &dyn OperatorSurface,
    seen: &Preview,
    selected: &[Selected],
    json: bool,
    to: &mut Writers<'_>,
) -> i32 {
    let declines = surface.declines();
    if json {
        let text = Json::document(|json| {
            opening(json, &surface.source(), seen);
            json.string("asks", &seen.asks);
            json.boolean("acted", false);
            json.string("declines", declines.as_deref().unwrap_or_default());
            json.number("selected", count(selected.len()));
            json.number("applies", count(seen.acts()));
            json.array("objects", |json| {
                for (one, applies) in selected.iter().zip(&seen.objects) {
                    json.object_value(|json| {
                        json.string("node", &one.node);
                        json.string("target", &one.target);
                        json.string("state", &one.state);
                        json.boolean("applies", applies.is_ok());
                        json.string("said", applies.as_ref().err().map_or("", String::as_str));
                    });
                }
            });
        });
        crate::say(to.output, &text);
        return 0;
    }

    crate::say(to.output, &seen.asks);
    if !selected.is_empty() {
        let mut rows = Vec::with_capacity(selected.len() + 1);
        rows.push([seen.of.word, "node", "state", "applies"].map(Cow::Borrowed));
        rows.extend(selected.iter().zip(&seen.objects).map(|(one, applies)| {
            [
                Cow::Borrowed(one.target.as_str()),
                Cow::Borrowed(one.node.as_str()),
                Cow::Borrowed(one.state.as_str()),
                applies.as_ref().map_or_else(
                    |why| Cow::Owned(format!("no: {why}")),
                    |&()| Cow::Borrowed("yes"),
                ),
            ]
        }));
        text_table::write(to.output, "  ", &rows);
    }
    if let Some(why) = declines {
        crate::say(to.output, &format_args!("Nothing is taken here: {why}"));
    } else if seen.acts() > 0 {
        crate::say(
            to.output,
            &format_args!(
                "Previewed, nothing taken: add --yes to {} the {} it applies to.",
                seen.action.word(),
                seen.acts()
            ),
        );
    }
    0
}

/// The action taken on the objects it applies to, in one ask of the
/// surface; each other object said not asked, and why. Refused once, with
/// nothing asked, where it applies to none or the surface declines every
/// act.
fn taken(
    surface: &dyn OperatorSurface,
    seen: &Preview,
    selected: &[Selected],
    (who, json): (&str, bool),
    to: &mut Writers<'_>,
) -> i32 {
    let asked: Vec<Asked> = selected
        .iter()
        .zip(&seen.objects)
        .filter(|(_, applies)| applies.is_ok())
        .map(|(one, _)| Asked {
            node: one.node.clone(),
            target: one.target.clone(),
            expected: one.state.clone(),
        })
        .collect();

    if asked.is_empty() {
        refused(&seen.asks, json, to);
        return 1;
    }
    // A surface that declines every act — a snapshot — is refused once, up
    // front, in its words, and nothing is sent (ADR-0052, amendment
    // 2026-12-09).
    if let Some(why) = surface.declines() {
        refused(&why, json, to);
        return 1;
    }

    let mut answered = surface.act(seen.action.id, &asked, who).into_iter();
    let results: Vec<Acted> = seen
        .objects
        .iter()
        .map(|applies| match applies {
            Ok(()) => answered
                .next()
                .unwrap_or_else(|| Acted::declined("the surface did not answer for it")),
            Err(why) => Acted::declined(format!("not asked: {why}")),
        })
        .collect();
    let refused = results
        .iter()
        .any(|acted| acted.outcome == ActOutcome::Refused);

    if json {
        crate::say(
            to.output,
            &document(&surface.source(), seen, selected, &results),
        );
    } else {
        for (one, acted) in selected.iter().zip(&results) {
            let line = acted.outcome.said(&format!(
                "{} '{}' on {}: {}",
                seen.of.name, one.target, one.node, acted.said
            ));
            if acted.outcome == ActOutcome::Refused {
                crate::say(to.error, &line);
            } else {
                crate::say(to.output, &line);
            }
        }
    }
    i32::from(refused)
}

/// What came of the action, one result per object, as one document.
fn document(source: &str, seen: &Preview, selected: &[Selected], results: &[Acted]) -> String {
    Json::document(|json| {
        opening(json, source, seen);
        json.boolean("acted", true);
        json.array("results", |json| {
            for (one, acted) in selected.iter().zip(results) {
                json.object_value(|json| {
                    json.string("node", &one.node);
                    json.string("target", &one.target);
                    json.string("type", seen.of.word);
                    json.string("action", seen.action.name);
                    json.boolean("applied", acted.applied());
                    json.string("outcome", acted.outcome.word());
                    json.string("said", &acted.said);
                });
            }
        });
    })
}

/// What a preview's document and a result's open with: where, the type,
/// the action and its kind.
fn opening(json: &mut Json, source: &str, seen: &Preview) {
    json.string("source", source);
    json.string("type", seen.of.word);
    json.string("action", seen.action.name);
    json.string("kind", seen.action.kind.word());
}
