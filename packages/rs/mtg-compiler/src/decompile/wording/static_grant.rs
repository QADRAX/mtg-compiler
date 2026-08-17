//! Static / aura / condition / enters-with-counters emit.

use crate::ir::{Effect, ObjectRef, Quantity};

use super::effects::{emit_effect, emit_effect_to, emit_effects_sentence};
use super::keywords::emit_keyword_slug;
use super::util::{
    capitalize_first, ensure_sentence_period, format_pt, get_verb, have_verb,
    lowercase_first, short_source_name, source_noun, starts_with_vowel_sound,
};
use super::EmitCtx;

pub(crate) fn emit_static_grants(effects: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    if let [e @ Effect::SpellsCostLess { .. }] = effects {
        let body = emit_effect(e, ctx)?;
        return Some(ensure_sentence_period(&capitalize_first(&body)));
    }
    if let [e @ Effect::AbilitiesCostLess { .. }] = effects {
        let body = emit_effect(e, ctx)?;
        return Some(ensure_sentence_period(&capitalize_first(&body)));
    }
    // Pacifism / Bonesplitter style: one subject, multiple grant fragments.
    if let [Effect::CantAttackOrBlock { to }] = effects {
        let subject = emit_effect_to(to, ctx)?;
        return Some(capitalize_first(&format!(
            "{subject} can't attack or block."
        )));
    }
    // Enchanted/equipped creature gets +N/+M [, has keywords…] [, and is …]
    let (subject, rest) = match effects.first() {
        Some(Effect::ModifyPt { to, power, toughness }) => {
            let subject = emit_effect_to(to, ctx)?;
            let pt = format_pt(*power, *toughness);
            let verb = get_verb(&subject);
            (subject, format!("{verb} {pt}"))
        }
        Some(Effect::GrantKeyword { to, keyword }) if effects.len() == 1 => {
            let subject = emit_effect_to(to, ctx)?;
            let kw = emit_keyword_slug(keyword)
                .map(|s| lowercase_first(&s))
                .unwrap_or_else(|| keyword.replace('_', " "));
            let verb = have_verb(&subject);
            return Some(capitalize_first(&format!("{subject} {verb} {kw}.")));
        }
        _ => {
            return emit_effects_sentence(effects, ctx);
        }
    };
    let mut body = rest;
    let mut has_keywords = false;
    let has_type_clause = false;
    for e in effects.iter().skip(1) {
        match e {
            Effect::GrantKeyword { keyword, to: t2 } => {
                let _ = emit_effect_to(t2, ctx)?;
                let kw = emit_keyword_slug(keyword)
                    .map(|s| lowercase_first(&s))
                    .unwrap_or_else(|| keyword.replace('_', " "));
                if has_keywords {
                    body.push_str(" and ");
                    body.push_str(&kw);
                } else if has_type_clause {
                    // Three-clause aura style: "gets +2/+2, has …, and is …"
                    body.push_str(", has ");
                    body.push_str(&kw);
                    has_keywords = true;
                } else {
                    body.push_str(" and has ");
                    body.push_str(&kw);
                    has_keywords = true;
                }
            }
            Effect::Unknown => return None,
            Effect::ModifyPt { .. } => return None,
            _ => {
                let frag = emit_effect(e, ctx)?;
                body.push_str(" and ");
                body.push_str(&lowercase_first(&frag));
            }
        }
    }
    Some(capitalize_first(&format!("{subject} {body}.")))
}

pub(crate) fn emit_would_put_counters(
    on: &crate::ir::ObjectFilter,
    effects: &[Effect],
    _ctx: &EmitCtx<'_>,
) -> Option<String> {
    let [Effect::ModifyPutCounters { bonus_per_kind: 1 }] = effects else {
        return None;
    };
    let np = crate::np::emit(on, crate::np::VerbNumber::Singular)?;
    Some(format!(
        "If you would put one or more counters on {np}, put that many plus one of each of those kinds of counters on that permanent instead."
    ))
}

pub(crate) fn emit_enters_with_counters(effects: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    let [Effect::PutCounters {
        counter,
        on: ObjectRef::Source,
        quantity: Quantity::Fixed { amount: 1 },
    }] = effects
    else {
        return None;
    };
    let subject = short_source_name(ctx)?;
    let article = if starts_with_vowel_sound(counter) {
        "an"
    } else {
        "a"
    };
    // Cap America–style: "Captain America enters with a shield counter on him."
    Some(format!(
        "{subject} enters with {article} {counter} counter on him."
    ))
}

pub(crate) fn emit_condition(cond: &crate::ir::Condition, ctx: &EmitCtx<'_>) -> Option<String> {
    use crate::ir::{CondPred, Condition, ControllerRef, ObjectRef, PlayerSubject};
    match cond {
        Condition::Atom {
            pred: CondPred::Controls { filter },
        } if filter.context.controller == Some(ControllerRef::You) => {
            let mut controlled = filter.clone();
            controlled.context.controller = None;
            let noun = crate::np::emit(&controlled, crate::np::VerbNumber::Singular)?;
            Some(format!("you control {noun}"))
        }
        Condition::Atom {
            pred: CondPred::HasCounter {
                counter,
                on: ObjectRef::Source,
            },
        } => {
            let subject = short_source_name(ctx)?;
            Some(format!("{subject} has a {counter} counter on him"))
        }
        Condition::Atom {
            pred: CondPred::LeavesBattlefield {
                who: ObjectRef::Source,
            },
        } => Some(format!("this {} leaves the battlefield", source_noun(ctx))),
        Condition::Atom {
            pred:
                CondPred::HasCastThisTurn {
                    who: PlayerSubject::Opponent,
                    ..
                },
        } => Some("an opponent has cast a spell this turn".into()),
        Condition::Or { parts } => {
            let bits: Option<Vec<_>> = parts.iter().map(|p| emit_condition(p, ctx)).collect();
            Some(bits?.join(" or "))
        }
        Condition::And { parts } => {
            let bits: Option<Vec<_>> = parts.iter().map(|p| emit_condition(p, ctx)).collect();
            Some(bits?.join(" and "))
        }
        _ => None,
    }
}
