//! Saga chapter lines and lore-counter reminder skip.

use crate::compile::parse_effect_text;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::Ability;

/// Parses `I — …` saga chapters; skips intrinsic lore reminder.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    if is_saga_reminder(stripped) {
        return Some(PatternMatch::empty(""));
    }
    let chapter = parse_roman_prefix(stripped)?;
    let rest = stripped[chapter.1..].trim();
    let rest = rest
        .trim_start_matches('—')
        .trim_start_matches('-')
        .trim();
    let effects = parse_effect_text(rest);
    Some(PatternMatch::abilities(
        "",
        vec![Ability::SagaChapter {
            chapter: chapter.0,
            effects,
        }],
    ))
}

fn is_saga_reminder(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    lower.contains("as this saga enters") && lower.contains("lore counter")
}

fn parse_roman_prefix(s: &str) -> Option<(i64, usize)> {
    let first = s.split_whitespace().next()?;
    let n = match first {
        "I" => 1,
        "II" => 2,
        "III" => 3,
        "IV" => 4,
        "V" => 5,
        "VI" => 6,
        "VII" => 7,
        "VIII" => 8,
        "IX" => 9,
        "X" => 10,
        "∞" => 11,
        _ => return None,
    };
    Some((n, first.len()))
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/saga_chapter.rs"]
mod tests;
