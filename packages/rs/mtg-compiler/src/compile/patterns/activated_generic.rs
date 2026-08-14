//! Generic `{costs}: effects` activated abilities (fallback after specific patterns).

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, ActivationCosts, Effect};

/// Parses a generic activated ability with typed costs and best-effort effects.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let colon = stripped.find(':')?;
    let before = stripped[..colon].trim();
    let after = stripped[colon + 1..].trim();
    if after.is_empty() || !looks_like_cost(before) {
        return None;
    }
    let costs = parse_costs(before)?;
    let (effect_text, timing) = split_timing(after);
    let effects = parse_effects(&effect_text);
    Some(PatternMatch::abilities(
        "",
        vec![Ability::ActivatedAbility {
            costs: Some(costs),
            effects: Some(effects),
            tags: None,
            limits: None,
            oracle_snippet: None,
            timing,
                    oracle_paragraph: None,
        }],
    ))
}

fn looks_like_cost(before: &str) -> bool {
    let lower = before.to_ascii_lowercase();
    if lower.starts_with("when ")
        || lower.starts_with("whenever ")
        || lower.starts_with("at the ")
        || lower.starts_with("as long as ")
        || lower.starts_with("this spell ")
        || lower.starts_with("enchant ")
        || lower.starts_with("equip ")
        || lower.starts_with("flashback ")
        || lower.starts_with("teamwork ")
        || lower.starts_with("choose ")
        || lower.starts_with("landfall")
        || lower.starts_with("power-up")
        || lower.starts_with("power up")
    {
        return false;
    }
    before.contains('{')
        || lower.contains("{t}")
        || lower.starts_with("discard ")
        || lower.starts_with("sacrifice ")
}

fn is_mana_chunk(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() || !s.starts_with('{') {
        return false;
    }
    let mut rest = s;
    while !rest.is_empty() {
        if !rest.starts_with('{') {
            return false;
        }
        let Some(end) = rest.find('}') else {
            return false;
        };
        rest = &rest[end + 1..];
    }
    true
}

fn parse_costs(before: &str) -> Option<ActivationCosts> {
    let mut mana_cost = None;
    let mut tap = None;
    let mut extra = Vec::new();
    for part in before.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        if part.eq_ignore_ascii_case("{T}") {
            tap = Some(true);
        } else if is_mana_chunk(part) {
            mana_cost = Some(match mana_cost {
                Some(m) => format!("{m}{part}"),
                None => part.to_string(),
            });
        } else {
            extra.push(part.to_string());
        }
    }
    if mana_cost.is_none() && tap.is_none() && extra.is_empty() {
        return None;
    }
    Some(ActivationCosts {
        mana_cost,
        tap,
        extra: if extra.is_empty() { None } else { Some(extra) },
    })
}

fn split_timing(after: &str) -> (String, Option<String>) {
    let lower = after.to_ascii_lowercase();
    if let Some(idx) = lower.find(". activate only") {
        let effect = after[..idx].trim().trim_end_matches('.').to_string();
        let timing = after[idx + 2..].trim().trim_end_matches('.').to_string();
        return (effect, Some(timing));
    }
    if let Some(idx) = lower.find(" activate only") {
        let effect = after[..idx].trim().trim_end_matches('.').to_string();
        let timing = after[idx + 1..].trim().trim_end_matches('.').to_string();
        return (effect, Some(timing));
    }
    (
        after.trim().trim_end_matches('.').to_string(),
        None,
    )
}

fn parse_effects(text: &str) -> Vec<Effect> {
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("add ") && (lower.contains("mana") || lower.starts_with("add {")) {
        return vec![Effect::AddMana {
            mana: text.to_string(),
            spend_only: None,
        }];
    }
    crate::compile::parse_effect_text(text)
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
            cmc: Some(0.0),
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
    fn parses_draw_with_extra_cost() {
        let card = ctx();
        let pctx = PatternCtx { card: &card };
        let text = "{2}{B}, Sacrifice an artifact or creature: Draw a card.";
        let m = try_parse(text, text, &pctx).unwrap();
        match &m.abilities[0] {
            Ability::ActivatedAbility {
                costs: Some(c),
                effects: Some(fx),
                ..
            } => {
                assert_eq!(c.mana_cost.as_deref(), Some("{2}{B}"));
                assert_eq!(
                    c.extra.as_ref().unwrap()[0],
                    "Sacrifice an artifact or creature"
                );
                assert!(matches!(fx[0], Effect::DrawCards { amount: 1 }));
            }
            _ => panic!("expected activated"),
        }
    }

    #[test]
    fn rejects_trigger() {
        let card = ctx();
        let pctx = PatternCtx { card: &card };
        assert!(try_parse(
            "When this creature enters, draw a card.",
            "When this creature enters, draw a card.",
            &pctx
        )
        .is_none());
    }
}
