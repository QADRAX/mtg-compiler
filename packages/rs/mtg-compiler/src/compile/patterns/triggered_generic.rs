//! Generic When/Whenever/At-the-beginning triggers (ability-word optional).

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, Restriction, TriggerEvent};

/// Parses unmatched triggered abilities into a typed frame + best-effort effects.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let body = strip_ability_word(stripped);
    let (body, once_per_turn) = strip_once_per_turn(body);
    let lower = body.to_ascii_lowercase();
    let when = if lower.starts_with("whenever ") {
        trigger_event(&lower["whenever ".len()..], &body["whenever ".len()..])
    } else if lower.starts_with("when ") {
        trigger_event(&lower["when ".len()..], &body["when ".len()..])
    } else if lower.starts_with("at the beginning of ") {
        let rest_l = &lower["at the beginning of ".len()..];
        if rest_l.starts_with("combat on your turn") {
            TriggerEvent::begin_combat_you()
        } else {
            trigger_event(rest_l, &body["at the beginning of ".len()..])
        }
    } else if lower.starts_with("at the beginning ") {
        trigger_event(
            &lower["at the beginning ".len()..],
            &body["at the beginning ".len()..],
        )
    } else {
        return None;
    };

    let effects = payoff_effects(&body);
    let restrictions = if once_per_turn {
        vec![Restriction::OncePerTurn]
    } else {
        vec![]
    };
    Some(PatternMatch::abilities(
        "",
        vec![Ability::TriggeredAbility {
            when: Some(when),
            condition: None,
            restrictions,
            effects,
            modal: None,
            limits: None,
            oracle_paragraph: None,
        }],
    ))
}

fn trigger_event(_lower_after: &str, orig_after: &str) -> TriggerEvent {
    let stop = orig_after
        .find(',')
        .or_else(|| orig_after.find('.'))
        .unwrap_or(orig_after.len());
    let chunk = orig_after[..stop].trim();
    TriggerEvent::raw(chunk)
}

fn strip_once_per_turn(s: &str) -> (String, bool) {
    let lower = s.to_ascii_lowercase();
    const PHRASE: &str = "this ability triggers only once each turn";
    if let Some(idx) = lower.rfind(PHRASE) {
        let head = s[..idx].trim().trim_end_matches('.').trim().to_string();
        (head, true)
    } else {
        (s.to_string(), false)
    }
}

fn strip_ability_word(s: &str) -> &str {
    let Some((left, right)) = s.split_once('—') else {
        return s;
    };
    let l = left.trim();
    if l.contains(':') || l.len() > 48 {
        return s;
    }
    let lu = l.to_ascii_uppercase();
    if is_roman(&lu) || l == "∞" {
        return s;
    }
    // Avoid stripping "Choose one —" style (handled elsewhere).
    let ll = l.to_ascii_lowercase();
    if ll.starts_with("choose ") {
        return s;
    }
    right.trim()
}

fn is_roman(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| matches!(c, 'I' | 'V' | 'X'))
}

fn payoff_effects(body: &str) -> Vec<Effect> {
    let lower = body.to_ascii_lowercase();
    let payoff = if let Some(idx) = body.find(',') {
        body[idx + 1..].trim().trim_end_matches('.')
    } else {
        body.trim().trim_end_matches('.')
    };
    let _ = lower;
    crate::compile::parse_effect_text(payoff)
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/triggered_generic.rs"]
mod tests;

