//! Landfall — `Whenever a land you control enters, …`

use crate::compile::ability_word::split_ability_word;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, ObjectRef, TriggerEvent};

/// Parses landfall triggers (ability word optional).
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let (ability_name, body) = split_ability_word(stripped);
    let lower = body.to_ascii_lowercase();
    let prefix = "whenever a land you control enters, ";
    let rest = lower.strip_prefix(prefix)?;
    let effects = parse_put_effects(rest).unwrap_or_else(|| {
        crate::compile::parse_effect_text(body[prefix.len()..].trim().trim_end_matches('.'))
    });
    let mut ability = Ability::triggered(
        TriggerEvent::filtered(
            "etb",
            crate::ir::ObjectFilter {
                characteristics: crate::ir::Characteristics {
                    types: vec!["land".into()],
                    ..Default::default()
                },
                context: crate::ir::MatchContext {
                    controller: Some(crate::ir::ControllerRef::You),
                    ..Default::default()
                },
                ..Default::default()
            },
        ),
        effects,
    );
    if let Ability::TriggeredAbility { name, .. } = &mut ability {
        *name = ability_name;
    }
    Some(PatternMatch::abilities("", vec![ability]))
}

fn parse_put_effects(rest: &str) -> Option<Vec<Effect>> {
    let rest = rest.trim().trim_end_matches('.');
    // Claim the Kingdom: put a +1/+1 counter on target creature you control and a plan counter on this enchantment
    if let Some(after) = rest.strip_prefix("put a +1/+1 counter on target creature you control and a ")
    {
        if let Some(counter) = after.strip_suffix(" counter on this enchantment") {
            return Some(vec![
                Effect::put_n_counters(
                    "+1/+1",
                    ObjectRef::target_creature_you_control(),
                    1,
                ),
                Effect::put_n_counters(counter.trim(), ObjectRef::this(), 1),
            ]);
        }
    }
    if rest.starts_with("put a +1/+1 counter on target creature you control") {
        return Some(vec![Effect::put_n_counters(
            "+1/+1",
            ObjectRef::target_creature_you_control(),
            1,
        )]);
    }
    if rest.starts_with("put a +1/+1 counter on ") {
        // e.g. Zabu token text
        return Some(vec![Effect::put_n_counters("+1/+1", ObjectRef::this(), 1)]);
    }
    None
}
