//! Pattern registry: ordered try_parse → typed Ability / UseLine / CostPatch.

mod activated_generic;
pub(crate) use activated_generic::{parse_activated_line, parse_costs};
mod additional_cost;
mod aura_equip_grant;
mod begin_combat;
mod cast_targets;
mod connive;
mod cost_reduction;
mod crew;
mod damage_any_target;
mod draw_card;
mod draw_second;
mod enchant_equip;
mod enters_tapped;
mod enters_with_counters;
mod equipment_etb_attach;
mod etb_gain_life;
mod flashback;
mod landcycling;
mod landfall;
mod look_at_top;
mod mana_ability;
mod modal_teamwork;
mod opponents_cant_cast;
mod plan_threshold;
mod power_up;
mod replacement_counters;
mod saga_chapter;
mod scry;
mod spell_generic;
mod static_as_long_as;
mod static_generic;
mod static_grant;
mod surveil;
mod transform_self;
mod triggered_generic;
pub(crate) use triggered_generic::parse_trigger_np;
mod wrap_unmatched;

use crate::compile::paragraph::strip_reminders;
use crate::ir::{Ability, CostPatch, Diagnostic, UseLine};
use crate::oracle::CardOracle;

/// Context passed to pure pattern parsers (borrowed card only).
pub struct PatternCtx<'a> {
    pub card: &'a CardOracle,
}

/// Result of a successful pattern match (pure data).
#[derive(Debug, Clone, PartialEq)]
pub struct PatternMatch {
    pub pattern_id: &'static str,
    pub abilities: Vec<Ability>,
    pub use_lines: Vec<UseLine>,
    pub cost_patch: Option<CostPatch>,
}

impl PatternMatch {
    /// Ability-only match with a stable pattern id.
    pub fn abilities(pattern_id: &'static str, abilities: Vec<Ability>) -> Self {
        Self {
            pattern_id,
            abilities,
            use_lines: vec![],
            cost_patch: None,
        }
    }

    /// Empty match (e.g. keyword line already covered by spine).
    pub fn empty(pattern_id: &'static str) -> Self {
        Self::abilities(pattern_id, vec![])
    }
}

type TryFn = fn(&str, &str, &PatternCtx<'_>) -> Option<PatternMatch>;

/// Ordered registry: specific patterns before generic ones.
const PATTERNS: &[(&str, TryFn)] = &[
    ("ability.mana_tap", mana_ability::try_parse),
    ("ability.enters_tapped", enters_tapped::try_parse),
    ("trigger.etb_gain_life", etb_gain_life::try_parse),
    ("trigger.etb_surveil", surveil::try_parse),
    ("trigger.etb_connive", connive::try_parse),
    ("trigger.draw_second_card", draw_second::try_parse),
    ("trigger.begin_combat_your_turn", begin_combat::try_parse),
    (
        "trigger.equipment_etb_attach",
        equipment_etb_attach::try_parse,
    ),
    ("trigger.landfall", landfall::try_parse),
    ("trigger.cast_spell_targets", cast_targets::try_parse),
    ("use.basic_landcycling", landcycling::try_parse),
    ("cost.reduction", cost_reduction::try_parse),
    ("cost.additional_combo", additional_cost::try_parse),
    ("static.look_at_top", look_at_top::try_parse),
    ("static.opponents_cant_cast", opponents_cant_cast::try_parse),
    ("spell.draw_card", draw_card::try_parse),
    ("spell.scry", scry::try_parse),
    ("trigger.plan_threshold", plan_threshold::try_parse),
    ("spell.damage_any_target", damage_any_target::try_parse),
    (
        "replacement.would_put_counters",
        replacement_counters::try_parse,
    ),
    (
        "replacement.enters_with_counters",
        enters_with_counters::try_parse,
    ),
    (
        "static.grant_hexproof_while_counter",
        static_grant::try_parse,
    ),
    ("static.as_long_as", static_as_long_as::try_parse),
    ("activated.power_up", power_up::try_parse),
    ("cost.teamwork", modal_teamwork::try_parse_teamwork),
    ("spell.modal_choose", modal_teamwork::try_parse_modal),
    ("ability.saga_chapter", saga_chapter::try_parse),
    ("use.flashback", flashback::try_parse),
    ("ability.enchant", enchant_equip::try_parse_enchant),
    ("activated.equip", enchant_equip::try_parse_equip),
    ("static.aura_equip_grant", aura_equip_grant::try_parse),
    ("ability.crew", crew::try_parse),
    ("effect.transform_permanent", transform_self::try_parse),
    ("activated.generic", activated_generic::try_parse),
    // Broad structural frames (payoffs via parse_effect_text → typed/clause).
    ("trigger.generic", triggered_generic::try_parse),
    ("static.generic", static_generic::try_parse),
    ("spell.generic", spell_generic::try_parse),
    // Last resort: typed shell so withRawClause can fall.
    ("wrap.unmatched", wrap_unmatched::try_parse),
];

/// Tries the pattern registry against one oracle paragraph.
pub fn try_match_paragraph(
    paragraph: &str,
    ctx: &PatternCtx<'_>,
) -> Option<(PatternMatch, Vec<Diagnostic>)> {
    let stripped = strip_reminders(paragraph);
    let match_text = if stripped.is_empty() {
        paragraph
            .trim()
            .trim_start_matches('(')
            .trim_end_matches(')')
            .trim()
            .to_string()
    } else {
        stripped
    };
    if match_text.is_empty() {
        return None;
    }
    if is_keyword_only_line(&match_text, ctx.card) {
        let abilities = keyword_abilities_from_printed_line(&match_text);
        return Some((PatternMatch::abilities("keyword_line", abilities), vec![]));
    }
    for (id, f) in PATTERNS {
        if let Some(mut m) = f(paragraph, &match_text, ctx) {
            m.pattern_id = *id;
            return Some((m, vec![]));
        }
    }
    None
}

fn normalize_keyword_part(p: &str) -> String {
    let orig = p.trim();
    let p = orig.to_ascii_lowercase();
    if let Some(rest) = p.strip_prefix("ward ") {
        let cost = rest.trim().trim_matches(|c| c == '{' || c == '}');
        return format!("ward_{cost}");
    }
    if p.starts_with("ward{") {
        let cost = p
            .trim_start_matches("ward")
            .trim_matches(|c| c == '{' || c == '}');
        return format!("ward_{cost}");
    }
    for prefix in [
        "basic landcycling ",
        "landcycling ",
        "typecycling ",
        "cycling ",
        "crew ",
    ] {
        if let Some(rest) = p.strip_prefix(prefix) {
            let cost = rest.trim().trim_matches(|c| c == '{' || c == '}');
            if !cost.is_empty() && cost.chars().all(|c| c.is_ascii_digit()) {
                let base = prefix.trim().replace(' ', "_");
                return format!("{base}_{cost}");
            }
        }
    }
    if let Some(idx) = orig.find('{') {
        let name = orig[..idx].trim();
        let mana = orig[idx..].trim();
        let name_slug = name
            .to_ascii_lowercase()
            .replace(' ', "_")
            .replace('-', "_");
        if !name_slug.is_empty()
            && crate::lexicon::is_mana_cost_suffix(mana)
            && crate::lexicon::is_keyword(&name_slug)
        {
            return format!("{name_slug}_{mana}");
        }
    }
    p
}

fn is_keyword_part(p: &str, card: &CardOracle) -> bool {
    let norm = normalize_keyword_part(p);
    let slug = norm.replace(' ', "_");
    if slug.starts_with("ward_")
        || slug.starts_with("cycling_")
        || slug.starts_with("landcycling_")
        || slug.starts_with("basic_landcycling_")
        || slug.starts_with("typecycling_")
        || slug.starts_with("crew_")
    {
        return true;
    }
    const EVERGREEN: &[&str] = &[
        "flying",
        "first strike",
        "double strike",
        "deathtouch",
        "defender",
        "flash",
        "haste",
        "hexproof",
        "indestructible",
        "lifelink",
        "menace",
        "reach",
        "trample",
        "vigilance",
        "ward",
        "prowess",
    ];
    card.keywords
        .iter()
        .any(|k| k.to_ascii_lowercase() == slug || k.to_ascii_lowercase() == p.trim())
        || EVERGREEN
            .iter()
            .any(|k| *k == p.trim() || *k == slug.as_str())
        || crate::compile::spine::is_stamped_keyword(&slug)
}

fn is_keyword_only_line(stripped: &str, card: &CardOracle) -> bool {
    let parts: Vec<_> = stripped
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return false;
    }
    parts.iter().all(|p| is_keyword_part(p, card))
}

/// Keyword abilities from a printed keyword-only line, in oracle order.
///
/// One ability per printed line so `Flash` / `Flying` stay separate paragraphs,
/// while `Flying, vigilance` stays comma-joined.
fn keyword_abilities_from_printed_line(stripped: &str) -> Vec<Ability> {
    let lower = stripped.to_ascii_lowercase();
    // Payment methods live on Costs.payment_methods (spine) — don't also emit KeywordLine.
    if crate::lexicon::is_payment_method(&lower) {
        return vec![];
    }
    let parts: Vec<_> = stripped
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    let mut keywords = Vec::new();
    for p in parts {
        let slug = normalize_keyword_part(p).replace(' ', "_");
        if crate::compile::spine::is_stamped_keyword(&slug) {
            keywords.push(slug);
        } else {
            return vec![Ability::Unknown];
        }
    }
    if keywords.is_empty() {
        return vec![Ability::Unknown];
    }
    if keywords.len() == 1 {
        vec![Ability::keyword(keywords.pop().unwrap())]
    } else {
        vec![Ability::KeywordAbilities { keywords }]
    }
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/keyword_line_reminders.rs"]
mod keyword_line_reminders_tests;
