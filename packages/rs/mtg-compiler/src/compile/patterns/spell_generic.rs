//! Generic spell one-shots (instant/sorcery paragraphs).

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::compile::spine::{is_instant_or_sorcery, parse_type_line};
use crate::ir::Ability;

/// On instants/sorceries, wraps remaining effect text as a spell ability.
pub fn try_parse(_raw: &str, stripped: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let parts = parse_type_line(ctx.card.type_line.as_deref().unwrap_or(""));
    if !is_instant_or_sorcery(&parts) {
        return None;
    }
    let text = stripped.trim().trim_end_matches('.').to_string();
    if text.is_empty() {
        return None;
    }
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("teamwork ")
        || lower.starts_with("choose one")
        || lower.starts_with("choose two")
    {
        return None;
    }
    Some(PatternMatch::abilities(
        "",
        vec![Ability::SpellAbility {
            effects: Some(crate::compile::parse_effect_text_with_deixis(
                &text,
                crate::ir::DiscourseRole::TargetedBySpell,
            )),
            modal: None,
            resolution: crate::ir::ResolutionKind::UsesStack,
        }],
    ))
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/spell_generic.rs"]
mod tests;
