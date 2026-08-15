//! `When this creature enters, it connives.`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, TriggerEvent};

/// Parses ETB connive keyword action.
pub fn try_parse(_raw: &str, stripped: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let name = ctx.card.name.to_ascii_lowercase();
    let ok = lower == "when this creature enters, it connives"
        || lower == "when this permanent enters, it connives"
        || lower == format!("when {name} enters, it connives")
        || lower.starts_with("when this creature enters, it connives.")
        || lower.starts_with(&format!("when {name} enters, it connives"));
    if !ok {
        return None;
    }
    Some(PatternMatch::abilities(
        "",
        vec![Ability::triggered(
            TriggerEvent::named("etb"),
            vec![Effect::Connive {
                subject: None,
                optional: false,
            }],
        )],
    ))
}
