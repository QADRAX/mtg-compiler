//! Generic `{costs}: effects` activated abilities (fallback after specific patterns).

use crate::compile::ability_word::split_ability_word;
use crate::compile::activation::parse_activate_only;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::compile::resolution::activated_resolution;
use crate::ir::{
    Ability, Characteristics, CondPred, Condition, CostAtom, CostCombo, CostReduction, Effect,
    NumPred, ObjectKind, ObjectMatch, Selection,
};

/// Parses a generic activated ability with typed costs and best-effort effects.
pub fn try_parse(_raw: &str, stripped: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let (ability_name, body) = split_ability_word(stripped);
    let ability = parse_activated_line_with_name(body, ability_name, Some(ctx.card.name.as_str()))?;
    Some(PatternMatch::abilities("", vec![ability]))
}

/// Parse `{costs}: effects` into an [`Ability::ActivatedAbility`] (also used for grant quotes).
pub(crate) fn parse_activated_line(body: &str, ability_name: Option<String>) -> Option<Ability> {
    parse_activated_line_with_name(body, ability_name, None)
}

fn parse_activated_line_with_name(
    body: &str,
    ability_name: Option<String>,
    card_name: Option<&str>,
) -> Option<Ability> {
    let colon = body.find(':')?;
    let before = body[..colon].trim();
    let after = body[colon + 1..].trim();
    if after.is_empty() || !looks_like_cost(before) {
        return None;
    }
    let costs = parse_costs(before)?;
    let (effect_text, timing) = split_timing(after);
    let (effect_text, activate_reduction) = split_activate_reduction(&effect_text);
    let mut effects = parse_effects(&effect_text);
    if let Some(name) = card_name {
        super::triggered_generic::fix_connive_source_name_refs(&mut effects, &effect_text, name);
    }
    super::triggered_generic::apply_empty_damage_dealer_source_refs(&mut effects);
    let activation = match timing {
        Some(t) => match parse_activate_only(&t) {
            Some(act) => Some(act),
            None => return Some(Ability::Unknown),
        },
        None => None,
    };
    let resolution = activated_resolution(Some(&costs), Some(&effects));
    Some(Ability::ActivatedAbility {
        name: ability_name,
        costs: Some(costs),
        effects: Some(effects),
        tags: None,
        limits: None,
        activation,
        activate_reduction,
        resolution,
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

pub(crate) fn parse_costs(before: &str) -> Option<CostCombo> {
    let parts: Vec<CostCombo> = before
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(parse_cost_part)
        .collect();
    if parts.is_empty() {
        None
    } else {
        Some(CostCombo::all(parts))
    }
}

fn parse_cost_part(part: &str) -> CostCombo {
    let part = part.trim();
    if part.eq_ignore_ascii_case("{T}") {
        return CostCombo::tap();
    }
    if is_mana_chunk(part) {
        return CostCombo::mana(part);
    }
    if let Some(or_combo) = parse_cost_or(part) {
        return or_combo;
    }
    CostCombo::atom(parse_cost_atom(part))
}

fn parse_cost_or(part: &str) -> Option<CostCombo> {
    let lower = part.to_ascii_lowercase();
    let idx = lower.find(" or ")?;
    let left = part[..idx].trim();
    let right = part[idx + 4..].trim();
    if looks_like_cost_action(left) && looks_like_cost_action(right) {
        Some(CostCombo::or(vec![
            parse_cost_part(left),
            parse_cost_part(right),
        ]))
    } else {
        None
    }
}

fn looks_like_cost_action(s: &str) -> bool {
    let l = s.trim().to_ascii_lowercase();
    l.eq_ignore_ascii_case("{t}")
        || is_mana_chunk(s.trim())
        || l.starts_with("sacrifice ")
        || l.starts_with("discard ")
        || l.starts_with("pay ")
        || l.starts_with("exile ")
}

fn parse_cost_atom(part: &str) -> CostAtom {
    let l = part.trim().to_ascii_lowercase();
    if let Some(rest) = l.strip_prefix("pay ") {
        if let Some(n) = rest.strip_suffix(" life") {
            if let Ok(amount) = n.trim().parse::<i64>() {
                return CostAtom::PayLife { amount };
            }
        }
        let mana = part.trim().get(4..).unwrap_or(rest).trim();
        if is_mana_chunk(mana) {
            return CostAtom::Mana {
                cost: mana.to_string(),
            };
        }
    }
    if let Some(rest) = strip_prefix_ci(part, "discard ") {
        return match parse_cost_filter(rest) {
            Some(filter) => CostAtom::Discard { filter },
            None => CostAtom::Unknown,
        };
    }
    if let Some(rest) = strip_prefix_ci(part, "sacrifice ") {
        if let Some(filter) = parse_sacrifice_this(rest) {
            return CostAtom::Sacrifice { filter };
        }
        return match parse_cost_filter(rest) {
            Some(filter) => CostAtom::Sacrifice { filter },
            None => CostAtom::Unknown,
        };
    }
    if let Some(rest) = strip_prefix_ci(part, "exile ") {
        return match parse_cost_filter(rest) {
            Some(filter) => CostAtom::Exile { filter },
            None => CostAtom::Unknown,
        };
    }
    CostAtom::Unknown
}

fn parse_sacrifice_this(rest: &str) -> Option<ObjectMatch> {
    let lower = rest.trim().to_ascii_lowercase();
    let noun = lower.strip_prefix("this ")?.trim();
    match noun {
        "land" | "creature" | "artifact" | "enchantment" | "permanent" | "equipment" => {
            Some(ObjectMatch {
                kind: ObjectKind::Source,
                ..ObjectMatch::default()
            })
        }
        _ => None,
    }
}

fn parse_cost_filter(np: &str) -> Option<crate::ir::ObjectFilter> {
    let f = crate::np::parse(np);
    if f.is_empty_match() {
        None
    } else {
        Some(f)
    }
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    if s.len() < prefix.len() {
        return None;
    }
    if s.get(..prefix.len())
        .is_some_and(|h| h.eq_ignore_ascii_case(prefix))
    {
        Some(s[prefix.len()..].trim())
    } else {
        None
    }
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
    (after.trim().trim_end_matches('.').to_string(), None)
}

fn split_activate_reduction(text: &str) -> (String, Option<CostReduction>) {
    let lower = text.to_ascii_lowercase();
    let needle = "this ability costs ";
    let Some(idx) = lower.find(needle) else {
        return (text.to_string(), None);
    };
    if idx > 0 && !text[..idx].trim_end().ends_with('.') {
        return (text.to_string(), None);
    }
    let effect = text[..idx].trim().trim_end_matches('.').to_string();
    let suffix = text[idx..].trim().trim_end_matches('.');
    match parse_activate_reduction_suffix(suffix) {
        Some(red) => (effect, Some(red)),
        None => (text.to_string(), None),
    }
}

fn parse_activate_reduction_suffix(suffix: &str) -> Option<CostReduction> {
    let lower = suffix.to_ascii_lowercase();
    let rest = lower.strip_prefix("this ability costs ")?;
    let amount_end = rest.find(" less to activate")?;
    let amount = suffix["this ability costs ".len().."this ability costs ".len() + amount_end]
        .trim()
        .to_string();
    if !amount.starts_with('{') {
        return None;
    }
    let condition = if let Some(cond_start) = lower.find(" less to activate if ") {
        let start = cond_start + " less to activate if ".len();
        Some(parse_activate_reduction_condition(suffix[start..].trim()))
    } else if lower.ends_with(" less to activate") {
        None
    } else {
        return None;
    };
    Some(CostReduction { amount, condition })
}

fn parse_activate_reduction_condition(text: &str) -> Condition {
    let lower = text.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("it targets a creature with power ") {
        if let Some(n_str) = rest.strip_suffix(" or less") {
            if let Ok(n) = n_str.trim().parse::<i64>() {
                return Condition::atom(CondPred::Targets {
                    filter: ObjectMatch {
                        characteristics: Characteristics {
                            types: vec!["creature".into()],
                            power: Some(NumPred::Lte { n }),
                            ..Default::default()
                        },
                        selection: Selection {
                            targeted: true,
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                });
            }
        }
    }
    Condition::Unknown
}

fn strip_trailing_reminder(text: &str) -> &str {
    let t = text.trim().trim_end_matches('.').trim();
    if !t.ends_with(')') {
        return t;
    }
    let Some(start) = t.rfind('(') else {
        return t;
    };
    t[..start].trim().trim_end_matches('.').trim()
}

fn parse_effects(text: &str) -> Vec<Effect> {
    let text = strip_trailing_reminder(text);
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("add ") && (lower.contains("mana") || lower.starts_with("add {")) {
        if let Some(mana) = parse_add_mana_blob(&lower, text) {
            return vec![Effect::AddMana {
                mana,
                x: None,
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
        return Some(
            text["add ".len()..]
                .trim()
                .trim_end_matches('.')
                .to_string(),
        );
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

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/copy_ability.rs"]
mod copy_ability_tests;
