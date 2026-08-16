//! `At the beginning of combat on your turn, …`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, ObjectRef, TriggerPred};

/// Parses beginning-of-combat triggers on your turn.
pub fn try_parse(_raw: &str, stripped: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let prefix = "at the beginning of combat on your turn, ";
    let rest = lower.strip_prefix(prefix)?;
    let payoff = stripped[prefix.len()..].trim().trim_end_matches('.');
    let mut effects = parse_put_p1p1_target(rest)
        .unwrap_or_else(|| crate::compile::parse_effect_text(payoff));
    super::triggered_generic::fix_source_name_payoff_refs(
        &mut effects,
        payoff,
        ctx.card.name.as_str(),
    );
    Some(PatternMatch::abilities(
        "",
        vec![Ability::triggered(TriggerPred::begin_combat_you(), effects)],
    ))
}

fn parse_put_p1p1_target(rest: &str) -> Option<Vec<Effect>> {
    let rest = rest.trim().trim_end_matches('.');
    if rest.starts_with("put a +1/+1 counter on target creature you control") {
        return Some(vec![Effect::put_n_counters(
            "+1/+1",
            ObjectRef::target_creature_you_control(),
            1,
        )]);
    }
    None
}
