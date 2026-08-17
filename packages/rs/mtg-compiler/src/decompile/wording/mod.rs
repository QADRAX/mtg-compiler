//! Typed GameLine → oracle wording (no recoverable English required).
//!
//! Module map (keep new emit code in the right file — do not grow `mod.rs`):
//! - [`trigger`] — when/whenever + parametric `ObjectFilter` NPs
//! - [`effects`] — single `Effect` arms + effect sentences
//! - [`joins`] — then/and/sentence / may-you-do glue
//! - [`static_grant`] — aura/equip continuous + conditions
//! - [`keywords`] — CR keyword titles
//! - [`costs`] — activation CostCombo prefixes
//! - [`util`] — articles, capitalize, shared NP helpers

mod costs;
mod effects;
mod joins;
mod keywords;
mod static_grant;
mod trigger;
mod use_line;
mod util;

pub use keywords::{emit_keyword_line, emit_keyword_slug};
pub(crate) use use_line::emit_use_line;

#[cfg(test)]
pub(crate) use trigger::emit_trigger_event;

use crate::ir::{Ability, Effect, EventSubject, ReplacementEvent, Restriction};
use costs::{activation_prefix, emit_equip};
use effects::{emit_effects_sentence, emit_spell_effects};
use static_grant::{
    emit_condition, emit_enters_with_counters, emit_static_grants, emit_would_put_counters,
};
use trigger::{emit_spell_modal, emit_triggered, emit_triggered_modal};
use util::{
    mid_sentence_clause, must_attack_quote, short_source_name, source_is_legendary,
    source_nominative, source_noun,
};

/// Source permanent types for `this enchantment` / `this creature` phrasing.
#[derive(Debug, Clone, Copy, Default)]
pub struct EmitCtx<'a> {
    pub source_types: &'a [String],
    pub source_supertypes: &'a [String],
    pub source_subtypes: &'a [String],
    pub source_name: Option<&'a str>,
    pub grammatical_gender: Option<crate::ir::GrammaticalGender>,
}

/// True when this ability can be reconstructed without `oracleParagraph` / effect `text`.
pub fn can_emit_ability(a: &Ability, ctx: &EmitCtx<'_>) -> bool {
    match a {
        Ability::KeywordAbility { keyword } => emit_keyword_slug(keyword).is_some(),
        Ability::KeywordAbilities { keywords } => keywords
            .iter()
            .all(|k| emit_keyword_slug(k).is_some()),
        Ability::Unknown => false,
        _ => emit_ability(a, ctx).is_some(),
    }
}

/// Emit a list of abilities as oracle paragraphs (coalesces adjacent keywords).
pub fn emit_ability_list(abilities: &[Ability], ctx: &EmitCtx<'_>) -> Option<String> {
    let mut paras = Vec::new();
    for a in abilities {
        if let Ability::KeywordAbilities { keywords } = a {
            let slugs: Vec<&str> = keywords.iter().map(|s| s.as_str()).collect();
            paras.push(emit_keyword_line(&slugs)?);
            continue;
        }
        if let Ability::KeywordAbility { keyword } = a {
            paras.push(emit_keyword_slug(keyword)?);
            continue;
        }
        if let Some(p) = emit_ability(a, ctx) {
            paras.push(p);
        } else {
            return None;
        }
    }
    if paras.is_empty() {
        None
    } else {
        Some(paras.join("\n"))
    }
}

/// Emit one ability paragraph from typed IR.
pub fn emit_ability(a: &Ability, ctx: &EmitCtx<'_>) -> Option<String> {
    match a {
        Ability::KeywordAbility { keyword } => emit_keyword_slug(keyword),
        Ability::KeywordAbilities { keywords } => {
            let slugs: Vec<&str> = keywords.iter().map(|s| s.as_str()).collect();
            emit_keyword_line(&slugs)
        }
        Ability::Unknown => None,
        Ability::TriggeredAbility {
            name,
            when: Some(when),
            effects,
            condition: None,
            restrictions,
            modal: None,
            ..
        } if restrictions.is_empty()
            || restrictions.as_slice() == [Restriction::OncePerTurn]
            || restrictions.as_slice() == [Restriction::DoThisOnlyOncePerTurn] =>
        {
            if matches!(
                when.event,
                crate::ir::EventExpr::Atom {
                    event: crate::ir::Event::Enters {
                        who: crate::ir::EventSubject::Ref {
                            object: crate::ir::ObjectRef::Source
                        }
                    }
                }
            )
                && matches!(
                    effects.as_slice(),
                    [Effect::KeywordAction {
                        id,
                        subject: Some(crate::ir::ObjectRef::Source) | None,
                        optional: false,
                        ..
                    }] if id == "connive"
                )
            {
                let body = if source_is_legendary(ctx) {
                    let n = short_source_name(ctx)?;
                    let pron = source_nominative(ctx)?;
                    format!("When {n} enters, {pron} connives.")
                } else {
                    let noun = source_noun(ctx);
                    format!("When this {noun} enters, it connives.")
                };
                return Some(with_ability_name(name, body));
            }
            let mut body = emit_triggered(when, effects, ctx)?;
            if restrictions.as_slice() == [Restriction::OncePerTurn] {
                body = format!(
                    "{}. This ability triggers only once each turn.",
                    body.trim_end_matches('.')
                );
            } else if restrictions.as_slice() == [Restriction::DoThisOnlyOncePerTurn] {
                body = format!(
                    "{}. Do this only once each turn.",
                    body.trim_end_matches('.')
                );
            }
            Some(with_ability_name(name, body))
        }
        Ability::TriggeredAbility {
            name,
            when: Some(when),
            effects,
            condition: None,
            restrictions,
            modal: Some(modal),
            ..
        } if effects.is_empty() && restrictions.is_empty() => {
            let body = emit_triggered_modal(when, modal, ctx)?;
            Some(with_ability_name(name, body))
        }
        Ability::SpellAbility {
            effects: Some(fx),
            modal: None,
            ..
        } => emit_spell_effects(fx, ctx),
        Ability::SpellAbility {
            effects: None,
            modal: Some(modal),
            ..
        } => emit_spell_modal(modal, ctx),
        Ability::ActivatedAbility {
            name,
            costs: Some(costs),
            effects: Some(fx),
            limits,
            tags,
            activation,
            activate_reduction,
            ..
        } if can_emit_activated(limits.as_ref(), tags.as_ref())
            && activation.as_ref().is_none_or(|a| !a.has_unknown())
            && activate_reduction.as_ref().is_none_or(|r| {
                r.condition
                    .as_ref()
                    .is_none_or(|c| !c.has_unknown())
            }) =>
        {
            if tags
                .as_ref()
                .is_some_and(|t| t.iter().any(|x| x == "equip"))
            {
                return emit_equip(costs);
            }
            let body = emit_effects_sentence(fx, ctx)?;
            let prefix = activation_prefix(costs, ctx);
            let power_up = is_power_up(limits.as_ref(), tags.as_ref());
            let display_name = if power_up && name.is_none() {
                Some("Power-up".into())
            } else {
                name.clone()
            };
            let mut s = with_ability_name(&display_name, format!("{prefix}{body}"));
            if let Some(act) = activation {
                let instr = crate::compile::activation::emit_activate_only(act)?;
                s = format!("{}. {instr}.", s.trim_end_matches('.'));
            }
            if let Some(red) = activate_reduction {
                let suffix = emit_activate_reduction(red)?;
                s = format!("{}. {suffix}", s.trim_end_matches('.'));
            }
            if is_basic_land(ctx) && display_name.is_none() {
                s = format!("({s})");
            }
            Some(s)
        }
        Ability::StaticAbility {
            restrictions,
            effects,
            condition: None,
            ..
        } if effects.is_empty() && restrictions.as_slice() == [Restriction::MustAttack] => {
            if let Some(n) = ctx.source_name {
                let short = n.split(',').next().unwrap_or(n).trim();
                Some(format!("{short} attacks each combat if able."))
            } else {
                Some(must_attack_quote().to_string())
            }
        }
        Ability::StaticAbility {
            name,
            restrictions,
            effects,
            condition: None,
            ..
        } if restrictions.is_empty() && !effects.is_empty() => {
            if let [Effect::Enchant { filter }] = effects.as_slice() {
                // Oracle enchant lines omit the trailing period.
                return Some(with_ability_name(name, {
                    let ch = &filter.characteristics;
                    let head = if ch.types.len() >= 2 {
                        ch.types.join(" or ")
                    } else if let Some(st) = ch.subtypes.first() {
                        st.clone()
                    } else {
                        ch.types.first().cloned()?
                    };
                    if filter.context.controller == Some(crate::ir::ControllerRef::You) {
                        format!("Enchant {head} you control")
                    } else {
                        format!("Enchant {head}")
                    }
                }));
            }
            let body = emit_static_grants(effects, ctx)?;
            Some(with_ability_name(name, body))
        }
        Ability::ReplacementEffect {
            when: ReplacementEvent::WouldPutCounters { on },
            choices,
            effects,
            ..
        } if choices.is_empty() => emit_would_put_counters(on, effects, ctx),
        Ability::ReplacementEffect {
            when: ReplacementEvent::EntersBattlefield { who },
            choices,
            effects,
            ..
        } if choices.is_empty()
            && who == &EventSubject::source()
            && effects.as_slice() == [Effect::EntersTapped] =>
        {
            let noun = source_noun(ctx);
            Some(format!("This {noun} enters tapped."))
        }
        Ability::ReplacementEffect {
            when: ReplacementEvent::EntersBattlefield { who },
            choices,
            effects,
            ..
        } if choices.is_empty() && who == &EventSubject::source() => {
            emit_enters_with_counters(effects, ctx)
        }
        Ability::StaticAbility {
            name,
            restrictions,
            effects,
            condition: Some(cond),
            ..
        } if restrictions.is_empty() && !effects.is_empty() => {
            let body = emit_static_grants(effects, ctx)?;
            let cond_text = emit_condition(cond, ctx)?;
            let mid = mid_sentence_clause(body.trim_end_matches('.'));
            Some(with_ability_name(
                name,
                format!("As long as {cond_text}, {mid}."),
            ))
        }
        Ability::SagaChapter { chapter, effects, .. } => {
            let roman = saga_roman(*chapter)?;
            let body = emit_effects_sentence(effects, ctx)?;
            Some(format!("{roman} — {body}"))
        }
        _ => None,
    }
}

fn can_emit_activated(limits: Option<&crate::ir::AbilityLimits>, tags: Option<&Vec<String>>) -> bool {
    let tags_ok = match tags {
        None => true,
        Some(t) if t.is_empty() => true,
        Some(t) if t.iter().all(|x| x == "equip" || x == "power_up") => true,
        _ => false,
    };
    if !tags_ok {
        return false;
    }
    match limits {
        None => true,
        Some(l) => {
            // Power-up once limits are implicit (reminder stripped); no extra emit text.
            l.once_per_turn.is_none()
                && (l.power_up == Some(true) || l.power_up.is_none())
                && (l.once.is_none() || l.power_up == Some(true))
        }
    }
}

fn is_power_up(limits: Option<&crate::ir::AbilityLimits>, tags: Option<&Vec<String>>) -> bool {
    limits.and_then(|l| l.power_up) == Some(true)
        || tags.is_some_and(|t| t.iter().any(|x| x == "power_up"))
}

fn _timing_ok(timing: Option<&str>) -> bool {
    match timing {
        None => true,
        Some(t) => {
            let l = t.to_ascii_lowercase();
            l == "activate only as a sorcery"
                || l == "activate only during your turn"
                || l == "activate only once each turn"
                || l == "activate only during your turn and only once each turn"
                || l.starts_with("activate only if ")
        }
    }
}

fn saga_roman(chapter: i64) -> Option<&'static str> {
    Some(match chapter {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        5 => "V",
        6 => "VI",
        7 => "VII",
        8 => "VIII",
        9 => "IX",
        10 => "X",
        _ => return None,
    })
}

fn is_basic_land(ctx: &EmitCtx<'_>) -> bool {
    ctx.source_supertypes
        .iter()
        .any(|s| s.eq_ignore_ascii_case("Basic"))
        && ctx.source_types.iter().any(|t| t == "land")
}

fn with_ability_name(name: &Option<String>, body: String) -> String {
    match name {
        Some(n) if !n.is_empty() => format!("{n} — {body}"),
        _ => body,
    }
}

pub fn emit_payment_method(method: &str) -> Option<String> {
    crate::lexicon::display_payment_method(method).map(str::to_string)
}

/// `As an additional cost to cast this spell, discard a card or pay {M}.`
pub fn emit_additional_combo(combo: &crate::ir::CostCombo, ctx: &EmitCtx<'_>) -> Option<String> {
    costs::emit_additional_combo(combo, ctx)
}

/// `This spell costs {N} less to cast if …`
pub fn emit_cost_reduction(red: &crate::ir::CostReduction) -> String {
    match &red.condition {
        Some(cond) => {
            if let Some(phrase) = emit_reduction_condition(cond) {
                format!(
                    "This spell costs {} less to cast if {}.",
                    red.amount, phrase
                )
            } else {
                format!("This spell costs {} less to cast.", red.amount)
            }
        }
        None => format!("This spell costs {} less to cast.", red.amount),
    }
}

fn emit_activate_reduction(red: &crate::ir::CostReduction) -> Option<String> {
    match &red.condition {
        Some(cond) => {
            let phrase = emit_activate_reduction_condition(cond)?;
            Some(format!(
                "This ability costs {} less to activate if {}.",
                red.amount, phrase
            ))
        }
        None => Some(format!(
            "This ability costs {} less to activate.",
            red.amount
        )),
    }
}

fn emit_activate_reduction_condition(cond: &crate::ir::Condition) -> Option<String> {
    use crate::ir::{CondPred, Condition, NumPred};
    match cond {
        Condition::Atom {
            pred: CondPred::Targets { filter },
        } => match filter.characteristics.power {
            Some(NumPred::Lte { n })
                if filter.characteristics.types == ["creature"] && filter.selection.targeted =>
            {
                Some(format!("it targets a creature with power {n} or less"))
            }
            _ => None,
        },
        Condition::Unknown => None,
        _ => None,
    }
}

fn emit_reduction_condition(cond: &crate::ir::Condition) -> Option<String> {
    use crate::ir::{CondPred, Condition, ControllerRef};
    match cond {
        Condition::Atom {
            pred: CondPred::Controls { filter },
        } => {
            let you = matches!(
                filter.context.controller,
                Some(ControllerRef::You)
            );
            let typ = filter.characteristics.types.first()?;
            // Preserve title case for Vehicle / type words in oracle.
            let printed = if typ.eq_ignore_ascii_case("vehicle") {
                "Vehicle".to_string()
            } else {
                typ.clone()
            };
            if you {
                Some(format!("you control a {printed}"))
            } else {
                Some(format!("a {printed}"))
            }
        }
        Condition::Unknown => None,
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../tests_unit/decompile/wording.rs"]
mod tests;

