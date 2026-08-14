//! `Enchanted/Equipped creature gets/has/can't…` continuous grants.

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, EffectTo};

/// Parses Aura/Equipment continuous effects on the attached creature.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    let trimmed = lower.trim_end_matches('.').trim();
    let (to, rest) = if let Some(r) = trimmed.strip_prefix("enchanted creature ") {
        (EffectTo::EnchantedCreature, r.trim())
    } else if let Some(r) = trimmed.strip_prefix("equipped creature ") {
        (EffectTo::EquippedCreature, r.trim())
    } else {
        return None;
    };

    let effects = parse_grants(rest, to.clone()).unwrap_or_else(|| {
        crate::compile::parse_effect_text(stripped.trim().trim_end_matches('.'))
    });

    Some(PatternMatch::abilities(
        "",
        vec![Ability::StaticAbility {
            layer: None,
            condition: None,
            effects,
                    oracle_paragraph: None,
        }],
    ))
}

fn parse_grants(rest: &str, to: EffectTo) -> Option<Vec<Effect>> {
    let mut effects = Vec::new();
    let mut rem = rest.trim();

    if rem == "can't attack or block" {
        return Some(vec![Effect::CantAttackOrBlock { to }]);
    }
    if rem == "can't attack" {
        return Some(crate::compile::parse_effect_text("can't attack"));
    }

    // `gets +N/+M` [and has …] / `gets +N/+M, has …`
    if let Some(after) = rem.strip_prefix("gets ") {
        let (power, toughness, next) = parse_pt(after)?;
        effects.push(Effect::ModifyPt {
            power,
            toughness,
            to: to.clone(),
        });
        rem = next.trim().trim_start_matches(',').trim();
        rem = rem.strip_prefix("and ").unwrap_or(rem).trim();
    }

    // `has ward {2}` / `has first strike and trample` / `has flying and ward {1}`
    if let Some(after) = rem.strip_prefix("has ") {
        for kw in split_keywords(after) {
            effects.push(Effect::GrantKeyword {
                keyword: kw,
                to: to.clone(),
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
    let s = s.trim().trim_end_matches('.');
    s.split(" and ")
        .map(|p| p.trim())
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
mod tests {
    use super::*;
    use crate::oracle::CardOracle;

    fn ctx() -> CardOracle {
        CardOracle {
            oracle_key: "Bonesplitter".into(),
            name: "Bonesplitter".into(),
            mana_cost: None,
            cmc: Some(1.0),
            type_line: Some("Artifact — Equipment".into()),
            oracle_text: None,
            colors: None,
            color_identity: vec![],
            keywords: vec![],
            power: None,
            toughness: None,
            loyalty: None,
            defense: None,
            layout: "normal".into(),
            faces: None,
        }
    }

    #[test]
    fn parses_equipped_pump() {
        let card = ctx();
        let pctx = PatternCtx { card: &card };
        let m = try_parse(
            "Equipped creature gets +2/+0.",
            "Equipped creature gets +2/+0.",
            &pctx,
        )
        .unwrap();
        match &m.abilities[0] {
            Ability::StaticAbility { effects, .. } => {
                assert!(matches!(
                    &effects[0],
                    Effect::ModifyPt {
                        power: 2,
                        toughness: 0,
                        to: EffectTo::EquippedCreature
                    }
                ));
            }
            _ => panic!("expected static"),
        }
    }

    #[test]
    fn parses_pacifism() {
        let card = ctx();
        let pctx = PatternCtx { card: &card };
        let m = try_parse(
            "Enchanted creature can't attack or block.",
            "Enchanted creature can't attack or block.",
            &pctx,
        )
        .unwrap();
        assert_eq!(m.abilities.len(), 1);
    }
}
