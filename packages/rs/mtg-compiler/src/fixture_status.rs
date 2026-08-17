//! Candidate vs golden classification (machine leftovers ≠ model review).

use crate::compile::keywords_702;
use crate::ir::{
    Ability, ActionCombo, CompileResult, CostAtom, CostCombo, Count, Effect, EffectTo, Event,
    EventExpr, EventSubject, GameLine, ObjectFilter, ObjectRef, PlayLine, Quantity, Recipient,
    ReplacementChoice, ReplacementEvent, TriggerPred, XDef,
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

/// Machine leftovers: opaque / unknown diagnostics, Unknown graph nodes, unknown keywords.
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
        if d.code == "parse.unmatched_paragraph"
            || d.code == "parse.unknown_ability"
            || d.code == "parse.unknown_effect"
        {
            push_unique(&mut out, "unknown");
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
    if let Some(combo) = pl.costs().additional_combo.as_ref() {
        walk_cost_combo(combo, out);
    }
    for ab in pl.ability_slice() {
        walk_ability(ab, out);
    }
}

fn walk_ability(ab: &Ability, out: &mut Vec<String>) {
    match ab {
        Ability::Unknown => push_unique(out, "unknown"),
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
        Ability::StaticAbility { effects, .. } | Ability::SagaChapter { effects, .. } => {
            walk_effects(effects, out);
        }
        Ability::ReplacementEffect {
            when,
            choices,
            effects,
            ..
        } => {
            walk_replacement_event(when, out);
            walk_replacement_choices(choices, out);
            walk_effects(effects, out);
        }
    }
}

fn walk_replacement_event(when: &ReplacementEvent, out: &mut Vec<String>) {
    if when.has_unknown() {
        push_unique(out, "unknown");
    }
    if let ReplacementEvent::EntersBattlefield { who } = when {
        walk_event_subject(who, out);
    }
    if let ReplacementEvent::WouldPutCounters { on } = when {
        walk_filter(on, out);
    }
}

fn walk_replacement_choices(choices: &[ReplacementChoice], out: &mut Vec<String>) {
    for choice in choices {
        if matches!(choice, ReplacementChoice::Unknown) {
            push_unique(out, "unknown");
        }
    }
}

fn walk_trigger(when: &TriggerPred, out: &mut Vec<String>) {
    if when.has_unknown() {
        push_unique(out, "unknown");
    }
    walk_event_expr(&when.event, out);
}

fn walk_event_expr(expr: &EventExpr, out: &mut Vec<String>) {
    match expr {
        EventExpr::Unknown => push_unique(out, "unknown"),
        EventExpr::Atom { event } => walk_event(event, out),
        EventExpr::Or { events } | EventExpr::And { events } => {
            for e in events {
                walk_event_expr(e, out);
            }
        }
    }
}

fn walk_event(event: &Event, out: &mut Vec<String>) {
    match event {
        Event::Enters { who }
        | Event::Leaves { who, .. }
        | Event::Dies { who }
        | Event::Blocks { who }
        | Event::IsDealtDamage { who }
        | Event::BecomesTapped { who, .. }
        | Event::BecomesTarget { who, .. }
        | Event::PutCounter { on: who, .. }
        | Event::ReturnsToHand { who } => walk_event_subject(who, out),
        Event::Attacks { who, defending, .. } => {
            walk_event_subject(who, out);
            if let Some(def) = defending {
                walk_event_subject(def, out);
            }
        }
        Event::DealsDamage { who, to, .. } => {
            walk_event_subject(who, out);
            if let Some(t) = to {
                walk_event_subject(t, out);
            }
        }
        Event::Casts { spell, targets, .. } => {
            walk_filter(spell, out);
            if let Some(t) = targets {
                walk_filter(t, out);
            }
        }
        Event::BeginningOf { .. }
        | Event::EndOf { .. }
        | Event::Draws { .. }
        | Event::GainsLife { .. }
        | Event::Discards { .. }
        | Event::YouDidPrecedingMay
        | Event::Unknown => {}
    }
}

fn walk_event_subject(who: &EventSubject, out: &mut Vec<String>) {
    match who {
        EventSubject::Filter { filter } => walk_filter(filter, out),
        EventSubject::Ref { object } => walk_object_ref(object, out),
        EventSubject::Player { .. } => {}
    }
}

fn walk_effects(effects: &[Effect], out: &mut Vec<String>) {
    for e in effects {
        match e {
            Effect::Unknown => push_unique(out, "unknown"),
            Effect::CreateToken {
                quantity,
                token_blueprint,
                ..
            } => {
                if let Some(q) = quantity {
                    walk_quantity(q, out);
                }
                if let Some(bp) = token_blueprint {
                    for ab in &bp.abilities {
                        walk_ability(ab, out);
                    }
                }
            }
            Effect::ChooseOne { arms } => {
                for arm in arms {
                    walk_effects(arm, out);
                }
            }
            Effect::CounterSpell { what, .. } => walk_object_ref(what, out),
            Effect::Search { filter, .. } => walk_filter(filter, out),
            Effect::Look { .. } => {}
            Effect::Reveal { filter, .. } => walk_filter(filter, out),
            Effect::Copy { what, .. } => walk_object_ref(what, out),
            Effect::TransformPermanent => {}
            Effect::ChooseNewTargets { .. }
            | Effect::SpellsCostLess { .. }
            | Effect::PutRestOnBottom { .. }
            | Effect::OpponentsCantCast { .. }
            | Effect::EntersTapped
            | Effect::ModifyPutCounters { .. }
            | Effect::GainLife { .. }
            | Effect::Mill { .. }
            | Effect::DrainOpponents { .. }
            | Effect::Attach { .. }
            | Effect::SacrificeSelf => {}
            Effect::AbilitiesCostLess { sources, .. } => walk_filter(sources, out),
            Effect::AddMana {
                spend_only,
                cant_spend_to,
                x,
                ..
            } => {
                if spend_only.as_ref().is_some_and(|r| r.has_unknown())
                    || cant_spend_to.as_ref().is_some_and(|r| r.has_unknown())
                {
                    push_unique(out, "unknown");
                }
                if let Some(xd) = x {
                    walk_xdef(xd, out);
                }
            }
            Effect::May { action, effects } => {
                if let Some(action) = action {
                    walk_action_combo(action, out);
                }
                if let Some(fx) = effects {
                    walk_effects(fx, out);
                }
            }
            Effect::MayPlay { what, .. } => walk_object_ref(what, out),
            Effect::GainControl { filter, .. } => walk_filter(filter, out),
            Effect::CantBeBlocked { subject } => walk_object_ref(subject, out),
            Effect::GrantKeyword { to, .. }
            | Effect::ModifyPt { to, .. }
            | Effect::CantAttackOrBlock { to } => walk_effect_to(to, out),
            Effect::Conditional { condition, effects } => {
                if condition.has_unknown() {
                    push_unique(out, "unknown");
                }
                walk_effects(effects, out);
            }
            Effect::IfCast { effects, .. } => {
                walk_effects(effects, out);
            }
            Effect::DelayedTrigger { when, effects } => {
                walk_trigger(when, out);
                walk_effects(effects, out);
            }
            Effect::BecomesCopy { subject, spec, .. } => {
                if let Some(s) = subject {
                    walk_object_ref(s, out);
                }
                walk_object_ref(&spec.source, out);
                for a in &spec.except.abilities {
                    walk_ability(a, out);
                }
            }
            Effect::Becomes { subject, .. } => {
                if let Some(s) = subject {
                    walk_object_ref(s, out);
                }
            }
            Effect::Continuous { .. } => {}
            Effect::GrantAbility { to, abilities, .. } => {
                walk_effect_to(to, out);
                for a in abilities {
                    walk_ability(a, out);
                }
            }
            Effect::MayCastFromAmong { filter, .. } => walk_filter(filter, out),
            Effect::PutFromAmong { filter, .. } | Effect::PutOntoBattlefield { filter, .. } => {
                walk_filter(filter, out);
            }
            Effect::PutRest { .. } => {}
            Effect::Pump { on, x, .. } => {
                walk_object_ref(on, out);
                if let Some(xd) = x {
                    walk_xdef(xd, out);
                }
            }
            Effect::Damage {
                dealer, recipients, ..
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

fn walk_action_combo(action: &ActionCombo, out: &mut Vec<String>) {
    walk_cost_combo(&action.0, out);
}

fn walk_cost_combo(cost: &CostCombo, out: &mut Vec<String>) {
    match cost {
        CostCombo::Atom { atom } => match atom {
            CostAtom::Unknown => push_unique(out, "unknown"),
            CostAtom::Sacrifice { filter }
            | CostAtom::Discard { filter }
            | CostAtom::Exile { filter } => walk_filter(filter, out),
            CostAtom::Mana { .. } | CostAtom::Tap | CostAtom::PayLife { .. } => {}
        },
        CostCombo::All { parts } | CostCombo::Or { parts } => {
            for part in parts {
                walk_cost_combo(part, out);
            }
        }
    }
}

fn walk_filter(f: &ObjectFilter, out: &mut Vec<String>) {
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
        ObjectRef::Source | ObjectRef::You => {}
        ObjectRef::Target { filter }
        | ObjectRef::Filter { filter }
        | ObjectRef::SameAs { filter, .. } => walk_filter(filter, out),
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
        XDef::GreatestAmong { among, .. } => walk_filter(among, out),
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

fn push_unique(out: &mut Vec<String>, code: &str) {
    if !out.iter().any(|s| s == code) {
        out.push(code.to_string());
    }
}

#[cfg(test)]
#[path = "../tests_unit/fixture_status.rs"]
mod tests;
