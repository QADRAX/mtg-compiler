//! Static grant keyword while a counter is present (layer 6).

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Condition, Effect, EffectTo};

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
        Condition::HasCounter {
            counter: "shield".into(),
            on: "self".into(),
        }
    } else {
        Condition::RawCondition {
            text: stripped.to_string(),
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
                to: EffectTo::Filter {
                    you_and_other: "Hero".into(),
                },
            }],
                    oracle_paragraph: None,
        }],
    ))
}
