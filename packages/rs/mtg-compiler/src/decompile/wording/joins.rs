//! Effect-list joining (then / and / sentences / may-you-do).

use crate::ir::{
    CondPred, Condition, Effect, Event, EventExpr, Instant, Quantity, StepOrPhase, TriggerPred,
    TriggerTiming, TurnWhich, TurnWhose,
};

use super::effects::{emit_effect, emit_effect_parts, emit_object_ref};
use super::util::{capitalize_first, counter_phrase, ensure_sentence_period, lowercase_first, mid_sentence_clause};
use super::EmitCtx;

pub(crate) fn join_triggered_effects(effects: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    if looks_like_when_you_do(effects) {
        let rest = &effects[1..];
        let parts = emit_effect_parts(rest, ctx)?;
        let body = if looks_like_and_chain(rest) {
            join_effect_and(&parts)?
        } else {
            join_effect_parts(&parts)?
        };
        return Some(format!(
            "sacrifice it. When you do, {}.",
            lowercase_first(body.trim_end_matches('.'))
        ));
    }
    if looks_like_may_then_you_do(effects) {
        return join_may_then_you_do(effects, ctx);
    }
    let parts = emit_effect_parts(effects, ctx)?;
    if looks_like_put_counters_and(effects) {
        join_put_counters_abbreviated_and(effects, &parts, ctx)
    } else if looks_like_draw_then_discard_and_put(effects) {
        join_draw_then_discard_and_put(&parts)
    } else if looks_like_pump_and_gains(effects) {
        join_pump_and_gains(&parts)
    } else if looks_like_you_draw_and_lose(effects) {
        join_you_draw_and_lose(effects)
    } else if looks_like_then_chain(effects) {
        join_effect_parts(&parts)
    } else if looks_like_and_chain(effects) {
        join_effect_and(&parts)
    } else if looks_like_sentence_chain(effects) {
        join_trigger_sentences(&parts)
    } else {
        join_effect_parts(&parts)
    }
}

pub(crate) fn looks_like_may_then_you_do(fx: &[Effect]) -> bool {
    match fx {
        [
            Effect::May { .. },
            Effect::Conditional {
                condition:
                    Condition::Atom {
                        pred: CondPred::DidPrecedingMay,
                    },
                ..
            },
        ] => true,
        [Effect::May { .. }, Effect::DelayedTrigger { when, .. }] => {
            is_you_did_preceding_may(when)
        }
        _ => false,
    }
}

pub(crate) fn join_may_then_you_do(fx: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    let (may, link, effects) = match fx {
        [
            may @ Effect::May { .. },
            Effect::Conditional {
                condition:
                    Condition::Atom {
                        pred: CondPred::DidPrecedingMay,
                    },
                effects,
            },
        ] => (may, "If you do", effects),
        [may @ Effect::May { .. }, Effect::DelayedTrigger { when, effects }]
            if is_you_did_preceding_may(when) =>
        {
            (may, "When you do", effects)
        }
        _ => return None,
    };
    let may_s = emit_effect(may, ctx)?;
    // Prefer uncapitalized fragments so "If you do, draw…" stays mid-sentence.
    let parts = emit_effect_parts(effects, ctx)?;
    let payoff = if parts.len() == 1 {
        parts[0].clone()
    } else if looks_like_and_chain(effects) {
        join_effect_and(&parts)?
    } else if looks_like_then_chain(effects) {
        join_effect_parts(&parts)?
    } else {
        join_effect_sentences(&parts)?
    };
    Some(format!(
        "{}. {link}, {}.",
        may_s.trim_end_matches('.'),
        mid_sentence_clause(payoff.trim_end_matches('.'))
    ))
}

pub(crate) fn is_you_did_preceding_may(when: &TriggerPred) -> bool {
    matches!(
        when,
        TriggerPred {
            timing: TriggerTiming::When,
            event: EventExpr::Atom {
                event: Event::YouDidPrecedingMay,
            },
        }
    )
}

pub(crate) fn is_next_end_step_delayed(when: &TriggerPred) -> bool {
    matches!(
        when,
        TriggerPred {
            timing: TriggerTiming::At,
            event: EventExpr::Atom {
                event: Event::BeginningOf {
                    at: Instant::BeginningOf {
                        step: StepOrPhase::EndStep,
                        whose: TurnWhose::Active,
                        which: TurnWhich::Next,
                    },
                },
            },
        }
    )
}

pub(crate) fn looks_like_you_draw_and_lose(fx: &[Effect]) -> bool {
    matches!(
        fx,
        [
            Effect::DrawCards { amount: 1, .. },
            Effect::LoseLife {
                who: crate::ir::Recipient::You,
                ..
            }
        ]
    )
}

pub(crate) fn join_you_draw_and_lose(fx: &[Effect]) -> Option<String> {
    let [Effect::DrawCards { amount: 1, .. }, Effect::LoseLife { amount, who }] = fx else {
        return None;
    };
    if *who != crate::ir::Recipient::You {
        return None;
    }
    Some(format!("you draw a card and lose {amount} life."))
}

pub(crate) fn looks_like_pump_and_gains(fx: &[Effect]) -> bool {
    match fx {
        [Effect::Pump { duration: Some(d), .. }, Effect::GrantKeyword { .. }]
            if d.is_until_end_of_turn() =>
        {
            true
        }
        _ => false,
    }
}

pub(crate) fn join_pump_and_gains(parts: &[String]) -> Option<String> {
    // SUBJECT gets +N/+M until end of turn + SUBJECT gains KW until end of turn
    // → SUBJECT gets +N/+M and gains KW until end of turn
    let [pump, grant] = parts else {
        return None;
    };
    let pump_core = pump
        .trim_end_matches('.')
        .strip_suffix(" until end of turn")?;
    let (gain_verb, gains) = if let Some(rest) = grant
        .trim_end_matches('.')
        .strip_suffix(" until end of turn")
    {
        if let Some((_, g)) = rest.rsplit_once(" gains ") {
            ("gains", g)
        } else if let Some((_, g)) = rest.rsplit_once(" gain ") {
            ("gain", g)
        } else {
            return None;
        }
    } else {
        return None;
    };
    Some(format!(
        "{} and {gain_verb} {} until end of turn.",
        pump_core, gains
    ))
}

pub(crate) fn looks_like_put_counters_and(fx: &[Effect]) -> bool {
    matches!(
        fx,
        [Effect::PutCounters { .. }, Effect::PutCounters { .. }]
    )
}

pub(crate) fn join_put_counters_abbreviated_and(
    fx: &[Effect],
    parts: &[String],
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    match fx {
        [Effect::PutCounters {
            counter: c1,
            on: on1,
            quantity: Quantity::Fixed { amount: 1 },
        }, Effect::PutCounters {
            counter: c2,
            on: on2,
            quantity: Quantity::Fixed { amount: 1 },
        }] if on1 == on2 => {
            // put a +1/+1 counter and an indestructible counter on NAME
            let on_phrase = emit_object_ref(on1, ctx)?;
            Some(format!(
                "put {} and {} on {}.",
                counter_phrase(c1),
                counter_phrase(c2),
                on_phrase
            ))
        }
        _ => {
            // put A on X and B on Y
            let [a, b] = parts else {
                return None;
            };
            let b_tail = b
                .strip_prefix("put ")
                .or_else(|| b.strip_prefix("Put "))?;
            Some(format!(
                "{} and {}.",
                a.trim_end_matches('.'),
                b_tail.trim_end_matches('.')
            ))
        }
    }
}

pub(crate) fn looks_like_draw_then_discard_and_put(fx: &[Effect]) -> bool {
    matches!(
        fx,
        [
            Effect::DrawCards { .. },
            Effect::Discard { .. },
            Effect::PutCounters { .. }
        ]
    )
}

pub(crate) fn join_draw_then_discard_and_put(parts: &[String]) -> Option<String> {
    // draw a card, then discard a card and put a plan counter on …
    let [draw, discard, put] = parts else {
        return None;
    };
    Some(format!(
        "{}, then {} and {}.",
        draw.trim_end_matches('.'),
        lowercase_first(discard.trim_end_matches('.')),
        lowercase_first(put.trim_end_matches('.'))
    ))
}

pub(crate) fn looks_like_when_you_do(fx: &[Effect]) -> bool {
    matches!(
        fx,
        [Effect::SacrificeSelf, Effect::ReturnToHand { .. }]
            | [Effect::SacrificeSelf, Effect::ReturnToBattlefield { .. }]
            | [Effect::SacrificeSelf, Effect::Destroy { .. }]
            | [Effect::SacrificeSelf, Effect::Exile { .. }]
            | [Effect::SacrificeSelf, Effect::PutCounters { .. }]
            | [Effect::SacrificeSelf, Effect::GrantKeyword { .. }]
    )
}

pub(crate) fn join_effect_parts(parts: &[String]) -> Option<String> {
    match parts {
        [] => None,
        [one] => Some(ensure_sentence_period(one)),
        [first, second] => Some(format!(
            "{}, then {}.",
            first.trim_end_matches('.'),
            lowercase_first(second.trim_end_matches('.'))
        )),
        [first, mids @ .., last] => {
            let mut out = first.clone();
            for mid in mids {
                out.push(' ');
                out.push_str(&capitalize_first(mid.trim_end_matches('.')));
            }
            out.push_str(", then ");
            out.push_str(&lowercase_first(last.trim_end_matches('.')));
            out.push('.');
            Some(out)
        }
    }
}


pub(crate) fn join_effect_and(parts: &[String]) -> Option<String> {
    match parts {
        [a, b] => {
            let body = format!(
                "{} and {}",
                a.trim_end_matches('.'),
                lowercase_first(b.trim_end_matches('.'))
            );
            Some(ensure_sentence_period(&body))
        }
        [a, b, c] => {
            let body = format!(
                "{}, {}, and {}",
                a.trim_end_matches('.'),
                lowercase_first(b.trim_end_matches('.')),
                lowercase_first(c.trim_end_matches('.'))
            );
            Some(ensure_sentence_period(&body))
        }
        _ => join_effect_parts(parts),
    }
}

pub(crate) fn join_trigger_sentences(parts: &[String]) -> Option<String> {
    match parts {
        [] => None,
        [one] => Some(ensure_sentence_period(one)),
        many => {
            let mut out = String::new();
            for (i, p) in many.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                let piece = if i == 0 {
                    p.trim_end_matches('.').to_string()
                } else {
                    capitalize_first(p.trim_end_matches('.'))
                };
                out.push_str(&piece);
                out.push('.');
            }
            Some(out)
        }
    }
}

pub(crate) fn looks_like_then_chain(fx: &[Effect]) -> bool {
    matches!(
        fx,
        [
            Effect::CreateToken { .. },
            Effect::Pump { .. }
                | Effect::ModifyPt { .. }
                | Effect::GrantKeyword { .. }
        ] | [
            Effect::Exile { .. },
            Effect::ReturnToBattlefield { .. }
        ] | [Effect::DrawCards { .. }, Effect::PutOntoBattlefield { .. }]
    )
}

pub(crate) fn looks_like_and_chain(fx: &[Effect]) -> bool {
    matches!(
        fx,
        [Effect::PutCounters { .. }, Effect::DrawCards { .. }]
            | [Effect::KeywordAction { .. }, Effect::PutCounters { .. }]
            | [Effect::DrawCards { .. }, Effect::PutCounters { .. }]
            | [Effect::CreateToken { .. }, Effect::PutCounters { .. }]
            | [Effect::PutCounters { .. }, Effect::CreateToken { .. }]
            | [Effect::DrawCards { .. }, Effect::LoseLife { .. }]
            | [
                Effect::SacrificeSelf,
                Effect::DrawCards { .. },
                Effect::PutCounters { .. }
            ]
            | [Effect::SacrificeSelf, Effect::DrawCards { .. }]
            | [Effect::SacrificeSelf, Effect::CreateToken { .. }]
    )
}

pub(crate) fn looks_like_sentence_chain(fx: &[Effect]) -> bool {
    if let [
        Effect::Exile { .. },
        Effect::DelayedTrigger { when, effects },
    ] = fx
    {
        if is_next_end_step_delayed(when)
            && matches!(effects.as_slice(), [Effect::ReturnToBattlefield { .. }])
        {
            return true;
        }
    }
    matches!(
        fx,
        [Effect::PutCounters { .. }, Effect::Damage { .. }]
            | [Effect::PutCounters { .. }, Effect::Fight { .. }]
            | [Effect::PutCounters { .. }, Effect::KeywordAction { .. }]
            | [Effect::DrainOpponents { .. }, Effect::PutCounters { .. }]
            | [Effect::LoseLife { .. }, Effect::PutCounters { .. }]
            | [Effect::Attach { .. }, Effect::GrantKeyword { .. }]
            | [Effect::Attach { .. }, Effect::Untap { .. }]
            | [Effect::CounterSpell { .. }, Effect::CounterSpell { .. }]
            | [Effect::CounterSpell { .. }, Effect::IfCast { .. }]
            | [Effect::CreateToken { .. }, Effect::Attach { .. }]
            | [Effect::Copy { .. }, Effect::ChooseNewTargets { .. }]
            | [
                Effect::Copy { .. },
                Effect::ChooseNewTargets { .. },
                Effect::PutCounters { .. }
            ]
            | [Effect::Pump { .. }, Effect::ChooseNewTargets { .. }]
            | [
                Effect::Look { .. },
                Effect::MayCastFromAmong { .. },
                Effect::PutRestOnBottom { .. }
            ]
            | [
                Effect::Reveal { count: Some(_), .. },
                Effect::PutFromAmong { .. },
                Effect::PutRest { .. }
            ]
            | [
                Effect::Reveal { count: Some(_), .. },
                Effect::PutFromAmong { .. },
                Effect::IfCast { .. },
                Effect::PutRest { .. }
            ]
            | [Effect::Look { .. }, Effect::PutRestOnBottom { .. }]
            | [
                Effect::Look { .. },
                Effect::Look { .. },
                Effect::PutRestOnBottom { .. }
            ]
            | [
                Effect::Look { .. },
                Effect::Reveal { .. },
                Effect::PutRestOnBottom { .. }
            ]
            | [Effect::Exile { .. }, Effect::MayPlay { .. }]
            | [Effect::Look { .. }, Effect::Reveal { .. }]
            | [Effect::Reveal { .. }, Effect::PutRestOnBottom { .. }]
            | [Effect::Exile { .. }, Effect::IfCast { .. }]
            | [Effect::Destroy { .. }, Effect::IfCast { .. }]
            | [Effect::Exile { .. }, Effect::BecomesCopy { .. }]
            | [Effect::GrantKeyword { .. }, Effect::IfCast { .. }]
            | [Effect::Look { .. }, Effect::IfCast { .. }]
            | [
                Effect::Look { .. },
                Effect::IfCast { .. },
                Effect::PutRestOnBottom { .. }
            ]
            | [
                Effect::Look { .. },
                Effect::Reveal { .. },
                Effect::IfCast { .. },
                Effect::PutRestOnBottom { .. }
            ]
    )
}

pub(crate) fn join_effect_sentences(parts: &[String]) -> Option<String> {
    match parts {
        [] => None,
        [one] => Some(ensure_sentence_period(&capitalize_first(one))),
        many => {
            let joined = many
                .iter()
                .map(|p| ensure_sentence_period(&capitalize_first(p)))
                .collect::<Vec<_>>()
                .join(" ");
            Some(joined)
        }
    }
}
