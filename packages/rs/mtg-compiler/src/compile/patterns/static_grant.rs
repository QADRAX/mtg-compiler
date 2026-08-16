//! Static grant keyword while a counter is present (layer 6).

use crate::np;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, CondPred, Condition, Effect, EffectTo, ObjectRef};

/// Parses Cap America–style “as long as … have hexproof”.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    if !lower.starts_with("as long as ") {
        return None;
    }
    if !lower.contains("have hexproof") && !lower.contains("has hexproof") {
        return None;
    }
    let condition = if lower.contains("shield counter") {
        Condition::atom(CondPred::HasCounter {
            counter: "shield".into(),
            on: ObjectRef::Source,
        })
    } else {
        Condition::opponent_has_cast_spell_this_turn()
    };
    // Prefer the printed grant subject after the comma.
    let grant_to = if let Some(idx) = lower.rfind(", ") {
        let after = stripped[idx + 2..].trim().trim_end_matches('.');
        let after_l = after.to_ascii_lowercase();
        let cut = if let Some(s) = after_l.strip_suffix(" have hexproof") {
            s.len()
        } else if let Some(s) = after_l.strip_suffix(" has hexproof") {
            s.len()
        } else {
            after.len()
        };
        EffectTo::Filter {
            filter: np::parse(after[..cut].trim()),
        }
    } else {
        EffectTo::Filter {
            filter: np::parse("you and other Heroes you control"),
        }
    };
    Some(PatternMatch::abilities(
        "",
        vec![Ability::StaticAbility {
            name: None,
            layer: Some(6),
            condition: Some(condition),
            restrictions: vec![],
            effects: vec![Effect::GrantKeyword {
                keyword: "hexproof".into(),
                to: grant_to,
            }],
            resolution: crate::ir::ResolutionKind::StaticContinuous,
        }],
    ))
}
