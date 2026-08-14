//! Generic static continuous abilities (ability-word optional).

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, EffectTo};

/// Parses broad static/continuous paragraphs into a typed static frame.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let body = strip_ability_word(stripped);
    let lower = body.to_ascii_lowercase().trim_end_matches('.').to_string();
    if !looks_static(&lower) {
        return None;
    }
    let effects = parse_effects(body, &lower);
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

fn strip_ability_word(s: &str) -> &str {
    let Some((left, right)) = s.split_once('—') else {
        return s;
    };
    let l = left.trim();
    if l.contains(':') || l.len() > 48 {
        return s;
    }
    let lu = l.to_ascii_uppercase();
    if (!lu.is_empty() && lu.chars().all(|c| matches!(c, 'I' | 'V' | 'X'))) || l == "∞" {
        return s;
    }
    if l.to_ascii_lowercase().starts_with("choose ") {
        return s;
    }
    right.trim()
}

fn looks_static(lower: &str) -> bool {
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
        || lower.contains(" have ")
        || lower.contains(" has ")
        || lower.contains(" can't ")
        || lower.ends_with(" if able")
        || lower.starts_with("as an additional cost")
}

fn parse_effects(body: &str, lower: &str) -> Vec<Effect> {
    // Heroes/Creatures you control get +N/+M
    if let Some(rest) = lower
        .strip_prefix("heroes you control get ")
        .or_else(|| lower.strip_prefix("creatures you control get "))
        .or_else(|| lower.strip_prefix("villains you control get "))
    {
        if let Some((p, t)) = parse_pt_token(rest) {
            return vec![Effect::ModifyPt {
                power: p,
                toughness: t,
                to: EffectTo::Filter {
                    you_and_other: "controlled".into(),
                },
            }];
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
mod tests {
    use super::*;
    use crate::oracle::CardOracle;

    fn ctx() -> CardOracle {
        CardOracle {
            oracle_key: "Test".into(),
            name: "Test".into(),
            mana_cost: None,
            cmc: Some(1.0),
            type_line: Some("Creature".into()),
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
    fn parses_heroes_pump() {
        let card = ctx();
        let pctx = PatternCtx { card: &card };
        let text = "Heroes you control get +2/+2.";
        assert!(try_parse(text, text, &pctx).is_some());
    }
}
