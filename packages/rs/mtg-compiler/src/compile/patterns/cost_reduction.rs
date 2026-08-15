//! `This spell costs {N} less to cast if …`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{CostPatch, CostReduction};

/// Parses conditional cast-cost reduction into a cost patch.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let rest = lower.strip_prefix("this spell costs ")?;
    let amount_end = rest.find(" less to cast")?;
    let amount = rest[..amount_end].trim();
    if !amount.starts_with('{') {
        return None;
    }
    // Preserve printed casing for the condition operand.
    let condition = if let Some(idx) = lower.find(" less to cast if ") {
        let start = idx + " less to cast if ".len();
        Some(
            stripped[start..]
                .trim()
                .trim_end_matches('.')
                .to_string(),
        )
    } else {
        None
    };
    Some(PatternMatch {
        pattern_id: "",
        abilities: vec![],
        use_lines: vec![],
        cost_patch: Some(CostPatch::reduction(CostReduction {
            amount: amount.to_string(),
            condition,
        })),
    })
}
