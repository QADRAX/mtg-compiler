//! `At the beginning of combat on your turn, …`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses beginning-of-combat triggers on your turn.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let prefix = "at the beginning of combat on your turn, ";
    let rest = lower.strip_prefix(prefix)?;
    let effects = parse_put_p1p1_target(rest).unwrap_or_else(|| {
        crate::compile::parse_effect_text(
            stripped[prefix.len()..].trim().trim_end_matches('.'),
        )
    });
    Some(PatternMatch::abilities(
        "",
        vec![Ability::TriggeredAbility {
            when: Some("begin_combat_your_turn".into()),
            effects,
            modal: None,
                    oracle_paragraph: None,
        }],
    ))
}

fn parse_put_p1p1_target(rest: &str) -> Option<Vec<Effect>> {
    let rest = rest.trim().trim_end_matches('.');
    if rest.starts_with("put a +1/+1 counter on target creature you control") {
        return Some(vec![Effect::PutCounters {
            counter: "+1/+1".into(),
            amount: 1,
            on: "target_creature_you_control".into(),
        }]);
    }
    None
}
