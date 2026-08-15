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
    let condition = tip_as_long_as_condition(cond)?;
    Some(PatternMatch::abilities(
        "",
        vec![Ability::StaticAbility {
            name: None,
            layer: None,
            condition: Some(condition),
            restrictions: vec![],
            effects: parse_effect_text(payoff),
        }],
    ))
}

fn tip_as_long_as_condition(cond: &str) -> Option<Condition> {
    let c = cond.trim().to_ascii_lowercase();
    if c.contains("cast a spell this turn") || c.contains("has cast a spell this turn") {
        return Some(Condition::OpponentHasCastSpellThisTurn);
    }
    if c.contains("aura leaves") {
        return Some(Condition::ThisAuraLeavesBattlefield);
    }
    if c.contains("enchantment leaves") {
        return Some(Condition::ThisEnchantmentLeavesBattlefield);
    }
    // Untyped condition → fail the pattern (caller falls through to Unknown ability).
    None
}
