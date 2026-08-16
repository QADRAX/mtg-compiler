//! Flashback → use_line cast_alt.

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{CostCombo, UseLine};

/// Parses `Flashback {cost}` into a use line (fixture convention).
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    if !lower.starts_with("flashback ") {
        return None;
    }
    let cost = stripped
        .split_whitespace()
        .skip(1)
        .collect::<Vec<_>>()
        .join(" ")
        .trim_end_matches('.')
        .to_string();
    Some(PatternMatch {
        pattern_id: "",
        abilities: vec![],
        use_lines: vec![UseLine::flashback(CostCombo::mana(cost))],
        cost_patch: None,
    })
}
