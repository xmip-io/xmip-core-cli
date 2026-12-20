//! `xmip measure [scope]`: the six figures at a scope, the cluster when
//! none is named — Streams, Messages, Journeys, bytes, Retrying, Failed, in
//! the order every surface says them (ADR-0027 clause 5). A figure the
//! runtime has not published is a dash, never a zero. Beneath them, the
//! pressure on what a node bounds (ADR-0076 clauses 1 and 5): each figure
//! published, a line each, its meaning beside it, as a text surface says
//! what a tooltip would carry. With `--follow`, one JSON Lines record each
//! time the figures change.
//!
//! Totals here, a rate in the prompt, and that is deliberate (ADR-0052,
//! amendment 2026-09-20): an invocation is one sample and has no interval
//! to divide by; with `--follow` there are samples, and each record carries
//! the figures and the scope, so a program computes the rate exactly from
//! two documents.

use std::fmt;
use std::io::Write;

use observe::Counted;
use operate::surface::OperatorSurface;
use operate::surface::english;
use operate::surface::figures::{Figures, KINDS};
use operate::surface::pressure_figures::PressureFigures;
use operate::surface::scope_selection::ScopeSelection;

use crate::command::{follow, json_selection};
use crate::invocation::Invocation;
use crate::json::Json;
use crate::run::Writers;
use crate::say;
use crate::time;

/// What the line asks: a follow, or one answer.
pub fn over(
    surface: &dyn OperatorSurface,
    chosen: &ScopeSelection,
    invocation: &Invocation,
    to: &mut Writers<'_>,
) -> i32 {
    if invocation.follow {
        follow::run(surface, chosen, &answer, to.output, to.stop)
    } else {
        selected(
            surface,
            chosen,
            invocation.format.structured(),
            to.output,
            to.error,
        )
    }
}

/// Read once and render what the argument selected. A wildcard says one
/// line per scope it named, each line naming its own scope; the figures are
/// not added together, because a sum over several scopes is a figure at a
/// scope that does not exist.
pub fn selected(
    surface: &dyn OperatorSurface,
    chosen: &ScopeSelection,
    json: bool,
    output: &mut dyn Write,
    error: &mut dyn Write,
) -> i32 {
    if !chosen.patterned {
        return run(surface, &chosen.scopes[0], json, output, error);
    }

    if json {
        say(output, &documents(surface, chosen));
        return 0;
    }

    let mut measured = false;
    for scope in &chosen.scopes {
        let (figures, pressure) = (surface.figures(scope), surface.pressure(scope));
        measured |= figures.has_values() || pressure.has_values();
        say(
            output,
            &format_args!("{scope}  {}", english::figures(&figures)),
        );
        if pressure.has_values() {
            say(output, &format_args!("  {}", english::pressure(&pressure)));
        }
    }

    if !measured {
        say(
            error,
            &english::nothing_measured(&chosen.argument, &surface.source()),
        );
    }

    i32::from(!measured)
}

/// Read once and render one scope.
pub fn run(
    surface: &dyn OperatorSurface,
    scope: &str,
    json: bool,
    output: &mut dyn Write,
    error: &mut dyn Write,
) -> i32 {
    let (figures, pressure) = (surface.figures(scope), surface.pressure(scope));

    if !figures.has_values() && !pressure.has_values() {
        say(error, &english::nothing_measured(scope, &surface.source()));
        return 1;
    }

    if json {
        say(output, &document(surface, &figures));
        return 0;
    }

    say(output, &english::figures(&figures));
    for line in explained(&pressure) {
        say(output, &format_args!("  {line}"));
    }
    0
}

/// Each pressure figure published, a line each: its word, its figure and
/// what it means (`observe::Figure`'s description), what a text surface
/// says where a screen gives a tooltip; each written as it is formatted.
pub fn explained(pressure: &PressureFigures) -> impl Iterator<Item = Explained> {
    pressure
        .published()
        .map(|(counted, value)| Explained { counted, value })
}

/// One pressure figure published, with what it means: [`explained`].
#[derive(Clone, Copy, Debug)]
pub struct Explained {
    counted: Counted,
    value: u64,
}

impl fmt::Display for Explained {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {}  {}",
            english::kind(self.counted),
            english::figure(Some(self.value)),
            english::meaning(self.counted)
        )
    }
}

/// What the argument selected, as one document.
pub fn answer(surface: &dyn OperatorSurface, chosen: &ScopeSelection) -> String {
    if chosen.patterned {
        documents(surface, chosen)
    } else {
        let scope = chosen.scopes.first().map_or("", String::as_str);
        document(surface, &surface.figures(scope))
    }
}

/// What a wildcard measured, as one document: the six figures and the
/// pressure at each scope it named.
pub fn documents(surface: &dyn OperatorSurface, chosen: &ScopeSelection) -> String {
    json_selection::of(
        surface,
        chosen,
        &chosen.scopes,
        |json, scope| {
            json.string("scope", scope);
            write(json, &surface.figures(scope));
            write_pressure(json, &surface.pressure(scope));
        },
        |_| {},
    )
}

/// The six figures and the pressure as one document, for a program.
pub fn document(surface: &dyn OperatorSurface, figures: &Figures) -> String {
    Json::document(|json| {
        json.string("scope", &figures.scope);
        json.string("source", &surface.source());
        write(json, figures);
        write_pressure(json, &surface.pressure(&figures.scope));
    })
}

/// The pressure figures published, as an object named `pressure`, each by
/// its kind's word; empty where none was published.
pub fn write_pressure(json: &mut Json, pressure: &PressureFigures) {
    json.object("pressure", |json| {
        for (counted, value) in pressure.published() {
            json.number(english::kind(counted), value);
        }
    });
}

/// The six figures and when they were observed, into an open object, each
/// named by its kind's word (`observe::Counted::word`).
pub fn write(json: &mut Json, figures: &Figures) {
    for counted in KINDS {
        json.number_or_null(english::kind(counted), figures.of(counted));
    }

    match figures.observed {
        Some(observed) => json.moment("observed", &time::document(observed)),
        None => json.null("observed"),
    }
}
