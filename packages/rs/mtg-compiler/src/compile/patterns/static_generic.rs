//! Generic static continuous abilities (ability-word optional).

use crate::compile::ability_word::split_ability_word;
use crate::np;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, EffectTo, Restriction};

/// Parses broad static/continuous paragraphs into a typed static frame.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let (ability_name, body) = split_ability_word(stripped);
    let lower = body.to_ascii_lowercase().trim_end_matches('.').to_string();
    if !looks_static(&lower) {
        return None;
    }
    if let Some(ability) = try_must_attack(body, &lower, ability_name.clone()) {
        return Some(PatternMatch::abilities("", vec![ability]));
    }
    let effects = parse_effects(body, &lower);
    Some(PatternMatch::abilities(
        "",
        vec![Ability::StaticAbility {
            name: ability_name,
            layer: None,
            condition: None,
            restrictions: vec![],
            effects,
            resolution: crate::ir::ResolutionKind::StaticContinuous,
        }],
    ))
}

fn try_must_attack(body: &str, lower: &str, name: Option<String>) -> Option<Ability> {
    let subj_l = lower.strip_suffix(" attacks each combat if able")?;
    let subj_l = subj_l.trim();
    if subj_l.is_empty() {
        return None;
    }
    let subj = body
        .get(..subj_l.chars().count())
        .unwrap_or(subj_l)
        .trim()
        .trim_end_matches('.')
        .to_string();
    // Named must-attack lines are restriction-only; subject comes from card name on emit.
    let _ = subj;
    Some(Ability::StaticAbility {
        name,
        layer: None,
        condition: None,
        restrictions: vec![Restriction::MustAttack],
        effects: vec![],
        resolution: crate::ir::ResolutionKind::StaticContinuous,
    })
}

fn looks_static(lower: &str) -> bool {
    // One-shot spell pumps belong to spell.generic, not continuous statics.
    if lower.starts_with("target ") || lower.starts_with("another target ") {
        return false;
    }
    lower.starts_with("creatures ")
        || lower.starts_with("heroes ")
        || lower.starts_with("villains ")
        || lower.starts_with("artifact spells ")
        || lower.starts_with("instant ")
        || lower.starts_with("sorcery ")
        || lower.starts_with("this creature ")
        || lower.starts_with("this permanent ")
        || lower.starts_with("this artifact ")
        || lower.starts_with("this enchantment ")
        || lower.starts_with("this land ")
        || lower.starts_with("this vehicle ")
        || lower.starts_with("attacking ")
        || lower.starts_with("each ")
        || lower.starts_with("you may ")
        || lower.starts_with("your opponents ")
        || lower.starts_with("double all damage")
        || lower.starts_with("if ")
        || lower.contains(" get +")
        || lower.contains(" gets +")
        || lower.contains(" get -")
        || lower.contains(" gets -")
        || lower.contains(" have ")
        || lower.contains(" has ")
        || lower.contains(" can't ")
        || lower.contains(" cost ")
        || lower.ends_with(" if able")
        || lower.starts_with("as an additional cost")
}

fn parse_effects(body: &str, lower: &str) -> Vec<Effect> {
    // Heroes/Creatures you control get +N/+M
    for prefix in [
        "heroes you control get ",
        "creatures you control get ",
        "villains you control get ",
        "other merfolk you control get ",
        "creatures your opponents control get ",
    ] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            if let Some((p, t)) = parse_pt_token(rest) {
                let subject_len = prefix.len() - " get ".len();
                let subject = body
                    .get(..subject_len)
                    .unwrap_or(&prefix[..subject_len])
                    .trim()
                    .to_string();
                return vec![Effect::ModifyPt {
                    power: p,
                    toughness: t,
                    to: EffectTo::Filter {
                        filter: np::parse(&subject),
                    },
                }];
            }
        }
    }
    crate::compile::parse_effect_text(body)
}

fn parse_pt_token(s: &str) -> Option<(i64, i64)> {
    let tok = s.split_whitespace().next()?.trim_end_matches('.');
    let (a, b) = tok.split_once('/')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/static_generic.rs"]
mod tests;
