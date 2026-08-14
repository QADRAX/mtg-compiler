//! Landfall — `Whenever a land you control enters, …`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses landfall triggers (ability word optional).
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let body = strip_ability_word(stripped);
    let lower = body.to_ascii_lowercase();
    let prefix = "whenever a land you control enters, ";
    let rest = lower.strip_prefix(prefix)?;
    let effects = parse_put_effects(rest).unwrap_or_else(|| {
        crate::compile::parse_effect_text(body[prefix.len()..].trim().trim_end_matches('.'))
    });
    Some(PatternMatch::abilities(
        "",
        vec![Ability::TriggeredAbility {
            when: Some("landfall".into()),
            effects,
            modal: None,
                    oracle_paragraph: None,
        }],
    ))
}

fn strip_ability_word(s: &str) -> &str {
    if let Some((left, right)) = s.split_once('—') {
        let l = left.trim().to_ascii_lowercase();
        // Only strip when left looks like an ability word (short, no colon).
        if !left.contains(':') && l.len() <= 24 {
            return right.trim();
        }
    }
    s
}

fn parse_put_effects(rest: &str) -> Option<Vec<Effect>> {
    let rest = rest.trim().trim_end_matches('.');
    // Claim the Kingdom: put a +1/+1 counter on target creature you control and a plan counter on this enchantment
    if let Some(after) = rest.strip_prefix("put a +1/+1 counter on target creature you control and a ")
    {
        if let Some(counter) = after.strip_suffix(" counter on this enchantment") {
            return Some(vec![
                Effect::PutCounters {
                    counter: "+1/+1".into(),
                    amount: 1,
                    on: "target_creature_you_control".into(),
                },
                Effect::PutCounters {
                    counter: counter.trim().into(),
                    amount: 1,
                    on: "self".into(),
                },
            ]);
        }
    }
    if rest.starts_with("put a +1/+1 counter on target creature you control") {
        return Some(vec![Effect::PutCounters {
            counter: "+1/+1".into(),
            amount: 1,
            on: "target_creature_you_control".into(),
        }]);
    }
    if rest.starts_with("put a +1/+1 counter on ") {
        // e.g. Zabu token text
        return Some(vec![Effect::PutCounters {
            counter: "+1/+1".into(),
            amount: 1,
            on: "self".into(),
        }]);
    }
    None
}
