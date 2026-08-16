//! `This spell costs {N} less to cast if …`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{
    Characteristics, CondPred, Condition, ControllerRef, CostPatch, CostReduction, MatchContext,
    ObjectMatch,
};

/// Parses conditional cast-cost reduction into a cost patch.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let rest = lower.strip_prefix("this spell costs ")?;
    let amount_end = rest.find(" less to cast")?;
    let amount = rest[..amount_end].trim();
    if !amount.starts_with('{') {
        return None;
    }
    let condition = if let Some(idx) = lower.find(" less to cast if ") {
        let start = idx + " less to cast if ".len();
        let cond_text = stripped[start..].trim().trim_end_matches('.');
        Some(parse_reduction_condition(cond_text))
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

fn parse_reduction_condition(text: &str) -> Condition {
    let lower = text.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("you control a ") {
        let typ = rest.trim();
        if !typ.is_empty() {
            return Condition::atom(CondPred::Controls {
                filter: ObjectMatch {
                    characteristics: Characteristics {
                        types: vec![typ.to_string()],
                        ..Default::default()
                    },
                    context: MatchContext {
                        controller: Some(ControllerRef::You),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            });
        }
    }
    Condition::Unknown
}
