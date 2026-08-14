//! Plan threshold: `When the Nth plan counter is put on …`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses the Plan payoff trigger (sacrifice + optional “When you do” clause).
pub fn try_parse(raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    if !lower.starts_with("when the ") || !lower.contains("plan counter") {
        return None;
    }
    // When the fourth plan counter is put on …
    let after_when = lower.strip_prefix("when the ")?;
    let (nth_word, rest) = after_when.split_once(' ')?;
    let n = ordinal_word(nth_word)?;
    if !rest.starts_with("plan counter") {
        return None;
    }
    let mut effects = vec![Effect::SacrificeSelf];
    if let Some(idx) = raw.find("When you do,") {
        let payoff = raw[idx..].trim().trim_end_matches('.');
        effects.extend(crate::compile::parse_effect_text(payoff));
    } else if let Some(idx) = stripped.find("When you do,") {
        let payoff = stripped[idx..].trim().trim_end_matches('.');
        effects.extend(crate::compile::parse_effect_text(payoff));
    }
    Some(PatternMatch::abilities(
        "",
        vec![Ability::TriggeredAbility {
            when: Some(format!("plan_counter_{n}")),
            effects,
            modal: None,
                    oracle_paragraph: None,
        }],
    ))
}

fn ordinal_word(w: &str) -> Option<i64> {
    match w {
        "first" => Some(1),
        "second" => Some(2),
        "third" => Some(3),
        "fourth" => Some(4),
        "fifth" => Some(5),
        "sixth" => Some(6),
        "seventh" => Some(7),
        "eighth" => Some(8),
        "ninth" => Some(9),
        "tenth" => Some(10),
        _ => None,
    }
}
