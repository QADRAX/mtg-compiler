//! Candidate vs golden classification (machine leftovers ≠ model review).

use crate::compile::keywords_702;
use crate::compile::split_instructions;
use crate::ir::{Ability, CompileResult, Effect, GameLine, PlayLine};

/// Machine class for a fixture. Golden is only `compileGolden: true` (human/model review).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixtureClass {
    Golden { stale: bool },
    Candidate,
    Skip,
}

impl FixtureClass {
    /// Machine class label (`golden` / `candidate` / `skip`).
    pub fn label(&self) -> &'static str {
        match self {
            Self::Golden { .. } => "golden",
            Self::Candidate => "candidate",
            Self::Skip => "skip",
        }
    }
}

/// One fixture’s leftover codes and class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureStatus {
    pub class: FixtureClass,
    pub leftovers: Vec<String>,
}

/// Classifies a compiled card. `compile_golden` is the meta flag, not a leftover check.
pub fn classify(result: &CompileResult, compile_golden: bool) -> FixtureStatus {
    let leftovers = leftovers(result);
    if compile_golden {
        return FixtureStatus {
            class: FixtureClass::Golden {
                stale: !leftovers.is_empty(),
            },
            leftovers,
        };
    }
    let class = if leftovers.is_empty() {
        FixtureClass::Candidate
    } else {
        FixtureClass::Skip
    };
    FixtureStatus { class, leftovers }
}

/// Machine leftovers: opaque diagnostics, raw_clause, clause, swallowed text, unknown keywords.
pub fn leftovers(result: &CompileResult) -> Vec<String> {
    let mut out = Vec::new();
    for d in result
        .diagnostics
        .iter()
        .chain(result.graph.diagnostics.iter().flatten())
    {
        if d.code == "parse.opaque_effect" {
            push_unique(&mut out, "opaque_effect");
        }
        if d.code == "parse.unmatched_paragraph" {
            push_unique(&mut out, "raw_clause");
        }
    }
    walk_graph(&result.graph, &mut out);
    out
}

fn walk_graph(graph: &GameLine, out: &mut Vec<String>) {
    for pl in &graph.play_lines {
        walk_play_line(pl, out);
    }
}

fn walk_play_line(pl: &PlayLine, out: &mut Vec<String>) {
    for ab in pl.ability_slice() {
        walk_ability(ab, out);
    }
}

fn walk_ability(ab: &Ability, out: &mut Vec<String>) {
    match ab {
        Ability::RawClause { .. } => push_unique(out, "raw_clause"),
        Ability::KeywordAbility { keyword } => {
            if !known_keyword(keyword) {
                push_unique(out, &format!("unknown_keyword:{keyword}"));
            }
        }
        Ability::KeywordAbilities { keywords } => {
            for keyword in keywords {
                if !known_keyword(keyword) {
                    push_unique(out, &format!("unknown_keyword:{keyword}"));
                }
            }
        }
        Ability::KeywordLine { .. } => {}
        Ability::SpellAbility { effects, modal, .. } => {
            walk_effects(effects.as_deref().unwrap_or(&[]), out);
            if let Some(m) = modal {
                for mode in &m.modes {
                    walk_effects(&mode.effects, out);
                }
            }
        }
        Ability::ActivatedAbility { effects, .. } => {
            walk_effects(effects.as_deref().unwrap_or(&[]), out);
        }
        Ability::TriggeredAbility {
            effects, modal, ..
        } => {
            walk_effects(effects, out);
            if let Some(m) = modal {
                for mode in &m.modes {
                    walk_effects(&mode.effects, out);
                }
            }
        }
        Ability::StaticAbility { effects, .. }
        | Ability::ReplacementEffect { effects, .. }
        | Ability::SagaChapter { effects, .. } => {
            walk_effects(effects, out);
        }
    }
}

fn walk_effects(effects: &[Effect], out: &mut Vec<String>) {
    for e in effects {
        match e {
            Effect::Clause { .. } => push_unique(out, "clause"),
            Effect::CreateToken {
                text,
                token_blueprint,
                ..
            } => {
                if let Some(text) = text {
                    mark_swallowed(text, out);
                }
                if let Some(bp) = token_blueprint {
                    for ab in &bp.abilities {
                        walk_ability(ab, out);
                    }
                }
            }
            Effect::CounterSpell { text: Some(text), .. }
            | Effect::Search { text: Some(text), .. }
            | Effect::Look { text: Some(text), .. }
            | Effect::Reveal { text: Some(text), .. } => mark_swallowed(text, out),
            Effect::Copy { text: Some(text), .. } => mark_swallowed(text, out),
            Effect::TransformPermanent { text: Some(text) } => mark_swallowed(text, out),
            Effect::ChooseNewTargets { .. }
            | Effect::SpellsCostLess { .. }
            | Effect::PutRestOnBottom { .. }
            | Effect::MayPlayThatCard { .. }
            | Effect::MaySacrificeOrDiscard { .. }
            | Effect::MayPay { .. }
            | Effect::GainControl { .. }
            | Effect::CantBeBlocked { .. }
            | Effect::GrantAbility { .. } => {}
            Effect::IfYouDo { effects, .. } => walk_effects(effects, out),
            Effect::IfCast { text, effects, .. } => {
                walk_effects(effects, out);
                if let Some(t) = text.as_deref() {
                    mark_swallowed(t, out);
                }
            }
            Effect::BecomesCopy { text: Some(text), .. }
            | Effect::Becomes { text: Some(text), .. } => mark_swallowed(text, out),
            Effect::Continuous { text } => mark_swallowed(text, out),
            Effect::Pump { text: Some(t), .. } => mark_swallowed(t, out),
            _ => {}
        }
    }
}

fn known_keyword(slug: &str) -> bool {
    if keywords_702::is_keyword(slug) {
        return true;
    }
    // Valued 702 / cycling keywords compile as `crew_1`, `basic_landcycling_2`, …
    if let Some((base, n)) = slug.rsplit_once('_') {
        if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
            if keywords_702::is_keyword(base) {
                return true;
            }
            return matches!(
                base,
                "cycling" | "landcycling" | "basic_landcycling" | "typecycling" | "ward" | "crew"
            );
        }
    }
    false
}

fn mark_swallowed(text: &str, out: &mut Vec<String>) {
    if split_instructions(text).len() > 1 {
        push_unique(out, "swallowed");
    }
}

fn push_unique(out: &mut Vec<String>, code: &str) {
    if !out.iter().any(|s| s == code) {
        out.push(code.to_string());
    }
}

#[cfg(test)]
#[path = "../tests_unit/fixture_status.rs"]
mod tests;

