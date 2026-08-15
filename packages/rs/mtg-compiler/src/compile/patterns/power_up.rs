//! Power-up activated abilities.

use crate::compile::paragraph::strip_reminders;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, AbilityLimits, ActivationCosts, Effect, ObjectRef};

/// Parses `Power-up — {cost}: Put … counters …`.
pub fn try_parse(raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    if !lower.starts_with("power-up") && !lower.starts_with("power up") {
        return None;
    }
    let dash = stripped.find('—').or_else(|| stripped.find('-'))?;
    let rest = stripped[dash + dash_len(stripped, dash)..].trim();
    let colon = rest.find(':')?;
    let cost = rest[..colon].trim().to_string();
    let effect_text = rest[colon + 1..].trim().trim_end_matches('.');
    // Only short-circuit to put-counters when that is the entire payload.
    let effects = if put_counters_only(effect_text) {
        parse_put_counters(effect_text).unwrap_or_else(|| crate::compile::parse_effect_text(effect_text))
    } else {
        crate::compile::parse_effect_text(effect_text)
    };
    Some(PatternMatch::abilities(
        "",
        vec![Ability::ActivatedAbility {
            name: None,
            costs: Some(ActivationCosts::mana(cost)),
            effects: Some(effects),
            tags: Some(vec!["power_up".into()]),
            limits: Some(AbilityLimits {
                once: Some(true),
                power_up: Some(true),
                once_per_turn: None,
            }),
            oracle_snippet: Some(strip_reminders(raw)),
            timing: None,
                    oracle_paragraph: None,
        }],
    ))
}

fn dash_len(s: &str, idx: usize) -> usize {
    s[idx..].chars().next().map(|c| c.len_utf8()).unwrap_or(1)
}

fn parse_put_counters(text: &str) -> Option<Vec<Effect>> {
    let lower = text.to_ascii_lowercase();
    if !lower.starts_with("put ") {
        return None;
    }
    let rest = &lower[4..];
    let count = if rest.starts_with("a ") || rest.starts_with("an ") {
        1
    } else if rest.starts_with("two ") {
        2
    } else if rest.starts_with("three ") {
        3
    } else {
        return None;
    };
    if !rest.contains("+1/+1") {
        return None;
    }
    Some(vec![Effect::put_n_counters("+1/+1", ObjectRef::this(), count)])
}

fn put_counters_only(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    if lower.contains(" and ") || lower.contains(". ") || lower.contains(',') {
        return false;
    }
    // Card-name recipients (`on Abomination`) are not emitted as `this creature`.
    lower.ends_with(" on this creature")
        || lower.ends_with(" on this permanent")
        || lower.ends_with(" on it")
}
