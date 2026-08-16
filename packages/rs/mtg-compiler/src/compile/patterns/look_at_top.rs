//! `You may look at the top card of your library any time.`

use crate::compile::ability_word::split_ability_word;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, Zone};

/// Parses anytime top-card look static abilities (ability word optional).
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let (ability_name, body) = split_ability_word(stripped);
    let lower = body.to_ascii_lowercase().trim_end_matches('.').to_string();
    if lower != "you may look at the top card of your library any time" {
        return None;
    }
    Some(PatternMatch::abilities(
        "",
        vec![Ability::StaticAbility {
            name: ability_name,
            layer: None,
            condition: None,
            restrictions: vec![],
            effects: vec![Effect::Look {
                zone: Zone::Library,
                count: None,
                anytime: true,
            }],
            resolution: crate::ir::ResolutionKind::StaticContinuous,
        }],
    ))
}
