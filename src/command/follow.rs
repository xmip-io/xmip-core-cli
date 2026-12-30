//! `--follow` with `health` or `measure`: the answer for the publication as
//! it is, then a new answer each time the surface says its publication may
//! have advanced — read again, the selection matched again, and said only
//! where it differs from the last one said — one JSON Lines record each,
//! until Ctrl+C, which is the normal end of a follow (ADR-0014 clause 10).

use std::io::Write;
use std::sync::Arc;

use operate::surface::OperatorSurface;
use operate::surface::scope_selection::ScopeSelection;
use xcore::wake::Revision;

use crate::invocation::Invocation;
use crate::run::Writers;

/// Read once and render what is chosen, structured where the line asks it.
pub type Once = fn(
    &dyn OperatorSurface,
    &ScopeSelection,
    bool,
    output: &mut dyn Write,
    error: &mut dyn Write,
) -> i32;

/// What the line asks: a follow, each answer `document`'s, or `once`'s one.
pub fn or_once(
    surface: &dyn OperatorSurface,
    chosen: &ScopeSelection,
    invocation: &Invocation,
    document: &dyn Fn(&dyn OperatorSurface, &ScopeSelection) -> String,
    once: Once,
    to: &mut Writers<'_>,
) -> i32 {
    if invocation.follow {
        run(surface, chosen, document, to.output, to.stop)
    } else {
        let structured = invocation.format.structured();
        once(surface, chosen, structured, to.output, to.error)
    }
}

/// Follow `chosen` on `surface`, each answer `document`'s, until `stop`
/// is raised: exit 0.
pub fn run(
    surface: &dyn OperatorSurface,
    chosen: &ScopeSelection,
    document: &dyn Fn(&dyn OperatorSurface, &ScopeSelection) -> String,
    output: &mut dyn Write,
    stop: &Arc<Revision>,
) -> i32 {
    let mut last: Option<String> = None;

    surface.watch(stop, &mut |_| {
        // A pattern names the scopes that exist now; one that names none now
        // answers for none rather than ending the follow.
        let now =
            ScopeSelection::of(surface, &chosen.argument).unwrap_or_else(|_| ScopeSelection {
                argument: chosen.argument.clone(),
                patterned: chosen.patterned,
                scopes: Vec::new(),
            });
        let answer = document(surface, &now);

        if last.as_ref() != Some(&answer) {
            crate::say(output, &answer);
            // A follower reads each record as it is said, so each is
            // flushed: one record is the batch here.
            #[expect(
                clippy::let_underscore_must_use,
                reason = "a reader that went away, as a closed pipe does, takes nothing more; \
                          the follow ends at Ctrl+C, not at the console"
            )]
            let _ = output.flush();
            last = Some(answer);
        }
    });

    0
}
