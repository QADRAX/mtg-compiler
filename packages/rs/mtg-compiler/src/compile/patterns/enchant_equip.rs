//! Aura Enchant line + Equipment Equip activated.

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, CostCombo, Effect};
use crate::np;

/// Parses `Enchant creature` (etc.) as a static enchant effect.
pub fn try_parse_enchant(
    _raw: &str,
    stripped: &str,
    _ctx: &PatternCtx<'_>,
) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    if !lower.starts_with("enchant ") {
        return None;
    }
    let target = stripped
        .split_whitespace()
        .skip(1)
        .collect::<Vec<_>>()
        .join(" ")
        .trim_end_matches('.')
        .to_string();
    Some(PatternMatch::abilities(
        "",
        vec![Ability::StaticAbility {
            name: None,
            layer: None,
            condition: None,
            restrictions: vec![],
            effects: vec![Effect::Enchant {
                filter: np::parse(&target),
            }],
            resolution: crate::ir::ResolutionKind::StaticContinuous,
        }],
    ))
}

/// Parses `Equip {N}` as an activated attach ability.
pub fn try_parse_equip(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    if !lower.starts_with("equip ") {
        return None;
    }
    let cost = stripped
        .split_whitespace()
        .skip(1)
        .collect::<Vec<_>>()
        .join(" ")
        .trim_end_matches('.')
        .to_string();
    // Only plain mana Equip — not "Equip worthy {1}" / named variants.
    if !is_plain_mana_cost(&cost) {
        return None;
    }
    Some(PatternMatch::abilities(
        "",
        vec![Ability::ActivatedAbility {
            name: None,
            costs: Some(CostCombo::mana(cost)),
            effects: Some(vec![Effect::Attach {
                to: "target_creature_you_control".into(),
            }]),
            tags: Some(vec!["equip".into()]),
            limits: None,
        activation: None,
        activate_reduction: None,
        resolution: crate::ir::ResolutionKind::UsesStack,
        }],
    ))
}

fn is_plain_mana_cost(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() {
        return false;
    }
    t.chars()
        .all(|c| c.is_ascii_alphanumeric() || "{}WUBRGC/".contains(c))
        && t.contains('{')
}
