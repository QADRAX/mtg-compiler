//! Parse mana-spending restriction remainders.

use crate::ir::{Characteristics, ObjectFilter, ObjectKind, SpendRestriction};

/// Peel body after “to ” (the caller removes the spend marker).
pub fn parse_spend_restriction(rest: &str) -> SpendRestriction {
    let rest = rest.trim().trim_end_matches('.').trim();
    let lower = rest.to_ascii_lowercase();
    let parts = if lower.contains(" or to ") {
        split_arms(rest, &lower, " or to ")
    } else if lower.contains(" or ") {
        split_arms(rest, &lower, " or ")
    } else {
        vec![rest]
    };

    if parts.len() > 1 {
        SpendRestriction::Or(parts.into_iter().map(parse_arm).collect())
    } else {
        parse_arm(rest)
    }
}

fn split_arms<'a>(original: &'a str, lower: &str, separator: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut start = 0;
    while let Some(relative) = lower[start..].find(separator) {
        let end = start + relative;
        out.push(original[start..end].trim());
        start = end + separator.len();
    }
    out.push(original[start..].trim());
    out
}

fn parse_arm(original: &str) -> SpendRestriction {
    let arm = original.trim().trim_end_matches('.').trim();
    let lower = arm.to_ascii_lowercase();

    if lower == "activate equip abilities" {
        return SpendRestriction::ActivateAbility {
            source_filter: ObjectFilter::default(),
            keyword: Some("equip".into()),
        };
    }

    if let Some(filter) = lower
        .strip_prefix("activate an ability of a ")
        .and_then(|s| s.strip_suffix(" source"))
        .or_else(|| {
            lower
                .strip_prefix("activate abilities of ")
                .and_then(|s| s.strip_suffix(" sources"))
        })
    {
        if let Some(source_filter) = source_filter(filter) {
            return SpendRestriction::ActivateAbility {
                source_filter,
                keyword: None,
            };
        }
    }

    if let Some(filter) = cast_spell_filter(&lower) {
        if let Some(filter) = spell_filter(filter) {
            return SpendRestriction::CastSpell { filter };
        }
    }

    SpendRestriction::Unknown(arm.to_string())
}

fn cast_spell_filter(lower: &str) -> Option<&str> {
    let rest = lower.strip_prefix("cast ")?;
    let rest = rest
        .strip_prefix("an ")
        .or_else(|| rest.strip_prefix("a "))
        .unwrap_or(rest);
    rest.strip_suffix(" spells")
        .or_else(|| rest.strip_suffix(" spell"))
}

fn spell_filter(filter: &str) -> Option<ObjectFilter> {
    let mut characteristics = Characteristics::default();
    match filter {
        "nonartifact" => characteristics.not_types.push("artifact".into()),
        "artifact" => characteristics.types.push("artifact".into()),
        "hero" => characteristics.subtypes.push("Hero".into()),
        "villain" => characteristics.subtypes.push("Villain".into()),
        "equipment" => characteristics.subtypes.push("Equipment".into()),
        _ => return None,
    }
    Some(ObjectFilter {
        kind: ObjectKind::Spell,
        characteristics,
        ..Default::default()
    })
}

fn source_filter(filter: &str) -> Option<ObjectFilter> {
    let mut characteristics = Characteristics::default();
    match filter {
        "creature" => characteristics.types.push("creature".into()),
        "hero" => characteristics.subtypes.push("Hero".into()),
        "villain" => characteristics.subtypes.push("Villain".into()),
        _ => return None,
    }
    Some(ObjectFilter {
        kind: ObjectKind::Source,
        characteristics,
        ..Default::default()
    })
}

#[cfg(test)]
#[path = "../../tests_unit/compile/spend_restriction.rs"]
mod tests;
