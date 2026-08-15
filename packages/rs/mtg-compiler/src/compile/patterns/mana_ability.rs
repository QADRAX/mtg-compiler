//! `{T}: Add {W}.` / paid tap / any-color / multi any-one mana.

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, ActivationCosts, Effect};

/// Parses a tap-for-mana activated ability (optional mana cost before tap).
pub fn try_parse(raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let (costs, mana, spend_only) = parse_add_mana(raw, stripped)?;
    Some(PatternMatch::abilities(
        "",
        vec![Ability::ActivatedAbility {
            name: None,
            costs: Some(costs),
            effects: Some(vec![Effect::AddMana { mana, spend_only }]),
            tags: None,
            limits: None,
            oracle_snippet: None,
            timing: None,
                    oracle_paragraph: None,
        }],
    ))
}

fn parse_activation_costs(before: &str) -> Option<ActivationCosts> {
    let mut mana_cost = None;
    let mut tap = None;
    for part in before.split(',').map(str::trim) {
        if part.eq_ignore_ascii_case("{T}") {
            tap = Some(true);
        } else if part.starts_with('{') && part.ends_with('}') {
            mana_cost = Some(part.to_string());
        } else {
            return None;
        }
    }
    if tap != Some(true) {
        return None;
    }
    Some(ActivationCosts {
        mana_cost,
        tap,
        extra: None,
    })
}

/// Extracts costs + mana after `Add `, including any-color variants.
fn parse_add_mana(
    raw: &str,
    stripped: &str,
) -> Option<(ActivationCosts, String, Option<String>)> {
    let lower = stripped.to_ascii_lowercase();
    let colon = lower.find(": add ")?;
    let before = stripped[..colon].trim();
    let costs = parse_activation_costs(before)?;

    let after_add_lower = &lower[colon + ": add ".len()..];
    let after_add_orig = &stripped[colon + ": add ".len()..];
    // `where X is …` is not modeled on AddMana yet — refuse so the paragraph
    // stays recoverable instead of emitting incomplete mana text.
    if after_add_lower.contains(", where ") || after_add_lower.contains(". where ") {
        return None;
    }
    let mana_end = after_add_lower
        .find(". spend ")
        .unwrap_or(after_add_lower.len());
    let mana_part_lower = after_add_lower[..mana_end].trim().trim_end_matches('.');
    let mana_part_orig = after_add_orig[..mana_end].trim().trim_end_matches('.');

    let mana = if mana_part_lower.starts_with('{') {
        mana_part_orig.to_string()
    } else if mana_part_lower == "one mana of any color" {
        "any".into()
    } else if mana_part_lower == "two mana of any one color" {
        "2 any_one".into()
    } else if mana_part_lower == "x mana of any one color" {
        "X any_one".into()
    } else {
        return None;
    };

    let spend_only = {
        let needle = "spend this mana only to ";
        raw.to_ascii_lowercase()
            .find(needle)
            .map(|i| {
                raw[i + needle.len()..]
                    .trim()
                    .trim_end_matches('.')
                    .to_string()
            })
            .or_else(|| {
                lower.find(needle).map(|i| {
                    stripped[i + needle.len()..]
                        .trim()
                        .trim_end_matches('.')
                        .to_string()
                })
            })
    };

    Some((costs, mana, spend_only))
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/mana_ability.rs"]
mod tests;

