//! Enters-with-counters replacement (not an ETB trigger).

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect};

/// Parses `NAME enters with a COUNTER counter on …`.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let enters = lower.find(" enters with ")?;
    let after = &lower[enters + " enters with ".len()..];
    let (count, counter_kind) = parse_counter_phrase(after)?;
    Some(PatternMatch::abilities(
        "",
        vec![Ability::ReplacementEffect {
            when: "enters".into(),
            effects: vec![Effect::PutCounters {
                counter: counter_kind,
                amount: count,
                on: "self".into(),
            }],
                    oracle_paragraph: None,
        }],
    ))
}

/// Parses `a shield counter` / `two +1/+1 counters` style phrases.
fn parse_counter_phrase(after: &str) -> Option<(i64, String)> {
    let after = after.trim();
    if let Some(rest) = after.strip_prefix("a ") {
        let word = rest.split_whitespace().next()?;
        if word == "+1/+1" || rest.starts_with("+1/+1 counter") {
            return Some((1, "+1/+1".into()));
        }
        if rest.contains(" counter") {
            let kind = word.trim_end_matches('s').to_string();
            return Some((1, kind));
        }
    }
    if let Some(rest) = after.strip_prefix("an ") {
        let word = rest.split_whitespace().next()?;
        return Some((1, word.to_string()));
    }
    let mut parts = after.split_whitespace();
    let num_word = parts.next()?;
    let count = match num_word {
        "one" | "a" => 1,
        "two" => 2,
        "three" => 3,
        "four" => 4,
        "five" => 5,
        n => n.parse().ok()?,
    };
    let kind = parts.next()?.to_string();
    Some((count, kind))
}
