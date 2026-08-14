//! `When this land enters, surveil N.`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses ETB surveil.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("when this land enters, surveil ")
        .or_else(|| lower.strip_prefix("when this creature enters, surveil "))
        .or_else(|| lower.strip_prefix("when this permanent enters, surveil "))?;
    let n: i64 = rest
        .split_whitespace()
        .next()?
        .trim_end_matches('.')
        .parse()
        .ok()?;
    Some(PatternMatch::abilities(
        "",
        vec![Ability::TriggeredAbility {
            when: Some("etb_self".into()),
            effects: vec![Effect::Surveil { amount: n }], modal: None,
                    oracle_paragraph: None,
        }],
    ))
}
