//! Candidate vs golden classification (machine leftovers ≠ model review).

use crate::compile::keywords_702;
use crate::compile::split_instructions;
use crate::ir::{
    Ability, CompileResult, Count, Effect, EffectTo, GameLine, ObjectFilter, ObjectRef, PlayLine,
    Quantity, Recipient, TriggerEvent, XDef,
};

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

/// Machine leftovers: opaque diagnostics, raw_clause, clause, swallowed text, unknown keywords,
/// and residual [`ObjectFilter::text`] (structure still hidden behind English).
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
            when,
            effects,
            modal,
            ..
        } => {
            if let Some(w) = when {
                walk_trigger(w, out);
            }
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

fn walk_trigger(when: &TriggerEvent, out: &mut Vec<String>) {
    if let Some(f) = &when.filter {
        walk_filter(f, out);
    }
    if let Some(f) = &when.target_filter {
        walk_filter(f, out);
    }
}

fn walk_effects(effects: &[Effect], out: &mut Vec<String>) {
    for e in effects {
        match e {
            Effect::Clause { .. } => push_unique(out, "clause"),
            Effect::CreateToken {
                text,
                quantity,
                token_blueprint,
                ..
            } => {
                if let Some(text) = text {
                    mark_swallowed(text, out);
                }
                if let Some(q) = quantity {
                    walk_quantity(q, out);
                }
                if let Some(bp) = token_blueprint {
                    for ab in &bp.abilities {
                        walk_ability(ab, out);
                    }
                }
            }
            Effect::CounterSpell {
                what,
                text: Some(text),
                ..
            } => {
                walk_object_ref(what, out);
                mark_swallowed(text, out);
            }
            Effect::CounterSpell { what, .. } => walk_object_ref(what, out),
            Effect::Search {
                filter,
                text: Some(text),
                ..
            } => {
                walk_filter(filter, out);
                mark_swallowed(text, out);
            }
            Effect::Search { filter, .. } => walk_filter(filter, out),
            Effect::Look { text: Some(text), .. } => mark_swallowed(text, out),
            Effect::Look { .. } => {}
            Effect::Reveal {
                filter,
                text: Some(text),
                ..
            } => {
                walk_filter(filter, out);
                mark_swallowed(text, out);
            }
            Effect::Reveal { filter, .. } => walk_filter(filter, out),
            Effect::Copy {
                what,
                text: Some(text),
            } => {
                walk_object_ref(what, out);
                mark_swallowed(text, out);
            }
            Effect::Copy { what, .. } => walk_object_ref(what, out),
            Effect::TransformPermanent { text: Some(text) } => mark_swallowed(text, out),
            Effect::TransformPermanent { .. } => {}
            Effect::ChooseNewTargets { .. }
            | Effect::SpellsCostLess { .. }
            | Effect::PutRestOnBottom { .. }
            | Effect::MaySacrificeOrDiscard { .. }
            | Effect::MayPay { .. }
            | Effect::OpponentsCantCast { .. }
            | Effect::EntersTapped
            | Effect::GainLife { .. }
            | Effect::Mill { .. }
            | Effect::DrainOpponents { .. }
            | Effect::Attach { .. }
            | Effect::SacrificeSelf
            | Effect::AddMana { .. } => {}
            Effect::MayPlay { what, .. } => walk_object_ref(what, out),
            Effect::GainControl { filter, .. } => walk_filter(filter, out),
            Effect::CantBeBlocked { subject } => walk_object_ref(subject, out),
            Effect::GrantKeyword { to, .. }
            | Effect::ModifyPt { to, .. }
            | Effect::CantAttackOrBlock { to } => walk_effect_to(to, out),
            Effect::IfYouDo { effects, .. } => walk_effects(effects, out),
            Effect::IfCast {
                text,
                effects,
                ..
            } => {
                walk_effects(effects, out);
                if let Some(t) = text.as_deref() {
                    mark_swallowed(t, out);
                }
            }
            Effect::BecomesCopy {
                subject,
                spec,
                text: Some(text),
            } => {
                if let Some(s) = subject {
                    walk_object_ref(s, out);
                }
                walk_object_ref(&spec.source, out);
                mark_swallowed(text, out);
            }
            Effect::BecomesCopy { subject, spec, .. } => {
                if let Some(s) = subject {
                    walk_object_ref(s, out);
                }
                walk_object_ref(&spec.source, out);
            }
            Effect::Becomes {
                subject,
                text: Some(text),
                ..
            } => {
                if let Some(s) = subject {
                    walk_object_ref(s, out);
                }
                mark_swallowed(text, out);
            }
            Effect::Becomes { subject, .. } => {
                if let Some(s) = subject {
                    walk_object_ref(s, out);
                }
            }
            Effect::Continuous { text: Some(t), .. } => mark_swallowed(t, out),
            Effect::Continuous { .. } => {}
            Effect::GrantAbility {
                to,
                abilities,
                text,
                ..
            } => {
                walk_effect_to(to, out);
                if let Some(t) = text {
                    mark_swallowed(t, out);
                }
                for a in abilities {
                    walk_ability(a, out);
                }
            }
            Effect::MayCastFromAmong { filter, text, .. } => {
                walk_filter(filter, out);
                if let Some(t) = text {
                    mark_swallowed(t, out);
                }
            }
            Effect::PutFromAmong { filter, .. } | Effect::PutOntoBattlefield { filter, .. } => {
                walk_filter(filter, out);
            }
            Effect::PutRest { .. } => {}
            Effect::Pump {
                on,
                x,
                text: Some(t),
                ..
            } => {
                walk_object_ref(on, out);
                if let Some(xd) = x {
                    walk_xdef(xd, out);
                }
                mark_swallowed(t, out);
            }
            Effect::Pump { on, x, .. } => {
                walk_object_ref(on, out);
                if let Some(xd) = x {
                    walk_xdef(xd, out);
                }
            }
            Effect::Damage {
                dealer,
                recipients,
                ..
            } => {
                if let Some(d) = dealer {
                    walk_object_ref(d, out);
                }
                for r in recipients {
                    walk_recipient(r, out);
                }
            }
            Effect::PutCounters { on, quantity, .. } => {
                walk_object_ref(on, out);
                walk_quantity(quantity, out);
            }
            Effect::Destroy { filter }
            | Effect::Exile { filter, .. }
            | Effect::Enchant { filter }
            | Effect::Tap { filter }
            | Effect::Fight { filter, .. } => {
                if let Effect::Fight {
                    subject: Some(s), ..
                } = e
                {
                    walk_object_ref(s, out);
                }
                walk_filter(filter, out);
            }
            Effect::ReturnToBattlefield { what, .. }
            | Effect::ReturnToHand { what, .. }
            | Effect::Untap { what } => walk_object_ref(what, out),
            Effect::DrawCards { quantity, .. } => {
                if let Some(q) = quantity {
                    walk_quantity(q, out);
                }
            }
            Effect::KeywordAction { subject, .. } => {
                if let Some(s) = subject {
                    walk_object_ref(s, out);
                }
            }
            Effect::LoseLife { who, .. } | Effect::Discard { who: Some(who), .. } => {
                walk_recipient(who, out);
            }
            Effect::Discard { .. } => {}
            Effect::Sacrifice { filter, who } => {
                walk_filter(filter, out);
                if let Some(w) = who {
                    walk_recipient(w, out);
                }
            }
        }
    }
}

fn walk_filter(f: &ObjectFilter, out: &mut Vec<String>) {
    if f.text.as_deref().is_some_and(|t| !t.trim().is_empty()) {
        push_unique(out, "filter_text");
    }
    if let Some(arms) = &f.any_of {
        for arm in arms {
            walk_filter(arm, out);
        }
    }
    if let Some(other) = &f.context.other_than {
        walk_object_ref(other, out);
    }
}

fn walk_object_ref(r: &ObjectRef, out: &mut Vec<String>) {
    match r {
        ObjectRef::It | ObjectRef::This | ObjectRef::You => {}
        ObjectRef::Target { filter }
        | ObjectRef::Filter { filter }
        | ObjectRef::That { filter }
        | ObjectRef::Those { filter }
        | ObjectRef::The { filter } => walk_filter(filter, out),
    }
}

fn walk_effect_to(to: &EffectTo, out: &mut Vec<String>) {
    match to {
        EffectTo::Filter { filter } => walk_filter(filter, out),
        EffectTo::Ref { what } => walk_object_ref(what, out),
        EffectTo::EnchantedCreature | EffectTo::EquippedCreature => {}
    }
}

fn walk_quantity(q: &Quantity, out: &mut Vec<String>) {
    match q {
        Quantity::Fixed { .. } => {}
        Quantity::ForEach { count } => walk_count(count, out),
    }
}

fn walk_count(c: &Count, out: &mut Vec<String>) {
    match c {
        Count::Objects { filter } => walk_filter(filter, out),
        Count::Counters { on, .. } => walk_object_ref(on, out),
        Count::DiscardedThisTurn => {}
    }
}

fn walk_recipient(r: &Recipient, out: &mut Vec<String>) {
    if let Recipient::Each { filter } = r {
        walk_filter(filter, out);
    }
}

fn walk_xdef(x: &XDef, out: &mut Vec<String>) {
    match x {
        XDef::Characteristic { of, .. } => walk_object_ref(of, out),
        XDef::Count { count } => walk_count(count, out),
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
