//! `When this Equipment enters, attach it to target creature you control.`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, TriggerEvent};

/// Parses Equipment ETB auto-attach (entire paragraph only).
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase().trim_end_matches('.').to_string();
    let to = if lower == "when this equipment enters, attach it to target creature you control" {
        "target_creature_you_control"
    } else if lower == "when this equipment enters, attach it to target creature" {
        "target_creature"
    } else {
        return None;
    };
    Some(PatternMatch::abilities(
        "",
        vec![Ability::triggered(
            TriggerEvent::named("etb"),
            vec![Effect::Attach { to: to.into() }],
        )],
    ))
}
