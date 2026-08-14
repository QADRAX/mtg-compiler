//! `Whenever you draw your second card each turn, …`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses the draw-second-card triggered ability template.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let prefix = "whenever you draw your second card each turn, ";
    let rest = lower.strip_prefix(prefix)?;
    let effects = parse_put_p1p1_on_self(rest).unwrap_or_else(|| {
        crate::compile::parse_effect_text(
            stripped[prefix.len()..].trim().trim_end_matches('.'),
        )
    });
    Some(PatternMatch::abilities(
        "",
        vec![Ability::TriggeredAbility {
            when: Some("draw_second_card".into()),
            effects,
            modal: None,
                    oracle_paragraph: None,
        }],
    ))
}

fn parse_put_p1p1_on_self(rest: &str) -> Option<Vec<Effect>> {
    let rest = rest.trim().trim_end_matches('.');
    if rest.starts_with("put a +1/+1 counter on this creature")
        || rest.starts_with("put a +1/+1 counter on it")
    {
        return Some(vec![Effect::PutCounters {
            counter: "+1/+1".into(),
            amount: 1,
            on: "self".into(),
        }]);
    }
    None
}
