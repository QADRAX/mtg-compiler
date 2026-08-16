//! GameLine → CardOracle reconstruction (full-card round-trip).
//!
//! Emit path is wording-only: typed abilities go through `wording::emit_ability`;
//! opaque leftovers use `oracle_paragraph` / RawClause text. There is no second
//! thin `emit_effect` pipeline (that drifted from wording).

mod wording;

pub use wording::{can_emit_ability, emit_ability, emit_ability_list, EmitCtx};

use crate::ir::{Ability, GameLine, PlayLine};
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
    Ok(decompile_play_line(graph, pl, graph.keywords.clone(), None))
}

fn decompile_multiface(graph: &GameLine) -> CardOracle {
    let mut faces = Vec::new();
    let mut ordered: Vec<&PlayLine> = graph.play_lines.iter().collect();
    ordered.sort_by_key(|pl| pl.face_index().unwrap_or(0));
    for (position, pl) in ordered.into_iter().enumerate() {
        let face_index = pl.face_index().unwrap_or(position);
        let face_card = decompile_play_line(graph, pl, vec![], Some(face_index));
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

fn decompile_play_line(
    graph: &GameLine,
    pl: &PlayLine,
    keywords: Vec<String>,
    face_index: Option<usize>,
) -> CardOracle {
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
        grammatical_gender: state.and_then(|s| s.grammatical_gender),
    };
    let mut paras: Vec<String> = Vec::new();
    if let Some(c) = costs {
        for m in &c.payment_methods {
            if let Some(line) = wording::emit_payment_method(m.slug()) {
                paras.push(line);
            }
        }
        for add in &c.additional {
            if add.id == "teamwork" {
                if let Some(crate::ir::AdditionalValue::Power { n }) = &add.value {
                    paras.push(format!("Teamwork {n}"));
                }
            }
        }
        for red in &c.reductions {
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
    if let Some(use_lines) = &graph.use_lines {
        for use_line in use_lines
            .iter()
            .filter(|use_line| face_index.is_none() || use_line.face_index() == face_index)
        {
            if let Some(line) = wording::emit_use_line(use_line, &ctx) {
                paras.push(line);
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
        if let Ability::Unknown = &abilities[i] {
            return None;
        }
        // Typed emitters first (honest round-trip).
        if let Some(typed) = wording::emit_ability(&abilities[i], ctx) {
            paras.push(typed);
            i += 1;
            continue;
        }
        if let Ability::Unknown = &abilities[i] {
            return None;
        }
        // Untyped / non-emittable ability — fail the card emit.
        return None;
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

fn keyword_covered_by_line(_slug: &str, _abilities: &[Ability]) -> bool {
    false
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
