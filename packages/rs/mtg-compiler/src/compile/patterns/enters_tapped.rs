//! `This land enters tapped.` / `~ enters the battlefield tapped.`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses enters-tapped replacement text.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase().trim_end_matches('.').to_string();
    let ok = lower == "this land enters tapped"
        || lower == "this creature enters tapped"
        || lower == "this permanent enters tapped"
        || lower.ends_with(" enters the battlefield tapped")
        || lower.ends_with(" enters tapped");
    if !ok {
        return None;
    }
    // Avoid matching unrelated “… enters tapped” mid-sentence abilities with costs.
    if lower.contains(':') {
        return None;
    }
    Some(PatternMatch::abilities(
        "",
        vec![Ability::ReplacementEffect {
            when: "enters".into(),
            effects: vec![Effect::EntersTapped],
                    oracle_paragraph: None,
        }],
    ))
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/enters_tapped.rs"]
mod tests;

