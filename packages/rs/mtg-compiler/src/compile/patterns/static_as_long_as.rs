//! `As long as …, …` static abilities (typed wrapper + compiled payoff).

use crate::compile::parse_effect_text;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Condition};

/// Parses leading `As long as` static abilities.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    if !lower.starts_with("as long as ") {
        return None;
    }
    let after = &stripped["as long as ".len()..];
    let comma = after.find(',')?;
    let cond = after[..comma].trim();
    let payoff = after[comma + 1..].trim().trim_end_matches('.');
    Some(PatternMatch::abilities(
        "",
        vec![Ability::StaticAbility {
            name: None,
            layer: None,
            condition: Some(Condition::RawCondition {
                text: cond.to_string(),
            }),
            restrictions: vec![],
            effects: parse_effect_text(payoff),
                    oracle_paragraph: None,
        }],
    ))
}
