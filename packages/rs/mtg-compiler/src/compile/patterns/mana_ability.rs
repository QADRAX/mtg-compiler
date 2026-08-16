//! `{T}: Add {W}.` / paid tap / any-color / multi any-one mana.

use crate::compile::activation::parse_activate_only;
use crate::compile::patterns::{parse_costs, PatternCtx, PatternMatch};
use crate::ir::{Ability, CostCombo, Effect, SpendRestriction};

/// Parses a tap-for-mana activated ability (optional mana cost before tap).
pub fn try_parse(raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let (costs, mana, spend_only, cant_spend_to, timing) = parse_add_mana(raw, stripped)?;
    let activation = match timing {
        Some(t) => match parse_activate_only(&t) {
            Some(act) => Some(act),
            None => {
                return Some(PatternMatch::abilities("", vec![Ability::Unknown]));
            }
        },
        None => None,
    };
    Some(PatternMatch::abilities(
        "",
        vec![Ability::ActivatedAbility {
            name: None,
            costs: Some(costs),
            effects: Some(vec![Effect::AddMana {
                mana,
                spend_only,
                cant_spend_to,
            }]),
            tags: None,
            limits: None,
            activation,
        }],
    ))
}

fn parse_activation_costs(before: &str) -> Option<CostCombo> {
    let costs = parse_costs(before)?;
    if !cost_combo_is_mana_and_or_tap(&costs) {
        return None;
    }
    if !cost_combo_has_tap(&costs) {
        return None;
    }
    Some(costs)
}

fn cost_combo_has_tap(c: &CostCombo) -> bool {
    match c {
        CostCombo::Atom {
            atom: crate::ir::CostAtom::Tap,
        } => true,
        CostCombo::All { parts } | CostCombo::Or { parts } => parts.iter().any(cost_combo_has_tap),
        _ => false,
    }
}

fn cost_combo_is_mana_and_or_tap(c: &CostCombo) -> bool {
    match c {
        CostCombo::Atom {
            atom: crate::ir::CostAtom::Mana { .. } | crate::ir::CostAtom::Tap,
        } => true,
        CostCombo::All { parts } => parts.iter().all(cost_combo_is_mana_and_or_tap),
        CostCombo::Or { .. } | CostCombo::Atom { .. } => false,
    }
}

/// Extracts costs + mana after `Add `, including spend / activate-only clauses.
fn parse_add_mana(
    raw: &str,
    stripped: &str,
) -> Option<(
    CostCombo,
    String,
    Option<SpendRestriction>,
    Option<SpendRestriction>,
    Option<String>,
)> {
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

    let (body_orig, body_lower, timing) = split_activate_only(after_add_orig, after_add_lower);

    let (mana_orig, spend_only, cant_spend_to) =
        split_mana_spend(raw, stripped, body_orig, body_lower)?;

    let mana_lower = mana_orig.to_ascii_lowercase();
    // Refuse leftover sentence pollution in the mana blob.
    if mana_lower.contains(". ") || mana_lower.contains("activate ") {
        return None;
    }

    let mana = if mana_lower.starts_with('{') {
        mana_orig
    } else if mana_lower == "one mana of any color" {
        "any".into()
    } else if mana_lower == "two mana of any one color" {
        "2 any_one".into()
    } else if mana_lower == "x mana of any one color" {
        "X any_one".into()
    } else {
        return None;
    };

    let spend_only = spend_only
        .map(|s| crate::compile::spend_restriction::parse_spend_restriction(&s));
    let cant_spend_to = cant_spend_to
        .map(|s| crate::compile::spend_restriction::parse_spend_restriction(&s));

    Some((costs, mana, spend_only, cant_spend_to, timing))
}

fn split_activate_only<'a>(
    orig: &'a str,
    lower: &'a str,
) -> (&'a str, &'a str, Option<String>) {
    if let Some(idx) = lower.find(". activate only") {
        let body = orig[..idx].trim().trim_end_matches('.');
        let timing = orig[idx + 2..].trim().trim_end_matches('.').to_string();
        let body_lower = lower[..idx].trim().trim_end_matches('.');
        return (body, body_lower, Some(timing));
    }
    (
        orig.trim().trim_end_matches('.'),
        lower.trim().trim_end_matches('.'),
        None,
    )
}

fn split_mana_spend(
    raw: &str,
    stripped: &str,
    body_orig: &str,
    body_lower: &str,
) -> Option<(String, Option<String>, Option<String>)> {
    const SPEND: &str = "spend this mana only to ";
    const CANT: &str = "this mana can't be spent to ";

    if let Some(idx) = body_lower.find(". spend this mana only to ") {
        let mana = body_orig[..idx].trim().trim_end_matches('.').to_string();
        let spend = extract_after_marker(raw, stripped, SPEND)?;
        return Some((mana, Some(spend), None));
    }
    if let Some(idx) = body_lower.find(" spend this mana only to ") {
        let mana = body_orig[..idx].trim().trim_end_matches('.').to_string();
        let spend = extract_after_marker(raw, stripped, SPEND)?;
        return Some((mana, Some(spend), None));
    }
    if let Some(idx) = body_lower.find(". this mana can't be spent to ") {
        let mana = body_orig[..idx].trim().trim_end_matches('.').to_string();
        let cant = extract_after_marker(raw, stripped, CANT)?;
        return Some((mana, None, Some(cant)));
    }
    if let Some(idx) = body_lower.find(" this mana can't be spent to ") {
        let mana = body_orig[..idx].trim().trim_end_matches('.').to_string();
        let cant = extract_after_marker(raw, stripped, CANT)?;
        return Some((mana, None, Some(cant)));
    }
    Some((
        body_orig.trim().trim_end_matches('.').to_string(),
        None,
        None,
    ))
}

fn extract_after_marker(raw: &str, stripped: &str, needle: &str) -> Option<String> {
    raw.to_ascii_lowercase()
        .find(needle)
        .map(|i| {
            raw[i + needle.len()..]
                .trim()
                .trim_end_matches('.')
                .to_string()
        })
        .or_else(|| {
            stripped.to_ascii_lowercase().find(needle).map(|i| {
                stripped[i + needle.len()..]
                    .trim()
                    .trim_end_matches('.')
                    .to_string()
            })
        })
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/mana_ability.rs"]
mod tests;
