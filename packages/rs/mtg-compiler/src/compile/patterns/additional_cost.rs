//! `As an additional cost to cast this spell, …` freeform combo (not catalog teamwork).

use crate::compile::patterns::{parse_costs, PatternCtx, PatternMatch};
use crate::ir::CostPatch;

/// Parses a mandatory additional-cost sentence into a play-line cost patch.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let prefix = "as an additional cost to cast this spell, ";
    let rest_l = lower.strip_prefix(prefix)?;
    let start = prefix.len();
    let rest = stripped.get(start..).unwrap_or(rest_l).trim().trim_end_matches('.');
    if rest.is_empty() {
        return None;
    }
    let combo = parse_costs(rest)?;
    if combo.has_unknown() {
        return None;
    }
    Some(PatternMatch {
        pattern_id: "",
        abilities: vec![],
        use_lines: vec![],
        cost_patch: Some(CostPatch::additional_combo(combo)),
    })
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/additional_cost.rs"]
mod tests;
