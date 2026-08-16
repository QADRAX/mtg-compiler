//! `Basic landcycling {N}` → use_line activate_in_hand.

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{CostCombo, UseLine};

/// Parses basic landcycling (and generic `Landcycling {N}`).
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("basic landcycling ") {
        r
    } else if let Some(r) = lower.strip_prefix("landcycling ") {
        r
    } else {
        return None;
    };
    let cost = rest
        .split_whitespace()
        .next()?
        .trim_end_matches('.')
        .to_string();
    if !cost.contains('{') {
        return None;
    }
    Some(PatternMatch {
        pattern_id: "",
        abilities: vec![],
        use_lines: vec![UseLine::basic_landcycling(CostCombo::mana(cost))],
        cost_patch: None,
    })
}
