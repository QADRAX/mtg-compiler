//! `When this land enters, you gain N life.`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, TriggerEvent};

/// Parses simple ETB gain-life triggers.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    // When this land/creature/permanent enters, you gain N life.
    let rest = if let Some(r) = lower.strip_prefix("when this land enters, ") {
        r
    } else if let Some(r) = lower.strip_prefix("when this creature enters, ") {
        r
    } else if let Some(r) = lower.strip_prefix("when this permanent enters, ") {
        r
    } else {
        // NAME enters the battlefield, you gain N life. (older)
        let idx = lower.find(" enters, you gain ")?;
        &lower[idx + " enters, you gain ".len()..]
    };
    let rest = rest.trim().trim_end_matches('.');
    let amount = parse_you_gain_life(rest)?;
    Some(PatternMatch::abilities(
        "",
        vec![Ability::triggered(
            TriggerEvent::named("etb"),
            vec![Effect::GainLife { amount }],
        )],
    ))
}

fn parse_you_gain_life(s: &str) -> Option<i64> {
    let s = s.trim().trim_end_matches('.');
    let s = s.strip_prefix("you gain ").unwrap_or(s);
    let num = s.strip_suffix(" life")?.trim();
    num.parse().ok()
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/etb_gain_life.rs"]
mod tests;

