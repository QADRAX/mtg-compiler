//! `Enchanted/Equipped creature gets/has/can't…` continuous grants.

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, EffectTo};

/// Parses Aura/Equipment continuous effects on the attached creature.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let trimmed = stripped.trim().trim_end_matches('.').trim();
    let lower = trimmed.to_ascii_lowercase();
    let (to, prefix_len) = if lower.starts_with("enchanted creature ") {
        (EffectTo::EnchantedCreature, "enchanted creature ".len())
    } else if lower.starts_with("equipped creature ") {
        (EffectTo::EquippedCreature, "equipped creature ".len())
    } else {
        return None;
    };
    let rest = trimmed[prefix_len..].trim();

    let effects = parse_grants(rest, to.clone()).unwrap_or_else(|| {
        crate::compile::parse_effect_text(stripped.trim().trim_end_matches('.'))
    });

    Some(PatternMatch::abilities(
        "",
        vec![Ability::StaticAbility {
            name: None,
            layer: None,
            condition: None,
            restrictions: vec![],
            effects,
            oracle_paragraph: None,
        }],
    ))
}

fn parse_grants(rest: &str, to: EffectTo) -> Option<Vec<Effect>> {
    let mut effects = Vec::new();
    let mut rem = rest.trim();
    let rem_lower = rem.to_ascii_lowercase();

    if rem_lower == "can't attack or block" {
        return Some(vec![Effect::CantAttackOrBlock { to }]);
    }
    if rem_lower == "can't attack" {
        return Some(crate::compile::parse_effect_text("can't attack"));
    }

    // `gets +N/+M` [and has …] / `gets +N/+M, has …`
    if let Some(after_lower) = rem_lower.strip_prefix("gets ") {
        let (power, toughness, next_lower) = parse_pt(after_lower)?;
        effects.push(Effect::ModifyPt {
            power,
            toughness,
            to: to.clone(),
        });
        let after_orig = &rem["gets ".len()..];
        let pt_len = after_lower.len() - next_lower.len();
        rem = after_orig[pt_len..].trim();
        rem = rem.trim_start_matches(',').trim();
        if let Some(r) = rem.strip_prefix("and ").or_else(|| rem.strip_prefix("And ")) {
            rem = r.trim();
        }
    }

    let rem_lower = rem.to_ascii_lowercase();
    // `has ward {2}` / `has first strike and vigilance, and is a legendary Soldier…`
    if let Some(after_lower) = rem_lower.strip_prefix("has ") {
        let after_orig = rem
            .get("has ".len()..)
            .unwrap_or(after_lower)
            .trim();
        let (kw_lower, type_clause) = split_has_tail(after_lower, after_orig);
        for kw in split_keywords(kw_lower) {
            effects.push(Effect::GrantKeyword {
                keyword: kw,
                to: to.clone(),
            });
        }
        if let Some(text) = type_clause {
            effects.push(Effect::Clause {
                verb: Some("is".into()),
                text,
            });
        }
        rem = "";
    }

    if effects.is_empty() {
        return None;
    }
    if !rem.is_empty() {
        effects.extend(crate::compile::parse_effect_text(rem));
    }
    Some(effects)
}

/// Splits `first strike and vigilance, and is a legendary Soldier…`.
fn split_has_tail<'a>(lower: &'a str, orig: &'a str) -> (&'a str, Option<String>) {
    for needle in [", and is ", " and is "] {
        if let Some(idx) = lower.find(needle) {
            let kw = lower[..idx].trim().trim_end_matches(',');
            let is_idx = needle.find("is ").unwrap_or(0);
            let clause_start = idx + is_idx;
            let clause = orig
                .get(clause_start..)
                .unwrap_or(&lower[clause_start..])
                .trim()
                .trim_end_matches('.')
                .to_string();
            return (kw, Some(clause));
        }
    }
    (lower.trim().trim_end_matches(','), None)
}

fn parse_pt(s: &str) -> Option<(i64, i64, &str)> {
    let s = s.trim();
    // +2/+0 or -4/-0
    let bytes = s.as_bytes();
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b'/' {
        return None;
    }
    i += 1;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let pt = &s[..i];
    let (p, t) = pt.split_once('/')?;
    let power: i64 = p.parse().ok()?;
    let toughness: i64 = t.parse().ok()?;
    Some((power, toughness, s[i..].trim()))
}

fn split_keywords(s: &str) -> Vec<String> {
    let s = s.trim().trim_end_matches('.').trim_end_matches(',');
    s.split(" and ")
        .map(|p| p.trim().trim_end_matches(','))
        .filter(|p| !p.is_empty())
        .map(normalize_kw)
        .collect()
}

fn normalize_kw(s: &str) -> String {
    let s = s.trim().trim_end_matches('.').to_ascii_lowercase();
    // ward {2} → ward_2
    if let Some(rest) = s.strip_prefix("ward ") {
        let cost = rest.trim().trim_matches(|c| c == '{' || c == '}');
        return format!("ward_{cost}");
    }
    s.replace(' ', "_")
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/aura_equip_grant.rs"]
mod tests;
