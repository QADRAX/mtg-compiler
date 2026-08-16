//! `NAME deals N damage to any target.`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, Target, TargetFilter};

/// Parses a one-shot damage-any-target **spell** ability (entire paragraph).
pub fn try_parse(_raw: &str, stripped: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let trimmed = stripped.trim().trim_end_matches('.').trim();
    let lower = trimmed.to_ascii_lowercase();
    // Refuse triggers / activated / delayed ("When you do, … deals").
    if lower.contains(':')
        || lower.starts_with("when ")
        || lower.starts_with("whenever ")
        || lower.contains(", ")
    {
        return None;
    }
    let needle = " deals ";
    let idx = lower.find(needle)?;
    if idx == 0 {
        return None;
    }
    let name = trimmed[..idx].trim();
    // Source name must match the card (Lightning Strike, not a mid-clause fragment).
    if !name.eq_ignore_ascii_case(&ctx.card.name) {
        return None;
    }
    let after = &trimmed[idx + needle.len()..];
    let amount_end = after.find(' ')?;
    let amount: i64 = after[..amount_end].parse().ok()?;
    let rest = after[amount_end..].trim_start().to_ascii_lowercase();
    if rest != "damage to any target" {
        return None;
    }
    Some(PatternMatch::abilities(
        "",
        vec![Ability::SpellAbility {
            effects: Some(vec![Effect::Damage {
                amount,
                x: None,
                targets: vec![Target::Target {
                    filter: TargetFilter::any_target(),
                }],
                recipients: vec![],
                dealer: None,
            }]),
            modal: None,
            resolution: crate::ir::ResolutionKind::UsesStack,
        }],
    ))
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/damage_any_target.rs"]
mod tests;
