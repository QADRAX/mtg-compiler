//! Last-resort wrap: never emit raw_clause for unmatched permanent text.

use crate::compile::parse_effect_text;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::compile::spine::{is_instant_or_sorcery, parse_type_line};
use crate::ir::Ability;

/// Wraps any remaining paragraph as static (permanent) or spell ability.
pub fn try_parse(_raw: &str, stripped: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let text = stripped.trim().trim_end_matches('.').to_string();
    if text.is_empty() {
        return None;
    }
    let effects = parse_effect_text(&text);
    let parts = parse_type_line(ctx.card.type_line.as_deref().unwrap_or(""));
    if is_instant_or_sorcery(&parts) {
        return Some(PatternMatch::abilities(
            "",
            vec![Ability::SpellAbility {
                effects: Some(effects),
                modal: None,
                resolution: crate::ir::ResolutionKind::UsesStack,
        }],
        ));
    }
    Some(PatternMatch::abilities(
        "",
        vec![Ability::StaticAbility {
            name: None,
            layer: None,
            condition: None,
            restrictions: vec![],
            effects,
            resolution: crate::ir::ResolutionKind::StaticContinuous,
        }],
    ))
}
