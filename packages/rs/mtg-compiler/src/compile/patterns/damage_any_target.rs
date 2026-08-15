//! `NAME deals N damage to any target.`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, Target, TargetFilter};

/// Parses a one-shot damage-any-target spell ability.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let needle = " deals ";
    let idx = lower.find(needle)?;
    let after = &stripped[idx + needle.len()..];
    let amount_end = after.find(' ')?;
    let amount: i64 = after[..amount_end].parse().ok()?;
    let rest = after[amount_end..].trim_start().to_ascii_lowercase();
    if !rest.starts_with("damage to any target") {
        return None;
    }
    Some(PatternMatch::abilities(
        "",
        vec![Ability::SpellAbility {
            effects: Some(vec![Effect::Damage {
                amount,
                targets: vec![Target::Target {
                    filter: TargetFilter::any_target(),
                }],
                recipients: vec![],
            }]),
            modal: None,
                    oracle_paragraph: None,
        }],
    ))
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/damage_any_target.rs"]
mod tests;

