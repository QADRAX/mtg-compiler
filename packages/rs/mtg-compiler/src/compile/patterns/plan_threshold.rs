//! Plan threshold: `When the Nth plan counter is put on …`

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, Event, EventSubject, TriggerPred};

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

    let effects = if let Some(idx) = raw.find("When you do,") {
        let payoff = raw[idx + "When you do,".len()..].trim().trim_end_matches('.');
        let mut fx = vec![Effect::SacrificeSelf];
        fx.extend(crate::compile::parse_effect_text(payoff));
        fx
    } else if let Some(idx) = stripped.find("When you do,") {
        let payoff = stripped[idx + "When you do,".len()..]
            .trim()
            .trim_end_matches('.');
        let mut fx = vec![Effect::SacrificeSelf];
        fx.extend(crate::compile::parse_effect_text(payoff));
        fx
    } else if let Some(payoff) = payoff_after_when_comma(stripped) {
        // `…, sacrifice it, draw a card, and put …`
        parse_comma_and_effects(payoff)
    } else {
        vec![Effect::SacrificeSelf]
    };

    Some(PatternMatch::abilities(
        "",
        vec![Ability::triggered(
            TriggerPred::when(Event::PutCounter {
                counter: "plan".into(),
                on: EventSubject::source(),
                who: None,
                ordinal: Some(n as u32),
            }),
            effects,
        )],
    ))
}

fn payoff_after_when_comma(stripped: &str) -> Option<&str> {
    let lower = stripped.to_ascii_lowercase();
    let anchor = lower.find("plan counter")?;
    let comma = lower[anchor..].find(", ")?;
    Some(stripped[anchor + comma + 2..].trim().trim_end_matches('.'))
}

fn parse_comma_and_effects(payoff: &str) -> Vec<Effect> {
    let mut parts = Vec::new();
    let lower = payoff.to_ascii_lowercase();
    // Split "A, B, and C" / "A, B and C"
    let mut start = 0usize;
    let chars: Vec<char> = payoff.chars().collect();
    let lower_chars: Vec<char> = lower.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if starts_at(&lower_chars, i, ", and ") {
            parts.push(slice(&chars, start, i));
            i += ", and ".chars().count();
            start = i;
            continue;
        }
        if starts_at(&lower_chars, i, " and ") && i > 0 {
            // Only treat as list joiner when preceded by a comma-separated item
            // or when this is the sole "and" between two effects.
            parts.push(slice(&chars, start, i));
            i += " and ".chars().count();
            start = i;
            continue;
        }
        if chars[i] == ',' && i + 1 < chars.len() && chars[i + 1] == ' ' {
            parts.push(slice(&chars, start, i));
            i += 2;
            start = i;
            continue;
        }
        i += 1;
    }
    if start < chars.len() {
        parts.push(slice(&chars, start, chars.len()));
    }
    if parts.is_empty() {
        return crate::compile::parse_effect_text(payoff);
    }
    let mut out = Vec::new();
    for p in parts {
        let p = p.trim().trim_end_matches('.').trim();
        if p.is_empty() {
            continue;
        }
        out.extend(crate::compile::parse_effect_text(p));
    }
    out
}

fn slice(chars: &[char], start: usize, end: usize) -> String {
    chars[start..end].iter().collect()
}

fn starts_at(chars: &[char], i: usize, needle: &str) -> bool {
    let n: Vec<char> = needle.chars().collect();
    if i + n.len() > chars.len() {
        return false;
    }
    chars[i..i + n.len()] == n[..]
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
