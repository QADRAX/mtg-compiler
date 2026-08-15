//! `When this Equipment enters, attach it to target creature you control.`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, TriggerEvent};

/// Parses Equipment ETB auto-attach.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    if !lower.starts_with("when this equipment enters, attach it to ") {
        return None;
    }
    let to = if lower.contains("target creature you control") {
        "target_creature_you_control"
    } else {
        "target_creature"
    };
    Some(PatternMatch::abilities(
        "",
        vec![Ability::triggered(
            TriggerEvent::named("etb"),
            vec![Effect::Attach { to: to.into() }],
        )],
    ))
}
