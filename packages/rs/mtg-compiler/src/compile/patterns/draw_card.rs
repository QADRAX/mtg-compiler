//! `Draw a card.` / `Draw N cards.` as spell (or one-shot) ability.

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses a standalone draw instruction.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase().trim_end_matches('.').to_string();
    let amount = if lower == "draw a card" {
        1
    } else {
        let rest = lower.strip_prefix("draw ")?;
        let n = rest.strip_suffix(" cards")?.trim();
        n.parse().ok()?
    };
    Some(PatternMatch::abilities(
        "",
        vec![Ability::SpellAbility {
            effects: Some(vec![Effect::draw_cards(amount)]),
            modal: None,
            resolution: crate::ir::ResolutionKind::UsesStack,
        }],
    ))
}
