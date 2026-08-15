//! GameLine → CardOracle reconstruction (full-card round-trip).

mod wording;

pub use wording::{can_emit_ability, emit_ability, emit_ability_list, EmitCtx};

use crate::ir::{Ability, Effect, GameLine, PlayLine};
use crate::oracle::{CardFace, CardOracle};
use crate::Result;

/// Reconstructs a CardOracle from a typed GameLine (no sidecar).
pub fn decompile(graph: &GameLine) -> Result<CardOracle> {
    let multiface = graph.play_lines.len() > 1
        || graph
            .play_lines
            .iter()
            .any(|pl| pl.face_index().is_some());

    if multiface {
        return Ok(decompile_multiface(graph));
    }

    let pl = graph
        .play_lines
        .first()
        .ok_or_else(|| crate::Error::InvalidGraph("empty playLines".into()))?;
    Ok(decompile_play_line(graph, pl, graph.keywords.clone()))
}

fn decompile_multiface(graph: &GameLine) -> CardOracle {
    let mut faces = Vec::new();
    let mut ordered: Vec<&PlayLine> = graph.play_lines.iter().collect();
    ordered.sort_by_key(|pl| pl.face_index().unwrap_or(0));
    for pl in ordered {
        let face_card = decompile_play_line(graph, pl, vec![]);
        let state_keywords = pl
            .object_state()
            .map(|s| s.keywords.clone())
            .unwrap_or_default();
        faces.push(CardFace {
            name: face_card.name,
            mana_cost: face_card.mana_cost,
            type_line: face_card.type_line,
            oracle_text: face_card.oracle_text,
            colors: face_card.colors,
            power: face_card.power,
            toughness: face_card.toughness,
            loyalty: face_card.loyalty,
            defense: face_card.defense,
            keywords: state_keywords,
        });
    }
    let cmc = graph
        .play_lines
        .first()
        .and_then(|pl| pl.costs().map(|c| c.mana_value));
    CardOracle {
        oracle_key: graph.oracle_key.clone(),
        name: graph
            .name
            .clone()
            .unwrap_or_else(|| graph.oracle_key.clone()),
        mana_cost: None,
        cmc,
        type_line: graph.type_line.clone(),
        oracle_text: None,
        colors: None,
        color_identity: graph.color_identity.clone(),
        keywords: graph.keywords.clone(),
        power: None,
        toughness: None,
        loyalty: None,
        defense: None,
        layout: graph.layout.clone(),
        faces: Some(faces),
    }
}

fn decompile_play_line(graph: &GameLine, pl: &PlayLine, keywords: Vec<String>) -> CardOracle {
    let state = pl.object_state();
    let name = state
        .map(|s| s.name.clone())
        .unwrap_or_else(|| graph.oracle_key.clone());
    let type_line = state.map(|s| s.type_line());
    let colors = state.and_then(|s| s.colors.clone());
    let power = state.and_then(|s| s.power.clone());
    let toughness = state.and_then(|s| s.toughness.clone());
    let loyalty = state.and_then(|s| s.loyalty.clone());
    let defense = state.and_then(|s| s.defense.clone());
    let costs = pl.costs();
    let mana_cost = pl.mana_cost_shorthand().map(str::to_string);
    let cmc = costs.map(|c| c.mana_value);
    let abilities = pl.ability_slice();
    let source_types = state.map(|s| s.types.as_slice()).unwrap_or(&[]);
    let source_supertypes = state.map(|s| s.supertypes.as_slice()).unwrap_or(&[]);
    let source_subtypes = state.map(|s| s.subtypes.as_slice()).unwrap_or(&[]);
    let source_name = state.map(|s| s.name.as_str());
    let ctx = EmitCtx {
        source_types,
        source_supertypes,
        source_subtypes,
        source_name,
    };
    let mut paras: Vec<String> = Vec::new();
    if let Some(c) = costs {
        if let Some(methods) = &c.payment_methods {
            for m in methods {
                if let Some(line) = wording::emit_payment_method(m) {
                    paras.push(line);
                }
            }
        }
        if let Some(crate::ir::AdditionalCost::Teamwork { power }) = &c.additional {
            paras.push(format!("Teamwork {power}"));
        }
        if let Some(red) = &c.cost_reduction {
            paras.push(wording::emit_cost_reduction(red));
        }
    }
    if let Some(ability_text) = emit_oracle_text(abilities, &ctx) {
        for p in ability_text.split('\n') {
            if !p.is_empty() {
                paras.push(p.to_string());
            }
        }
    }
    let oracle_text = if paras.is_empty() {
        None
    } else {
        Some(paras.join("\n"))
    };

    CardOracle {
        oracle_key: graph.oracle_key.clone(),
        name,
        mana_cost,
        cmc,
        type_line,
        oracle_text,
        colors,
        color_identity: graph.color_identity.clone(),
        keywords,
        power,
        toughness,
        loyalty,
        defense,
        layout: graph.layout.clone(),
        faces: None,
    }
}

fn emit_oracle_text(abilities: &[Ability], ctx: &EmitCtx<'_>) -> Option<String> {
    let mut paras = Vec::new();
    let mut i = 0;
    while i < abilities.len() {
        // One KeywordAbilities node = one printed keyword line.
        if let Ability::KeywordAbilities { keywords } = &abilities[i] {
            let slugs: Vec<&str> = keywords.iter().map(|s| s.as_str()).collect();
            paras.push(wording::emit_keyword_line(&slugs)?);
            i += 1;
            continue;
        }
        // Lone KeywordAbility (spine / token) — own paragraph; skip if covered by a line.
        if let Ability::KeywordAbility { keyword } = &abilities[i] {
            if !keyword_covered_by_line(keyword, abilities)
                && !keyword_covered_by_abilities(keyword, abilities)
            {
                paras.push(wording::emit_keyword_slug(keyword)?);
            }
            i += 1;
            continue;
        }
        if let Ability::KeywordLine { text } = &abilities[i] {
            let t = text.trim();
            if !t.is_empty() {
                paras.push(t.to_string());
            }
            i += 1;
            continue;
        }
        // Typed emitters first (honest round-trip / Alien oleada).
        if let Some(typed) = wording::emit_ability(&abilities[i], ctx) {
            paras.push(typed);
            i += 1;
            continue;
        }
        if let Some(p) = abilities[i].oracle_paragraph() {
            let t = p.trim();
            if !t.is_empty() {
                paras.push(t.to_string());
                i += 1;
                continue;
            }
        }
        if let Some(fallback) = emit_typed_fallback(&abilities[i]) {
            paras.push(fallback);
        }
        i += 1;
    }
    if paras.is_empty() {
        None
    } else {
        Some(paras.join("\n"))
    }
}

fn keyword_covered_by_abilities(slug: &str, abilities: &[Ability]) -> bool {
    abilities.iter().any(|a| match a {
        Ability::KeywordAbilities { keywords } => keywords.iter().any(|k| k == slug),
        _ => false,
    })
}

fn keyword_covered_by_line(slug: &str, abilities: &[Ability]) -> bool {
    let Some(title) = wording::emit_keyword_slug(slug) else {
        return false;
    };
    let title_l = title.to_ascii_lowercase();
    let slug_l = slug.replace('_', " ");
    abilities.iter().any(|a| {
        let Ability::KeywordLine { text } = a else {
            return false;
        };
        let line = text.to_ascii_lowercase().replace('-', " ");
        line.split(',').any(|part| {
            let p = part.trim();
            p == title_l || p == slug_l || p.starts_with(&format!("{title_l} ")) || p.starts_with(&format!("{slug_l} "))
        }) || line.contains(&title_l)
    })
}

fn emit_typed_fallback(a: &Ability) -> Option<String> {
    match a {
        Ability::SpellAbility {
            effects: Some(fx), ..
        } => emit_effects(fx),
        Ability::ActivatedAbility {
            costs,
            effects: Some(fx),
            ..
        } => {
            let cost = costs
                .as_ref()
                .map(|c| c.to_oracle_prefix())
                .unwrap_or_default();
            let body = emit_effects(fx)?;
            if cost.is_empty() {
                Some(body)
            } else {
                Some(format!("{cost}{body}"))
            }
        }
        Ability::RawClause { text } => Some(text.clone()),
        Ability::SagaChapter {
            chapter, effects, ..
        } => {
            let roman = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
            let r = roman.get(*chapter as usize).copied().unwrap_or("I");
            let body = emit_effects(effects).unwrap_or_else(|| "...".into());
            Some(format!("{r} — {body}"))
        }
        _ => None,
    }
}

fn emit_effects(fx: &[Effect]) -> Option<String> {
    let parts: Vec<String> = fx.iter().filter_map(emit_effect).collect();
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    }
}

fn emit_effect(e: &Effect) -> Option<String> {
    match e {
        Effect::Clause { text, .. }
        | Effect::LookOrReveal { text }
        | Effect::SearchLibrary { text }
        | Effect::Return { text }
        | Effect::Copy { text }
        | Effect::CounterSpell { text } => {
            Some(text.trim().trim_end_matches('.').to_string() + ".")
        }
        Effect::Fight { subject, filter } => {
            let body = match subject.as_deref() {
                Some(s) if !s.is_empty() => format!("{s} fights {filter}"),
                _ => format!("fight {filter}"),
            };
            Some(format!("{}.", body.trim().trim_end_matches('.')))
        }
        Effect::CreateToken {
            text: Some(text), ..
        } => Some(text.trim().trim_end_matches('.').to_string() + "."),
        Effect::CreateToken { text: None, .. } => None,
        Effect::Destroy { filter } | Effect::Exile { filter } => {
            let verb = if matches!(e, Effect::Destroy { .. }) {
                "Destroy"
            } else {
                "Exile"
            };
            Some(format!("{verb} {filter}."))
        }
        Effect::DrawCards { amount } => Some(if *amount == 1 {
            "Draw a card.".into()
        } else {
            format!("Draw {amount} cards.")
        }),
        Effect::GainLife { amount } => Some(format!("You gain {amount} life.")),
        Effect::Scry { amount } => Some(format!("Scry {amount}.")),
        Effect::Surveil { amount } => Some(format!("Surveil {amount}.")),
        Effect::AddMana { mana, spend_only } => {
            let mut line = if mana == "any" {
                "Add one mana of any color.".into()
            } else {
                format!("Add {mana}.")
            };
            if let Some(r) = spend_only {
                line.push_str(&format!(" Spend this mana only to {r}."));
            }
            Some(line)
        }
        Effect::Damage { amount, .. } => Some(format!("deals {amount} damage to any target.")),
        _ => None,
    }
}

trait ActivationOracle {
    fn to_oracle_prefix(&self) -> String;
}

impl ActivationOracle for crate::ir::ActivationCosts {
    fn to_oracle_prefix(&self) -> String {
        let mut parts = Vec::new();
        if let Some(m) = &self.mana_cost {
            parts.push(m.clone());
        }
        if self.tap == Some(true) {
            parts.push("{T}".into());
        }
        if let Some(extra) = &self.extra {
            parts.extend(extra.iter().cloned());
        }
        if parts.is_empty() {
            String::new()
        } else {
            format!("{}: ", parts.join(", "))
        }
    }
}

trait PlayLineDecompile {
    fn face_index(&self) -> Option<usize>;
    fn costs(&self) -> Option<&crate::ir::Costs>;
}

impl PlayLineDecompile for PlayLine {
    fn face_index(&self) -> Option<usize> {
        match self {
            PlayLine::Cast { face_index, .. } | PlayLine::PlayLand { face_index, .. } => {
                *face_index
            }
        }
    }

    fn costs(&self) -> Option<&crate::ir::Costs> {
        match self {
            PlayLine::Cast { costs, .. } | PlayLine::PlayLand { costs, .. } => Some(costs),
        }
    }
}
