//! Generic `{costs}: effects` activated abilities (fallback after specific patterns).

use crate::compile::ability_word::split_ability_word;
use crate::compile::activation::parse_activate_only;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, ActivationCosts, Effect};

/// Parses a generic activated ability with typed costs and best-effort effects.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let (ability_name, body) = split_ability_word(stripped);
    let ability = parse_activated_line(body, ability_name)?;
    Some(PatternMatch::abilities("", vec![ability]))
}

/// Parse `{costs}: effects` into an [`Ability::ActivatedAbility`] (also used for grant quotes).
pub(crate) fn parse_activated_line(
    body: &str,
    ability_name: Option<String>,
) -> Option<Ability> {
    let colon = body.find(':')?;
    let before = body[..colon].trim();
    let after = body[colon + 1..].trim();
    if after.is_empty() || !looks_like_cost(before) {
        return None;
    }
    let costs = parse_costs(before)?;
    let (effect_text, timing) = split_timing(after);
    let effects = parse_effects(&effect_text);
    let activation = match timing {
        Some(t) => match parse_activate_only(&t) {
            Some(act) => Some(act),
            None => return Some(Ability::Unknown),
        },
        None => None,
    };
    Some(Ability::ActivatedAbility {
        name: ability_name,
        costs: Some(costs),
        effects: Some(effects),
        tags: None,
        limits: None,
        activation,
    })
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
        || lower.starts_with("pay ")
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
        if let Some(mana) = parse_add_mana_blob(&lower, text) {
            return vec![Effect::AddMana {
                mana,
                spend_only: None,
                cant_spend_to: None,
            }];
        }
    }
    crate::compile::parse_effect_text(text)
}

fn parse_add_mana_blob(lower: &str, text: &str) -> Option<String> {
    let rest = lower.strip_prefix("add ")?.trim().trim_end_matches('.');
    if rest.starts_with('{') {
        return Some(text["add ".len()..].trim().trim_end_matches('.').to_string());
    }
    if rest == "one mana of any color" || rest == "mana of any color" {
        return Some("any".into());
    }
    if rest == "two mana of any one color" {
        return Some("2 any_one".into());
    }
    if rest == "x mana of any one color" {
        return Some("X any_one".into());
    }
    if let Some(n_word) = rest.strip_suffix(" mana in any combination of colors") {
        let n = match n_word.trim() {
            "two" => 2,
            "three" => 3,
            "four" => 4,
            "five" => 5,
            other => other.parse().ok()?,
        };
        return Some(format!("any_combination_{n}"));
    }
    None
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/activated_generic.rs"]
mod tests;

