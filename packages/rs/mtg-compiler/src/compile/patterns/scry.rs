//! `Scry N.` keyword action line.

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses a scry instruction paragraph.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase().trim_end_matches('.').to_string();
    let rest = lower.strip_prefix("scry ")?;
    let amount: i64 = rest.trim().parse().ok()?;
    Some(PatternMatch::abilities(
        "",
        vec![Ability::SpellAbility {
            effects: Some(vec![Effect::keyword_action_amount("scry", amount)]),
            modal: None,
            resolution: crate::ir::ResolutionKind::UsesStack,
        }],
    ))
}
