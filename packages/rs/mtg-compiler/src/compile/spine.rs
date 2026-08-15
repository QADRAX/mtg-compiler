//! Play-line spine from type line / layout (cast vs play_land).
//!
//! All functions here are pure: `&CardOracle` / `&TypeParts` in → typed IR out.

use crate::ir::{Ability, AsPermanent, AsSpell, Costs, ObjectState, PlayLine, Speed};
use crate::oracle::CardOracle;

/// Parsed type line tokens (supertypes / card types / subtypes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeParts {
    pub supertypes: Vec<String>,
    pub types: Vec<String>,
    pub subtypes: Vec<String>,
}

/// Splits a type line on an em dash into super/types and subtypes (CR 205).
pub fn parse_type_line(type_line: &str) -> TypeParts {
    let (main, sub) = match type_line.split_once('—') {
        Some((a, b)) => (a.trim(), b.trim()),
        None => (type_line.trim(), ""),
    };
    let mut supertypes = Vec::new();
    let mut types = Vec::new();
    const SUPERS: &[&str] = &["Basic", "Legendary", "Snow", "World", "Ongoing"];
    for token in main.split_whitespace() {
        if SUPERS.iter().any(|s| s.eq_ignore_ascii_case(token)) {
            supertypes.push(token.to_string());
        } else {
            types.push(token.to_ascii_lowercase());
        }
    }
    let subtypes = if sub.is_empty() {
        vec![]
    } else {
        sub.split_whitespace().map(|s| s.to_string()).collect()
    };
    TypeParts {
        supertypes,
        types,
        subtypes,
    }
}

/// Returns true when the type line includes Land (CR 305).
pub fn is_land(parts: &TypeParts) -> bool {
    parts.types.iter().any(|t| t == "land")
}

/// Returns true for instant or sorcery (spell object, not permanent).
pub fn is_instant_or_sorcery(parts: &TypeParts) -> bool {
    parts
        .types
        .iter()
        .any(|t| t == "instant" || t == "sorcery")
}

/// Builds `ObjectState` from oracle + parsed type line.
pub fn build_state(card: &CardOracle, parts: &TypeParts) -> ObjectState {
    ObjectState {
        name: card.name.clone(),
        supertypes: parts.supertypes.clone(),
        types: parts.types.clone(),
        subtypes: parts.subtypes.clone(),
        power: card.power.clone(),
        toughness: card.toughness.clone(),
        loyalty: card.loyalty.clone(),
        defense: card.defense.clone(),
        colors: card.colors.clone(),
        keywords: card.keywords.clone(),
    }
}

/// Extracts convoke/delve/improvise as payment methods (not keyword abilities).
pub fn payment_methods(card: &CardOracle) -> Vec<String> {
    card.keywords
        .iter()
        .filter_map(|k| {
            let l = k.to_ascii_lowercase();
            match l.as_str() {
                "convoke" => Some("convoke".into()),
                "delve" => Some("delve".into()),
                "improvise" => Some("improvise".into()),
                _ => None,
            }
        })
        .collect()
}

/// Base cast costs from mana cost / CMC / payment methods.
pub fn base_costs(card: &CardOracle) -> Costs {
    Costs::from_card(
        card.mana_cost.clone(),
        card.cmc.unwrap_or(0.0),
        payment_methods(card),
    )
}

/// Keyword abilities from `card.keywords`, excluding payment/keyword actions.
///
/// Only CR 702 (and valued forms like `ward_2`) are stamped. Ability words and
/// keyword actions listed by Scryfall are skipped so they can live as `name` /
/// effect text instead of `unknown_keyword` leftovers.
pub fn keyword_abilities(card: &CardOracle) -> Vec<Ability> {
    card.keywords
        .iter()
        .filter_map(|kw| {
            let slug = kw
                .to_ascii_lowercase()
                .replace(' ', "_")
                .replace('-', "_");
            if is_stamped_keyword(&slug) {
                Some(Ability::keyword(slug))
            } else {
                None
            }
        })
        .collect()
}

fn is_stamped_keyword(slug: &str) -> bool {
    if is_non_ability_keyword(slug) {
        return false;
    }
    // Scryfall lists bare `ward`; the cost lives in oracle text (Ward—… / Ward {2}).
    // Only valued `ward_N` is a spine KeywordAbility.
    if slug == "ward" {
        return false;
    }
    if crate::compile::keywords_702::is_keyword(slug) {
        return true;
    }
    if let Some((base, n)) = slug.rsplit_once('_') {
        return !n.is_empty()
            && n.chars().all(|c| c.is_ascii_digit())
            && !is_non_ability_keyword(base)
            && crate::compile::keywords_702::is_keyword(base);
    }
    false
}

/// Keywords / actions modeled elsewhere (costs, use lines, effects) — never spine abilities.
fn is_non_ability_keyword(slug: &str) -> bool {
    matches!(
        slug,
        "convoke"
            | "delve"
            | "improvise"
            | "flashback"
            | "equip"
            | "enchant"
            | "crew"
            | "scry"
            | "landfall"
            | "cycling"
            | "landcycling"
            | "basic_landcycling"
            | "typecycling"
            | "connive"
            | "surveil"
            | "radar_sense"
            | "mill"
            | "fight"
            | "investigate"
            | "treasure"
            | "food"
            | "teamwork"
            | "power_up"
    )
}

/// Instant if type line contains Instant; otherwise sorcery-speed default.
pub fn speed_for(parts: &TypeParts) -> Speed {
    if parts.types.iter().any(|t| t == "instant") {
        Speed::Instant
    } else {
        Speed::Sorcery
    }
}

/// Builds a `play_land` play line (CR 305 / 305.9).
pub fn empty_play_land(
    card: &CardOracle,
    parts: &TypeParts,
    abilities: Vec<Ability>,
    face_index: Option<usize>,
) -> PlayLine {
    PlayLine::play_land(
        Costs::land_play(card.cmc.unwrap_or(0.0)),
        AsPermanent::new(build_state(card, parts), abilities),
        face_index,
    )
}

/// Builds a `cast` play line as permanent or spell depending on type line.
pub fn empty_cast(
    card: &CardOracle,
    parts: &TypeParts,
    abilities: Vec<Ability>,
    costs: Costs,
    face_index: Option<usize>,
) -> PlayLine {
    let speed = speed_for(parts);
    let state = build_state(card, parts);
    if is_instant_or_sorcery(parts) {
        PlayLine::cast_spell(
            card.mana_cost.clone(),
            costs,
            speed,
            AsSpell::new(state, abilities),
            face_index,
        )
    } else {
        PlayLine::cast_permanent(
            card.mana_cost.clone(),
            costs,
            speed,
            AsPermanent::new(state, abilities),
            face_index,
        )
    }
}

#[cfg(test)]
#[path = "../../tests_unit/compile/spine_keywords.rs"]
mod spine_keywords_tests;
