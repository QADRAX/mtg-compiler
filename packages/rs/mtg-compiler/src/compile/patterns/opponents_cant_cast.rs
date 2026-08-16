//! `Your opponents can't cast spells during your turn.`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses the opponents-can't-cast-on-your-turn static ability.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase().trim_end_matches('.').to_string();
    let norm = lower.replace('\u{2019}', "'");
    if norm != "your opponents can't cast spells during your turn" {
        return None;
    }
    Some(PatternMatch::abilities(
        "",
        vec![Ability::StaticAbility {
            name: None,
            layer: None,
            condition: None,
            restrictions: vec![],
            effects: vec![Effect::OpponentsCantCast {
                during: "your_turn".into(),
            }],
            resolution: crate::ir::ResolutionKind::StaticContinuous,
        }],
    ))
}
