//! `If you would put … counters on …` replacement effects.

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{
    Ability, Characteristics, ControllerRef, MatchContext, ObjectFilter,
};

/// Parses Doc Samson–style would-put-counters replacement.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let lower = lower.trim().trim_end_matches('.');
    const TAIL: &str = ", put that many plus one of each of those kinds of counters on that permanent instead";
    if !lower.starts_with("if you would put one or more counters on ") || !lower.ends_with(TAIL) {
        return None;
    }
    let on_start = lower.find("one or more counters on ").unwrap() + "one or more counters on ".len();
    let on_end = lower.find(TAIL).unwrap();
    let on_text = stripped[on_start..on_end].trim();
    if on_text.eq_ignore_ascii_case("a permanent you control") {
        let filter = ObjectFilter {
            characteristics: Characteristics {
                types: vec!["permanent".into()],
                ..Default::default()
            },
            context: MatchContext {
                controller: Some(ControllerRef::You),
                ..Default::default()
            },
            ..Default::default()
        };
        return Some(PatternMatch::abilities(
            "",
            vec![Ability::would_put_counters_replacement(filter, 1)],
        ));
    }
    None
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/e12_replacement_counters.rs"]
mod tests;
