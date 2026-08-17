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
    let (gender, _conflict) = crate::compile::gender::infer_grammatical_gender(
        card.oracle_text.as_deref().unwrap_or(""),
    );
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
        grammatical_gender: gender,
    }
}

/// Extracts payment methods (not keyword abilities) from Scryfall keywords.
pub fn payment_methods(card: &CardOracle) -> Vec<crate::ir::PaymentMethod> {
    card.keywords
        .iter()
        .filter_map(|k| {
            let slug = k
                .to_ascii_lowercase()
                .replace(' ', "_")
                .replace('-', "_");
            if crate::lexicon::is_payment_method(&slug) {
                Some(crate::ir::PaymentMethod::from_slug(&slug))
            } else {
                None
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
    let oracle_empty = card
        .oracle_text
        .as_deref()
        .map(|t| t.trim().is_empty())
        .unwrap_or(true);
    card.keywords
        .iter()
        .filter_map(|kw| {
            let slug = kw
                .to_ascii_lowercase()
                .replace(' ', "_")
                .replace('-', "_");
            if !is_stamped_keyword(&slug) {
                return None;
            }
            // Unit fixtures with no oracle — trust Scryfall keyword list order.
            if oracle_empty {
                return Some(Ability::keyword(slug));
            }
            // Printed keyword-only lines stamp KeywordAbility in oracle order
            // via the keyword_line pattern (avoids Flash/Flying order mismatches).
            if keyword_printed_as_line(card, kw) {
                return None;
            }
            None
        })
        .collect()
}

/// True when `kw` appears on a keyword-only oracle line (not only inside creates / chapters).
fn keyword_printed_as_line(card: &CardOracle, kw: &str) -> bool {
    let Some(text) = card.oracle_text.as_deref() else {
        // No oracle text to cross-check (unit fixtures) — trust Scryfall keywords.
        return true;
    };
    if text.trim().is_empty() {
        return true;
    }
    let needle = kw.to_ascii_lowercase();
    for para in text.split('\n') {
        let stripped = crate::compile::paragraph::strip_reminders(para);
        let line = if stripped.is_empty() {
            para.trim()
                .trim_start_matches('(')
                .trim_end_matches(')')
                .trim()
        } else {
            stripped.trim()
        };
        if line.is_empty() {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        let parts: Vec<_> = lower
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if parts.is_empty() {
            continue;
        }
        // Keyword lines are comma-separated short ability words (Flying, vigilance).
        if parts.iter().any(|p| p.len() > 40 || p.contains('—')) {
            continue;
        }
        if !parts.iter().all(|p| looks_like_keyword_token(p)) {
            continue;
        }
        if parts.iter().any(|p| {
            *p == needle
                || p.replace(' ', "_") == needle.replace(' ', "_")
                || p.starts_with(&format!("{needle} "))
                || p.starts_with(&format!("{} ", needle.replace('_', " ")))
        }) {
            return true;
        }
    }
    false
}

fn looks_like_keyword_token(p: &str) -> bool {
    if p.starts_with("ward ") || p.starts_with("ward{") {
        return true;
    }
    if p.starts_with("sneak {") || p.starts_with("sneak{") {
        return true;
    }
    crate::compile::keywords_702::is_keyword(&p.replace(' ', "_"))
        || matches!(
            p,
            "flying"
                | "first strike"
                | "double strike"
                | "deathtouch"
                | "defender"
                | "flash"
                | "haste"
                | "hexproof"
                | "indestructible"
                | "lifelink"
                | "menace"
                | "reach"
                | "trample"
                | "vigilance"
                | "ward"
                | "prowess"
        )
}

pub(crate) fn is_stamped_keyword(slug: &str) -> bool {
    // Valued cycling / ward / crew are KeywordAbility even when the bare name is
    // a non-ability keyword action elsewhere.
    if let Some((base, n)) = slug.rsplit_once('_') {
        if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
            return matches!(
                base,
                "ward"
                    | "crew"
                    | "cycling"
                    | "landcycling"
                    | "basic_landcycling"
                    | "typecycling"
            ) || (!is_non_ability_keyword(base)
                && crate::compile::keywords_702::is_keyword(base));
        }
    }
    if is_non_ability_keyword(slug) {
        return false;
    }
    // Scryfall lists bare `ward`; the cost lives in oracle text (Ward—… / Ward {2}).
    // Only valued `ward_N` is a spine KeywordAbility.
    if slug == "ward" || slug == "sneak" {
        return false;
    }
    crate::compile::keywords_702::is_keyword(slug)
}

/// Keywords / actions modeled elsewhere (costs, use lines, effects) — never spine abilities.
fn is_non_ability_keyword(slug: &str) -> bool {
    use crate::lexicon::CastModifierFamily;
    if crate::lexicon::family_of(slug).is_some_and(|f| {
        matches!(
            f,
            CastModifierFamily::PaymentMethod
                | CastModifierFamily::AdditionalCost
                | CastModifierFamily::AlternativeCost
        )
    }) {
        return true;
    }
    matches!(
        slug,
        "equip"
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
