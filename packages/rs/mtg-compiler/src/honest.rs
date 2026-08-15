//! Honest golden gate: round-trip without recoverable English.

use crate::fixture_status::{classify, FixtureClass};
use crate::ir::{Ability, Effect, GameLine, PlayLine};
use crate::oracle::{normalize_oracle, CardOracle};
use crate::{compile, decompile, validate, Result};

/// Result of evaluating the honest promotion gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HonestReport {
    pub ok: bool,
    pub round_trip_ok: bool,
    pub validate_ok: bool,
    pub leftovers: Vec<String>,
    pub reasons: Vec<String>,
}

/// Clears recoverable English so decompile must use typed emitters.
pub fn strip_recoverable_text(graph: &GameLine) -> GameLine {
    let mut g = graph.clone();
    for pl in &mut g.play_lines {
        strip_play_line(pl);
    }
    g
}

fn strip_play_line(pl: &mut PlayLine) {
    match pl {
        PlayLine::Cast {
            as_permanent,
            as_spell,
            ..
        } => {
            if let Some(p) = as_permanent {
                strip_abilities(&mut p.abilities);
            }
            if let Some(s) = as_spell {
                strip_abilities(&mut s.abilities);
            }
        }
        PlayLine::PlayLand { as_permanent, .. } => {
            strip_abilities(&mut as_permanent.abilities);
        }
    }
}

fn strip_abilities(abilities: &mut Vec<Ability>) {
    abilities.retain(|a| !matches!(a, Ability::KeywordLine { .. }));
    for a in abilities.iter_mut() {
        strip_ability(a);
    }
}

fn strip_ability(a: &mut Ability) {
    match a {
        Ability::KeywordAbility { .. } | Ability::KeywordAbilities { .. } | Ability::RawClause { .. } | Ability::KeywordLine { .. } => {}
        Ability::SpellAbility {
            effects,
            modal,
            oracle_paragraph,
        } => {
            *oracle_paragraph = None;
            if let Some(fx) = effects {
                strip_effects(fx);
            }
            if let Some(m) = modal {
                for mode in &mut m.modes {
                    strip_effects(&mut mode.effects);
                }
            }
        }
        Ability::ActivatedAbility {
            effects,
            oracle_snippet,
            oracle_paragraph,
            ..
        } => {
            *oracle_paragraph = None;
            *oracle_snippet = None;
            if let Some(fx) = effects {
                strip_effects(fx);
            }
        }
        Ability::TriggeredAbility {
            effects,
            modal,
            oracle_paragraph,
            ..
        } => {
            *oracle_paragraph = None;
            strip_effects(effects);
            if let Some(m) = modal {
                for mode in &mut m.modes {
                    strip_effects(&mut mode.effects);
                }
            }
        }
        Ability::StaticAbility {
            effects,
            oracle_paragraph,
            ..
        } => {
            *oracle_paragraph = None;
            strip_effects(effects);
        }
        Ability::ReplacementEffect {
            effects,
            oracle_paragraph,
            ..
        } => {
            *oracle_paragraph = None;
            strip_effects(effects);
        }
        Ability::SagaChapter {
            effects,
            oracle_paragraph,
            ..
        } => {
            *oracle_paragraph = None;
            strip_effects(effects);
        }
    }
}

fn strip_effects(effects: &mut [Effect]) {
    for e in effects.iter_mut() {
        strip_effect(e);
    }
}

fn strip_effect(e: &mut Effect) {
    match e {
        Effect::CreateToken {
            text,
            token_blueprint,
            ..
        } => {
            *text = None;
            if let Some(bp) = token_blueprint {
                strip_abilities(&mut bp.abilities);
            }
        }
        Effect::TransformPermanent { text } => *text = None,
        Effect::Clause { text, .. } => {
            text.clear();
        }
        // Typed operands kept through strip.
        Effect::Fight { .. }
        | Effect::ReturnToBattlefield { .. }
        | Effect::ChooseNewTargets { .. }
        | Effect::SpellsCostLess { .. }
        | Effect::PutRestOnBottom { .. }
        | Effect::PutRest { .. }
        | Effect::MayPlay { .. }
        | Effect::MaySacrificeOrDiscard { .. }
        | Effect::MayPay { .. }
        | Effect::GainControl { .. }
        | Effect::CantBeBlocked { .. } => {}
        Effect::GrantAbility {
            abilities,
            text,
            ..
        } => {
            if !abilities.is_empty() {
                *text = None;
            }
            strip_abilities(abilities);
        }
        Effect::Continuous {
            mods,
            text,
            ..
        } => {
            if !mods.is_empty() {
                *text = None;
            }
        }
        Effect::MayCastFromAmong { text, filter: _, .. } => {
            // Keep residual MV text; clear only when fully closed (filter closed + no text needed).
            let _ = text;
        }
        Effect::PutFromAmong { .. } | Effect::PutOntoBattlefield { .. } => {}
        // Look residuals (dig / put-from-among / reveal-top) keep `text` until typed.
        Effect::Look {
            text,
            count,
            anytime,
            ..
        } => {
            if count.is_some() || *anytime {
                *text = None;
            }
        }
        Effect::Reveal { text, .. }
        | Effect::Search { text, .. }
        | Effect::CounterSpell { text, .. } => {
            *text = None;
        }
        Effect::Becomes { text, change, .. } => {
            if !change.is_empty() {
                *text = None;
            }
        }
        Effect::Copy { text, what } => {
            if copy_emit_complete(what) {
                *text = None;
            }
        }
        Effect::BecomesCopy { text, subject, spec } => {
            if becomes_copy_emit_complete(subject.as_ref(), spec) {
                *text = None;
            }
        }
        Effect::Pump { text, power, toughness, x, .. } => {
            if pump_emit_complete(power, toughness, x.as_ref()) {
                *text = None;
            }
        }
        Effect::IfCast { text, effects, .. } => {
            strip_effects(effects);
            if teamwork_effects_emit_complete(effects) {
                *text = None;
            }
        }
        Effect::IfYouDo { effects, .. } => strip_effects(effects),
        _ => {}
    }
}

fn copy_emit_complete(what: &crate::ir::ObjectRef) -> bool {
    !matches!(what, crate::ir::ObjectRef::Filter { filter } if filter.text.as_deref() == Some(""))
}

fn becomes_copy_emit_complete(
    subject: Option<&crate::ir::ObjectRef>,
    spec: &crate::ir::CopySpec,
) -> bool {
    let _ = subject;
    !matches!(
        &spec.source,
        crate::ir::ObjectRef::Filter { filter } if filter.text.as_deref() == Some("")
    )
}

fn pump_emit_complete(
    power: &crate::ir::PumpAxis,
    toughness: &crate::ir::PumpAxis,
    x: Option<&crate::ir::XDef>,
) -> bool {
    use crate::ir::PumpAxis;
    let needs_x = matches!(power, PumpAxis::X { .. }) || matches!(toughness, PumpAxis::X { .. });
    if needs_x && x.is_none() {
        return false;
    }
    true
}

fn teamwork_effects_emit_complete(effects: &[Effect]) -> bool {
    if effects.is_empty() {
        return false;
    }
    !effects.iter().any(|e| {
        matches!(
            e,
            Effect::Clause { .. }
                | Effect::Continuous { text: Some(_), .. }
                | Effect::GrantAbility { text: Some(_), .. }
                | Effect::MayCastFromAmong { text: Some(_), .. }
                | Effect::Look { text: Some(_), .. }
                | Effect::Reveal { text: Some(_), .. }
                | Effect::Search { text: Some(_), .. }
                | Effect::CounterSpell { text: Some(_), .. }
                | Effect::Becomes { text: Some(_), .. }
                | Effect::BecomesCopy { text: Some(_), .. }
                | Effect::Copy { text: Some(_), .. }
        )
    })
}

/// Honest promotion gate (shared by CLI and corpus).
pub fn honest_ok(card: &CardOracle) -> Result<HonestReport> {
    let mut reasons = Vec::new();
    let compiled = match compile(card) {
        Ok(c) => c,
        Err(e) => {
            return Ok(HonestReport {
                ok: false,
                round_trip_ok: false,
                validate_ok: false,
                leftovers: vec![],
                reasons: vec![format!("compile:{e}")],
            });
        }
    };

    let validate_ok = validate(&compiled.graph).is_ok();
    if !validate_ok {
        reasons.push("validate_failed".into());
    }

    let back = decompile(&compiled.graph)?;
    let round_trip_ok = normalize_oracle(&back) == normalize_oracle(card);
    if !round_trip_ok {
        reasons.push("round_trip_mismatch".into());
    }

    let status = classify(&compiled, false);
    let leftovers = status.leftovers.clone();
    if matches!(status.class, FixtureClass::Skip) {
        for l in &leftovers {
            reasons.push(format!("leftover:{l}"));
        }
    }

    let stripped = strip_recoverable_text(&compiled.graph);
    let back_stripped = decompile(&stripped)?;
    let honest_rt = normalize_oracle(&back_stripped) == normalize_oracle(card);
    if !honest_rt {
        reasons.push("recoverable_text_required".into());
    }

    let ok = validate_ok
        && round_trip_ok
        && leftovers.is_empty()
        && honest_rt;

    Ok(HonestReport {
        ok,
        round_trip_ok,
        validate_ok,
        leftovers,
        reasons,
    })
}

#[cfg(test)]
#[path = "../tests_unit/honest.rs"]
mod tests;
