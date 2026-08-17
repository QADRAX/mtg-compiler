//! Single-effect emit + effect-part lists.

use crate::ir::{
    Ability, AsPermanent, CharacteristicKey, CopyExcept, CopySpec, Count, Duration, Effect,
    EffectTo, ObjectFilter, ObjectKind, ObjectRef, PumpAxis, Quantity, Recipient, Restriction,
    SpendRestriction, Target, TypeChange, XDef,
};

use super::costs::emit_action_combo;
use super::joins::{
    is_next_end_step_delayed, is_you_did_preceding_may, join_draw_then_discard_and_put,
    join_effect_and, join_effect_parts, join_effect_sentences, join_may_then_you_do,
    join_pump_and_gains, join_put_counters_abbreviated_and, join_trigger_sentences,
    join_you_draw_and_lose, looks_like_and_chain, looks_like_draw_then_discard_and_put,
    looks_like_may_then_you_do, looks_like_pump_and_gains, looks_like_put_counters_and,
    looks_like_sentence_chain, looks_like_then_chain, looks_like_you_draw_and_lose,
};
use super::keywords::emit_keyword_slug;
use super::util::{
    capitalize_first, color_phrase, counter_phrase, format_pt, format_pt_half, get_verb, have_verb,
    join_with_list, lowercase_first, mid_sentence_clause, must_attack_quote, short_source_name,
    source_is_legendary, source_nominative, source_noun, source_possessive,
};
use super::EmitCtx;
use super::emit_ability;
use crate::ir::{CondPred, Condition, Span};

/// Emit a duration, using source characteristics for “until this Aura/enchantment leaves…”.
fn emit_span(d: &Span, ctx: &EmitCtx<'_>) -> Option<String> {
    match d {
        Span::AsLongAs {
            condition:
                Condition::Atom {
                    pred:
                        CondPred::LeavesBattlefield {
                            who: ObjectRef::Source,
                        },
                },
        } => Some(format!(
            "until this {} leaves the battlefield",
            source_noun(ctx)
        )),
        _ => d.emit_english(),
    }
}

pub(crate) fn emit_effects_sentence(fx: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    if looks_like_may_then_you_do(fx) {
        return join_may_then_you_do(fx, ctx).map(|s| capitalize_first(&s));
    }
    let parts = emit_effect_parts(fx, ctx)?;
    // Create-then-pump (and similar) preserve oracle "then" joining.
    if looks_like_put_counters_and(fx) {
        join_put_counters_abbreviated_and(fx, &parts, ctx).map(|s| capitalize_first(&s))
    } else if looks_like_draw_then_discard_and_put(fx) {
        join_draw_then_discard_and_put(&parts).map(|s| capitalize_first(&s))
    } else if looks_like_pump_and_gains(fx) {
        join_pump_and_gains(&parts).map(|s| capitalize_first(&s))
    } else if looks_like_you_draw_and_lose(fx) {
        join_you_draw_and_lose(fx).map(|s| capitalize_first(&s))
    } else if looks_like_then_chain(fx) {
        let joined = join_effect_parts(&parts)?;
        Some(capitalize_first(&joined))
    } else if looks_like_and_chain(fx) {
        let joined = join_effect_and(&parts)?;
        Some(capitalize_first(&joined))
    } else if looks_like_sentence_chain(fx) {
        join_trigger_sentences(&parts).map(|s| capitalize_first(&s))
    } else {
        // Spell/activated bodies are usually separate sentences, not "then".
        join_effect_sentences(&parts)
    }
}

pub(crate) fn emit_effect_parts(effects: &[Effect], ctx: &EmitCtx<'_>) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    let mut i = 0;
    while i < effects.len() {
        if let Effect::GrantKeyword { to, .. } = &effects[i] {
            let mut kws = Vec::new();
            let subject_to = to.clone();
            while i < effects.len() {
                match &effects[i] {
                    Effect::GrantKeyword { keyword, to: t2 } if t2 == &subject_to => {
                        let kw = emit_keyword_slug(keyword)
                            .map(|s| lowercase_first(&s))
                            .unwrap_or_else(|| keyword.replace('_', " "));
                        kws.push(kw);
                        i += 1;
                    }
                    _ => break,
                }
            }
            let subject = emit_effect_to(&subject_to, ctx)?;
            let verb = if have_verb(&subject) == "have" {
                "gain"
            } else {
                "gains"
            };
            parts.push(format!(
                "{subject} {verb} {} until end of turn",
                join_with_list(&kws)
            ));
            continue;
        }
        parts.push(emit_effect(&effects[i], ctx)?);
        i += 1;
    }
    Some(parts)
}

pub(crate) fn emit_effect(e: &Effect, ctx: &EmitCtx<'_>) -> Option<String> {
    match e {
        Effect::CreateToken {
            quantity,
            token_blueprint: Some(bp),
        } => emit_create_token(quantity.as_ref(), bp),
        Effect::ChooseOne { arms } => emit_choose_one(arms, ctx),
        Effect::CreateToken {
            token_blueprint: None,
            ..
        } => None,
        Effect::PutCounters {
            counter,
            on,
            quantity,
        } => emit_put_counters(counter, on, quantity, ctx),
        Effect::DrawCards {
            amount,
            quantity: None,
            who,
        } => {
            let verb = match *amount {
                1 => "draw a card".to_string(),
                2 => "draw two cards".into(),
                3 => "draw three cards".into(),
                4 => "draw four cards".into(),
                -1 => "draw X cards".into(),
                n if n > 0 => format!("draw {n} cards"),
                _ => return None,
            };
            match who {
                None | Some(Recipient::You) => Some(verb),
                Some(r) => {
                    let who = r.emit_who()?;
                    let rest = verb.strip_prefix("draw ")?;
                    Some(format!("{who} draws {rest}"))
                }
            }
        },
        Effect::DrawCards {
            amount: 1,
            quantity:
                Some(Quantity::ForEach {
                    count: Count::DiscardedThisTurn,
                }),
            who: None | Some(Recipient::You),
        } => Some("draw a card for each card you've discarded this turn".into()),
        Effect::DrawCards {
            amount: 1,
            quantity: Some(Quantity::ForEach {
                count: Count::Objects { filter },
            }),
            who: None | Some(Recipient::You),
        } if filter.characteristics.types == ["artifact"]
            && matches!(
                filter.context.controller,
                Some(crate::ir::ControllerRef::You) | None
            ) =>
        {
            Some("draw a card for each artifact you control".into())
        },
        Effect::DrawCards {
            quantity: Some(_), ..
        } => None,
        Effect::GainLife { amount } => Some(format!("you gain {amount} life")),
        Effect::AddMana {
            mana,
            x,
            spend_only,
            cant_spend_to,
        } => emit_add_mana(mana, x.as_ref(), spend_only.as_ref(), cant_spend_to.as_ref(), ctx),
        Effect::Mill { amount } => Some(match *amount {
            1 => "mill a card".into(),
            2 => "mill two cards".into(),
            3 => "mill three cards".into(),
            4 => "mill four cards".into(),
            5 => "mill five cards".into(),
            n if n > 1 => format!("mill {n} cards"),
            _ => return None,
        }),
        Effect::Destroy { filter } => Some(format!("destroy {}", np_filter(filter)?)),
        Effect::Exile { filter, duration } => {
            let mut s = format!("exile {}", np_filter(filter)?);
            if let Some(d) = duration {
                s.push(' ');
                s.push_str(&emit_span(d, ctx)?);
            }
            Some(s)
        }
        Effect::Pump {
            power,
            toughness,
            on,
            x,
            duration,
        } => {
            let subj = emit_object_ref(on, ctx)?;
            let pt = format_pump_axes(power, toughness)?;
            let verb = get_verb(&subj);
            let mut s = format!("{subj} {verb} {pt}");
            if duration.as_ref().is_some_and(|d| d.is_until_end_of_turn()) {
                s.push_str(" until end of turn");
            }
            if let Some(xdef) = x {
                let where_s = emit_xdef_where(xdef, ctx)?;
                s.push_str(", where X is ");
                s.push_str(&where_s);
            }
            Some(s)
        }
        Effect::GrantKeyword { keyword, to } => {
            let subject = emit_effect_to(to, ctx)?;
            let kw = emit_keyword_slug(keyword)
                .map(|s| lowercase_first(&s))
                .unwrap_or_else(|| keyword.replace('_', " "));
            let verb = if have_verb(&subject) == "have" {
                "gain"
            } else {
                "gains"
            };
            Some(format!("{subject} {verb} {kw} until end of turn"))
        }
        Effect::GrantAbility {
            to,
            abilities,
            duration,
        } => {
            let subject = emit_effect_to(to, ctx)?;
            let quoted = emit_granted_ability_quote(abilities, ctx)?;
            let body = format!("{subject} gains \"{quoted}\"");
            if duration.as_ref().is_some_and(|d| d.is_until_end_of_turn()) {
                Some(format!("{body} until end of turn"))
            } else {
                Some(body)
            }
        }
        Effect::ModifyPt {
            power,
            toughness,
            to,
        } => {
            let subject = emit_effect_to(to, ctx)?;
            let pt = format_pt(*power, *toughness);
            let verb = get_verb(&subject);
            Some(format!("{subject} {verb} {pt}"))
        }
        Effect::CantAttackOrBlock { to } => {
            let subject = emit_effect_to(to, ctx)?;
            Some(format!("{subject} can't attack or block"))
        }
        Effect::SacrificeSelf => {
            if ctx.source_types.iter().any(|t| t == "enchantment") {
                Some("sacrifice it".into())
            } else {
                let noun = source_noun(ctx);
                Some(format!("sacrifice this {noun}"))
            }
        }
        Effect::ReturnToBattlefield { what, tapped } => {
            let what_s = what.emit_short().or_else(|| emit_object_ref(what, ctx))?;
            let mut s = format!("return {what_s} to the battlefield");
            if *tapped {
                s.push_str(" tapped");
            }
            s.push_str(" under its owner's control");
            Some(s)
        }
        Effect::Discard {
            your_hand: true, ..
        } => Some("discard your hand".into()),
        Effect::Discard {
            amount: 1,
            your_hand: false,
            who: Some(who),
        } => Some(format!("{} discards a card", who.emit_who()?)),
        Effect::Discard {
            amount: 1,
            your_hand: false,
            who: None,
        } => Some("discard a card".into()),
        Effect::Discard {
            amount: n,
            your_hand: false,
            who: None,
        } => Some(match *n {
            2 => "discard two cards".into(),
            3 => "discard three cards".into(),
            n => format!("discard {n} cards"),
        }),
        Effect::May {
            action: Some(action),
            effects: None,
        } => Some(format!("you may {}", emit_action_combo(action, ctx)?)),
        Effect::May {
            action: None,
            effects: Some(fx),
        } => {
            let inner = emit_effects_sentence(fx, ctx)?;
            Some(format!(
                "you may {}",
                super::util::lowercase_first(inner.trim_end_matches('.'))
            ))
        }
        Effect::May { .. } => None,
        Effect::Conditional { condition, effects } => {
            let condition = match condition {
                Condition::Atom {
                    pred: CondPred::DidPrecedingMay,
                } => "you do".to_string(),
                _ => super::static_grant::emit_condition(condition, ctx)?,
            };
            let body = emit_effects_sentence(effects, ctx)?;
            Some(format!(
                "If {condition}, {}",
                mid_sentence_clause(body.trim_end_matches('.'))
            ))
        }
        Effect::DelayedTrigger { when, effects }
            if is_next_end_step_delayed(when)
                && matches!(effects.as_slice(), [Effect::ReturnToBattlefield { .. }]) =>
        {
            let [return_effect] = effects.as_slice() else {
                unreachable!();
            };
            let mut body = emit_effect(return_effect, ctx)?;
            body.push_str(" at the beginning of the next end step");
            Some(body)
        }
        Effect::DelayedTrigger { when, effects } if is_you_did_preceding_may(when) => {
            let body = emit_effects_sentence(effects, ctx)?;
            Some(format!(
                "When you do, {}",
                mid_sentence_clause(body.trim_end_matches('.'))
            ))
        }
        Effect::DelayedTrigger { when, effects } => {
            super::trigger::emit_triggered(when, effects, ctx)
        }
        Effect::GainControl { filter, duration } => Some(format!(
            "gain control of {} {}",
            np_filter(filter)?,
            emit_span(duration, ctx)?
        )),
        Effect::CantBeBlocked { subject } => {
            Some(format!("{} can't be blocked", subject.emit_short()?))
        }
        Effect::IfCast {
            when,
            effects,
            instead,
        } => {
            // WSTN-style: “… instead if this spell was cast using teamwork”
            if *instead {
                if let (
                    crate::ir::CastCondition::AdditionalPaid { id },
                    [Effect::CounterSpell {
                        what,
                        unless_pays: Some(mana),
                    }],
                ) = (when, effects.as_slice())
                {
                    if id == "teamwork" {
                        let w = emit_object_ref(what, ctx)?;
                        return Some(format!(
                            "counter {w} unless its controller pays {mana} instead if this spell was cast using teamwork"
                        ));
                    }
                }
            }
            let paid = match when {
                crate::ir::CastCondition::AdditionalPaid { id } => crate::lexicon::emit_paid(id)?,
                _ => return None,
            };
            let body = match effects.as_slice() {
                [Effect::GrantKeyword { keyword, to }] => {
                    let subject = emit_effect_to(to, ctx)?;
                    let kw = emit_keyword_slug(keyword)
                        .map(|s| lowercase_first(&s))
                        .unwrap_or_else(|| keyword.replace('_', " "));
                    // Teamwork follow-up often prints "also gains".
                    Some(format!("{subject} also gains {kw} until end of turn"))
                }
                _ => {
                    let parts = emit_effect_parts(effects, ctx)?;
                    Some(join_with_list(&parts))
                }
            }?;
            let body = if *instead {
                if matches!(effects.as_slice(), [Effect::PutFromAmong { .. }]) {
                    format!("{body} instead")
                } else {
                    format!("instead {body}")
                }
            } else {
                body
            };
            Some(format!("If this spell was cast {paid}, {body}"))
        }
        Effect::BecomesCopy { subject, spec } => emit_becomes_copy(subject.as_ref(), spec, ctx),
        Effect::Becomes {
            subject,
            change,
            duration,
        } => emit_becomes(subject.as_ref(), change, duration.as_ref(), ctx),
        Effect::Continuous {
            mods, condition, ..
        } => emit_continuous_mods(mods, condition.as_ref()),
        Effect::MayCastFromAmong {
            optional,
            without_paying_mana_cost,
            filter,
        } => {
            let f = match filter.kind {
                crate::ir::ObjectKind::Spell
                    if filter.characteristics.is_empty()
                        && filter.context.is_empty()
                        && filter.selection.is_empty()
                        && filter.any_of.is_none() =>
                {
                    "a spell".to_string()
                }
                _ => np_filter(filter)?,
            };
            let mut s = if *optional {
                format!("you may cast {f} from among them")
            } else {
                format!("cast {f} from among them")
            };
            if *without_paying_mana_cost {
                s.push_str(" without paying its mana cost");
            }
            Some(s)
        }
        Effect::PutFromAmong {
            filter,
            zone: crate::ir::Zone::Battlefield,
            optional,
            quantity,
        } => {
            let f = match quantity {
                Some(crate::ir::QuantitySpec::OneOrMore) => {
                    let mut tip = filter.clone();
                    tip.selection.quantity = None;
                    tip.context.bare_plural = true;
                    // Force plural card head without article.
                    if matches!(tip.kind, crate::ir::ObjectKind::Card)
                        && tip.characteristics.types.as_slice() == ["creature"]
                    {
                        "any number of creature cards".to_string()
                    } else {
                        let plural = crate::np::emit(&tip, crate::np::VerbNumber::Plural)
                            .or_else(|| np_filter(filter))?;
                        let plural = plural
                            .strip_prefix("a ")
                            .or_else(|| plural.strip_prefix("an "))
                            .unwrap_or(&plural);
                        format!("any number of {plural}")
                    }
                }
                _ => {
                    let f = np_filter(filter)?;
                    if f.starts_with("a ") || f.starts_with("an ") {
                        f
                    } else {
                        format!("a {f}")
                    }
                }
            };
            let qty = f;
            if *optional {
                Some(format!(
                    "you may put {qty} from among them onto the battlefield"
                ))
            } else {
                Some(format!("put {qty} from among them onto the battlefield"))
            }
        }
        Effect::PutFromAmong {
            filter,
            zone: crate::ir::Zone::Hand,
            optional,
            quantity: None,
        } => {
            let f = np_filter(filter)?;
            let qty = if f.starts_with("a ") || f.starts_with("an ") {
                f
            } else {
                format!("a {f}")
            };
            if *optional {
                Some(format!(
                    "you may put {qty} from among those cards into your hand"
                ))
            } else {
                Some(format!("put {qty} from among those cards into your hand"))
            }
        }
        Effect::PutRest {
            zone: crate::ir::Zone::Graveyard,
        } => Some("Put the rest into your graveyard".into()),
        Effect::PutOntoBattlefield {
            filter,
            from: crate::ir::Zone::Hand,
            optional,
            tapped,
        } => {
            let f = np_filter(filter)?;
            let art = if f.starts_with("a ") || f.starts_with("an ") {
                f
            } else {
                format!("a {f}")
            };
            let mut s = if *optional {
                format!("you may put {art} from your hand onto the battlefield")
            } else {
                format!("put {art} from your hand onto the battlefield")
            };
            if *tapped {
                s.push_str(" tapped");
            }
            Some(s)
        }
        Effect::Sacrifice {
            filter,
            who: Some(who),
        } => Some(format!(
            "{} sacrifices {}",
            who.emit_who()?,
            np_filter(filter)?
        )),
        Effect::Sacrifice { filter, who: None } => {
            Some(format!("sacrifice {}", np_filter(filter)?))
        }
        Effect::ReturnToHand { what, from } => {
            let f = match (what, from) {
                (ObjectRef::Source, crate::ir::Zone::Graveyard) => "this card".to_string(),
                _ => emit_object_ref(what, ctx)?,
            };
            match from {
                crate::ir::Zone::Graveyard => {
                    Some(format!("return {f} from your graveyard to your hand"))
                }
                crate::ir::Zone::Battlefield => Some(format!("return {f} to its owner's hand")),
                _ => None,
            }
        }
        Effect::Copy { what } => {
            let w = emit_copy_what(what, ctx)?;
            Some(format!("copy {w}"))
        }
        Effect::ChooseNewTargets { optional, for_what } => {
            let what = for_what.as_deref().unwrap_or("the copy");
            if *optional {
                Some(format!("you may choose new targets for {what}"))
            } else {
                Some(format!("choose new targets for {what}"))
            }
        }
        Effect::SpellsCostLess {
            spells,
            amount,
            this_turn,
        } => {
            let mut s = format!("{spells} cost {amount} less to cast");
            if *this_turn {
                s.push_str(" this turn");
            }
            Some(s)
        }
        Effect::AbilitiesCostLess {
            amount,
            sources,
            ability_tags,
            other,
        } => {
            let tag_label = if ability_tags.iter().any(|t| t == "power_up") {
                "Power-up"
            } else if ability_tags.is_empty() {
                "Activated"
            } else {
                return None;
            };
            let np = np_filter(sources)?;
            let of_phrase = if *other {
                format!("other {np}")
            } else {
                np
            };
            Some(format!(
                "{tag_label} abilities of {of_phrase} cost {amount} less to activate"
            ))
        }
        Effect::Tap { filter } => {
            if filter.characteristics.types.as_slice() == ["creature"]
                && filter.context.status.as_slice() == ["enchanted"]
                && filter.context.controller.is_none()
                && filter.selection.is_empty()
            {
                Some("tap enchanted creature".into())
            } else {
                Some(format!("tap {}", np_filter(filter)?))
            }
        }
        Effect::Untap { what } => Some(format!("untap {}", emit_object_ref(what, ctx)?)),
        Effect::Fight { subject, filter } => {
            let filter = np_filter(filter)?;
            if filter.is_empty() {
                return None;
            }
            let subj = match subject.as_ref() {
                Some(ObjectRef::Source) => source_nominative(ctx),
                Some(ObjectRef::Filter { filter: f })
                    if f.kind == crate::ir::ObjectKind::Source =>
                {
                    short_source_name(ctx)
                }
                Some(s) => emit_object_ref(s, ctx).or_else(|| s.emit_short()),
                None => None,
            };
            match subj {
                Some(s) if !s.is_empty() => Some(format!("{s} fights {filter}")),
                _ => Some(format!("fight {filter}")),
            }
        }
        Effect::EntersTapped => {
            let noun = source_noun(ctx);
            Some(format!("this {noun} enters tapped"))
        }
        Effect::Enchant { filter } => {
            // Oracle enchant lines omit the indefinite article: `Enchant creature`.
            let ch = &filter.characteristics;
            let head = if ch.types.len() >= 2 {
                ch.types.join(" or ")
            } else if let Some(st) = ch.subtypes.first() {
                st.clone()
            } else {
                ch.types.first().cloned()?
            };
            if filter.context.controller == Some(crate::ir::ControllerRef::You) {
                Some(format!("Enchant {head} you control"))
            } else {
                Some(format!("Enchant {head}"))
            }
        }
        Effect::KeywordAction {
            id,
            amount,
            subject,
            optional,
        } => {
            if id == "connive" {
                let subj = match subject.as_ref() {
                    None => "you".to_string(),
                    Some(ObjectRef::Source) => source_nominative(ctx)?,
                    Some(r) => emit_object_ref(r, ctx)?,
                };
                return Some(if *optional {
                    if subject.is_none() {
                        "you may connive".into()
                    } else {
                        format!("you may have {subj} connive")
                    }
                } else if subject.is_none() {
                    "connive".into()
                } else {
                    format!("{subj} connives")
                });
            }
            crate::lexicon::keyword_actions::emit(
                id,
                &crate::lexicon::keyword_actions::KeywordActionArgs {
                    amount: *amount,
                    subject: subject.as_ref(),
                    optional: *optional,
                },
            )
        }
        Effect::PutRestOnBottom { random: false } => {
            Some("put the rest on the bottom of your library in any order".into())
        }
        Effect::PutRestOnBottom { random: true } => {
            Some("put the rest on the bottom of your library in a random order".into())
        }
        Effect::MayPlay {
            what,
            duration: Some(d),
        } if d.is_until_your_next_turn() => {
            let w = emit_object_ref(what, ctx)?;
            Some(format!("until the end of your next turn, you may play {w}"))
        }
        Effect::MayPlay {
            what,
            duration: Some(d),
        } if d.is_until_end_of_turn() => {
            let w = emit_object_ref(what, ctx)?;
            Some(format!("you may play {w} this turn"))
        }
        Effect::MayPlay {
            what,
            duration: None,
        } => {
            let w = emit_object_ref(what, ctx)?;
            Some(format!("you may play {w}"))
        }
        Effect::Look {
            zone,
            count,
            anytime,
        } => emit_look(*zone, *count, *anytime),
        Effect::Reveal {
            filter,
            count,
            to_hand,
            optional,
        } => {
            if let Some(n) = count {
                let cards = match *n {
                    1 => "card".to_string(),
                    8 => "eight cards".to_string(),
                    6 => "six cards".to_string(),
                    other => format!("{other} cards"),
                };
                return Some(format!("Reveal the top {cards} of your library"));
            }
            let np = np_filter(filter)?;
            let mut s = if *optional {
                format!("you may reveal {np} from among them")
            } else {
                format!("reveal {np} from among them")
            };
            if *to_hand {
                s.push_str(" and put it into your hand");
            }
            Some(s)
        }
        Effect::Search {
            zone: _,
            filter,
            put,
            shuffle,
        } => {
            let f = np_filter(filter)?;
            let mut s = format!("search your library for {f}");
            match put {
                crate::ir::SearchPut::Battlefield { tapped: true } => {
                    s.push_str(", put it onto the battlefield tapped");
                }
                crate::ir::SearchPut::Battlefield { tapped: false } => {
                    s.push_str(", put it onto the battlefield");
                }
                crate::ir::SearchPut::Hand => {
                    s.push_str(", put it into your hand");
                }
            }
            if *shuffle {
                s.push_str(", then shuffle");
            }
            Some(s)
        }
        Effect::CounterSpell { what, unless_pays } => {
            let what = match what {
                ObjectRef::Target { filter }
                    if filter.kind == crate::ir::ObjectKind::Spell
                        && filter.characteristics.is_empty()
                        && filter.context.is_empty() =>
                {
                    "target spell".into()
                }
                _ => emit_object_ref(what, ctx)?,
            };
            let mut s = format!("counter {what}");
            if let Some(m) = unless_pays {
                s.push_str(&format!(" unless its controller pays {m}"));
            }
            Some(s)
        }
        Effect::DrainOpponents { amount } => Some(format!(
            "each opponent loses {amount} life and you gain {amount} life"
        )),
        Effect::LoseLife { amount, who } => {
            Some(format!("{} loses {amount} life", who.emit_who()?))
        }
        Effect::TransformPermanent => {
            let name = short_source_name(ctx)?;
            Some(format!("Transform {name}"))
        }
        Effect::Attach { to } => {
            if to == "target_creature_you_control" {
                Some("attach it to target creature you control".into())
            } else if to == "target_creature" {
                Some("attach it to target creature".into())
            } else if !to.is_empty() && to.len() <= 120 {
                // Full attach phrase already stored (`up to one target Equipment…`).
                Some(format!("attach {to}"))
            } else {
                None
            }
        }
        Effect::Damage {
            amount,
            x: None,
            targets,
            recipients,
            dealer,
        } if targets.is_empty() && !recipients.is_empty() => {
            emit_damage_recipients(*amount, recipients, dealer.as_ref(), ctx)
        }
        Effect::Damage {
            amount: _,
            x: Some(xdef),
            targets,
            recipients,
            dealer,
        } if targets.is_empty() && recipients.len() == 1 => {
            if let Some(who) = recipients[0].emit_who() {
                let name = emit_damage_dealer(dealer.as_ref(), ctx)?;
                if matches!(xdef, XDef::GreatestAmong { .. }) {
                    let where_s = emit_xdef_where(xdef, ctx)?;
                    return Some(format!(
                        "{name} deals X damage to {who}, where X is {where_s}"
                    ));
                }
                let amt = emit_damage_x_amount(xdef, dealer.as_ref(), ctx)?;
                return Some(format!("{name} deals {amt} to {who}"));
            }
            None
        }
        Effect::Damage {
            amount: _,
            x: Some(xdef),
            targets,
            recipients,
            dealer,
        } if recipients.is_empty() => {
            if let [Target::Target { filter }] = targets.as_slice() {
                if filter.any_target == Some(true) {
                    let name = emit_damage_dealer(dealer.as_ref(), ctx)?;
                    let target_phrase = if filter.other {
                        "any other target"
                    } else {
                        "any target"
                    };
                    if matches!(xdef, XDef::GreatestAmong { .. }) {
                        let where_s = emit_xdef_where(xdef, ctx)?;
                        return Some(format!(
                            "{name} deals X damage to {target_phrase}, where X is {where_s}"
                        ));
                    }
                    let amt = emit_damage_x_amount(xdef, dealer.as_ref(), ctx)?;
                    return Some(format!("{name} deals {amt} to {target_phrase}"));
                }
            }
            None
        }
        Effect::Damage {
            amount,
            x: None,
            targets,
            recipients,
            dealer,
        } if recipients.is_empty() => {
            if let [Target::Target { filter }] = targets.as_slice() {
                if filter.any_target == Some(true) {
                    let name = emit_damage_dealer(dealer.as_ref(), ctx)?;
                    let target_phrase = if filter.other {
                        "any other target"
                    } else {
                        "any target"
                    };
                    return Some(format!("{name} deals {amount} damage to {target_phrase}"));
                }
                if !filter.np.is_empty_match() {
                    let name = emit_damage_dealer(dealer.as_ref(), ctx)?;
                    let target_phrase = np_filter(&filter.np)?;
                    return Some(format!("{name} deals {amount} damage to {target_phrase}"));
                }
            }
            None
        }
        // Clause retains recoverable English — never treat as typed emit.
        Effect::Unknown => None,
        _ => None,
    }
}

fn emit_damage_dealer(dealer: Option<&ObjectRef>, ctx: &EmitCtx<'_>) -> Option<String> {
    if let Some(d) = dealer {
        if matches!(d, ObjectRef::Source) {
            return emit_object_ref(d, ctx);
        }
        // Fallback: older graphs used Filter { kind: Source } or empty filter
        // for named dealers (e.g. activated "Bullseye deals…").
        if matches!(
            d,
            ObjectRef::Filter { filter }
                if filter.kind == crate::ir::ObjectKind::Source || filter.is_empty_match()
        ) {
            return short_source_name(ctx);
        }
        if let Some(short) = d.emit_short() {
            return Some(short);
        }
        if let Some(name) = emit_object_ref(d, ctx) {
            return Some(name);
        }
    }
    // Parse maps oracle "it deals…" to dealer=None — keep anaphoric emit.
    if ctx.source_types.iter().any(|t| {
        matches!(
            t.as_str(),
            "creature" | "artifact" | "enchantment" | "vehicle"
        )
    }) {
        return Some("it".into());
    }
    short_source_name(ctx)
}

pub(crate) fn emit_damage_recipients(
    amount: i64,
    recipients: &[crate::ir::Recipient],
    dealer: Option<&crate::ir::ObjectRef>,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    use crate::ir::Recipient;
    let d = emit_damage_dealer(dealer, ctx)?;
    if let [recipient] = recipients {
        if let Some(who) = recipient.emit_who() {
            return Some(format!("{d} deals {amount} damage to {who}"));
        }
    }

    let mut parts = Vec::new();
    for r in recipients {
        let Recipient::Each { filter } = r else {
            return None;
        };
        parts.push(emit_each_filter(filter)?);
    }
    let who = join_with_list(&parts);
    Some(format!("{d} deals {amount} damage to {who}"))
}

fn emit_each_filter(f: &crate::ir::ObjectFilter) -> Option<String> {
    if f.context.players.as_deref() == Some("opponent")
        || f.context.players.as_deref() == Some("opponents")
    {
        return Some("each opponent".into());
    }
    let ch = &f.characteristics;
    // `each non-Villain creature`
    if ch.types.as_slice() == ["creature"] && ch.not_subtypes.len() == 1 && ch.subtypes.is_empty() {
        return Some(format!("each non-{} creature", ch.not_subtypes[0]));
    }
    if ch.types.as_slice() == ["creature"]
        && ch.subtypes.is_empty()
        && ch.not_subtypes.is_empty()
        && f.context.controller.is_none()
    {
        return Some("each creature".into());
    }
    None
}

pub(crate) fn emit_spell_effects(fx: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    if let [Effect::Damage {
        amount,
        x,
        targets,
        recipients,
        dealer,
    }] = fx
    {
        if recipients.is_empty() {
            if let [Target::Target { filter }] = targets.as_slice() {
                if filter.any_target == Some(true) {
                    let name = emit_damage_dealer(dealer.as_ref(), ctx)?;
                    let target_phrase = if filter.other {
                        "any other target"
                    } else {
                        "any target"
                    };
                    if let Some(xdef) = x {
                        let amt = emit_damage_x_amount(xdef, dealer.as_ref(), ctx)?;
                        return Some(format!("{name} deals {amt} to {target_phrase}"));
                    }
                    return Some(format!("{name} deals {amount} damage to {target_phrase}."));
                }
            }
        }
    }
    emit_effects_sentence(fx, ctx)
}

pub(crate) fn emit_effect_to(to: &EffectTo, ctx: &EmitCtx<'_>) -> Option<String> {
    match to {
        EffectTo::EnchantedCreature => Some("enchanted creature".into()),
        EffectTo::EquippedCreature => Some("equipped creature".into()),
        EffectTo::Filter { filter } if filter.kind == crate::ir::ObjectKind::Source => ctx
            .source_name
            .map(|name| name.split(',').next().unwrap_or(name).trim().to_string()),
        EffectTo::Filter { filter } => np_filter(filter),
        EffectTo::Ref {
            what: ObjectRef::Source,
        } => source_nominative(ctx),
        EffectTo::Ref { what } => emit_object_ref(what, ctx),
    }
}

fn np_filter(filter: &crate::ir::ObjectFilter) -> Option<String> {
    crate::np::emit(filter, crate::np::VerbNumber::Singular)
}

fn emit_same_as(
    role: crate::ir::DiscourseRole,
    filter: &crate::ir::ObjectFilter,
) -> Option<String> {
    if matches!(role, crate::ir::DiscourseRole::CreatedByEffect) {
        return Some("it".into());
    }
    if filter.is_empty_match() {
        return Some("it".into());
    }
    if filter.zone == Some(crate::ir::Zone::Exile)
        && matches!(filter.kind, crate::ir::ObjectKind::Card)
    {
        return Some("the exiled card".into());
    }
    if filter.context.bare_plural
        || matches!(
            filter.selection.quantity,
            Some(crate::ir::QuantitySpec::OneOrMore)
        )
    {
        return Some(format!("those {}", emit_anaphor_tip_plural(filter)?));
    }
    Some(format!("that {}", emit_anaphor_tip(filter)?))
}

fn emit_anaphor_tip(filter: &crate::ir::ObjectFilter) -> Option<String> {
    use crate::ir::{ObjectKind, Zone};
    if filter.zone == Some(Zone::Exile) && matches!(filter.kind, ObjectKind::Card) {
        return Some("exiled card".into());
    }
    if matches!(filter.kind, ObjectKind::Card) {
        return Some("card".into());
    }
    if matches!(filter.kind, ObjectKind::Spell) {
        return Some("spell".into());
    }
    if filter.characteristics.types.len() == 1 {
        return Some(filter.characteristics.types[0].clone());
    }
    np_filter(filter)
}

fn emit_anaphor_tip_plural(filter: &crate::ir::ObjectFilter) -> Option<String> {
    use crate::ir::ObjectKind;
    if matches!(filter.kind, ObjectKind::Card) {
        return Some("cards".into());
    }
    if matches!(filter.kind, ObjectKind::Spell) {
        return Some("spells".into());
    }
    if filter.characteristics.types.len() == 1 {
        let t = &filter.characteristics.types[0];
        return Some(match t.as_str() {
            "creature" => "creatures".into(),
            "permanent" => "permanents".into(),
            "land" => "lands".into(),
            other => format!("{other}s"),
        });
    }
    np_filter(filter)
}

pub(crate) fn emit_add_mana(
    mana: &str,
    x: Option<&XDef>,
    spend_only: Option<&SpendRestriction>,
    cant_spend_to: Option<&SpendRestriction>,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    // Reject mana blobs that still embed activation timing / leftover sentence text.
    if mana.contains("Activate") || mana.contains(". ") || mana.contains('\n') {
        return None;
    }
    let base = if mana == "any" {
        "Add one mana of any color".to_string()
    } else if mana == "2 any_one" {
        "Add two mana of any one color".to_string()
    } else if mana == "X any_one" {
        "Add X mana of any one color".to_string()
    } else if mana == "any_combination_4" {
        "Add four mana in any combination of colors".to_string()
    } else if let Some(rest) = mana.strip_prefix("any_combination_") {
        let n: i64 = rest.parse().ok()?;
        let word = match n {
            2 => "two".into(),
            3 => "three".into(),
            4 => "four".into(),
            n => n.to_string(),
        };
        format!("Add {word} mana in any combination of colors")
    } else if mana.starts_with('{')
        && mana.ends_with('}')
        && mana
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "{}WUBRGCor/ ".contains(c))
    {
        format!("Add {mana}")
    } else if mana.contains(" or ")
        && mana.starts_with('{')
        && mana
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "{}WUBRGCor/ ".contains(c))
    {
        format!("Add {mana}")
    } else {
        return None;
    };
    let core = if let Some(xdef) = x {
        let where_s = emit_xdef_where(xdef, ctx)?;
        format!("{base}, where X is {where_s}")
    } else {
        base
    };
    match (spend_only, cant_spend_to) {
        (Some(restriction), None) => Some(format!(
            "{core}. Spend this mana only to {}",
            emit_spend_restriction(restriction)?
        )),
        (None, Some(restriction)) => Some(format!(
            "{core}. This mana can't be spent to {}",
            emit_spend_restriction(restriction)?
        )),
        (None, None) => Some(core),
        (Some(_), Some(_)) => None,
    }
}

pub(crate) fn emit_spend_restriction(restriction: &SpendRestriction) -> Option<String> {
    match restriction {
        SpendRestriction::Unknown(_) => None,
        SpendRestriction::Or(parts) => {
            let mut emitted = Vec::with_capacity(parts.len());
            for (index, part) in parts.iter().enumerate() {
                let arm = emit_spend_arm(part)?;
                if index > 0
                    && matches!(
                        part,
                        SpendRestriction::ActivateAbility { keyword: None, .. }
                    )
                    && arm.starts_with("activate an ability")
                {
                    emitted.push(format!("to {arm}"));
                } else {
                    emitted.push(arm);
                }
            }
            (!emitted.is_empty()).then(|| emitted.join(" or "))
        }
        other => emit_spend_arm(other),
    }
}

fn emit_spend_arm(restriction: &SpendRestriction) -> Option<String> {
    match restriction {
        SpendRestriction::CastSpell { filter }
            if is_canonical_spend_filter(filter, ObjectKind::Spell, &[], &["artifact"], &[]) =>
        {
            Some("cast a nonartifact spell".into())
        }
        SpendRestriction::CastSpell { filter }
            if is_canonical_spend_filter(filter, ObjectKind::Spell, &["artifact"], &[], &[]) =>
        {
            Some("cast an artifact spell".into())
        }
        SpendRestriction::CastSpell { filter }
            if is_canonical_spend_filter(filter, ObjectKind::Spell, &[], &[], &["Equipment"]) =>
        {
            Some("cast Equipment spells".into())
        }
        SpendRestriction::CastSpell { filter }
            if is_canonical_spend_filter(filter, ObjectKind::Spell, &[], &[], &["Hero"]) =>
        {
            Some("cast a Hero spell".into())
        }
        SpendRestriction::CastSpell { filter }
            if is_canonical_spend_filter(filter, ObjectKind::Spell, &[], &[], &["Villain"]) =>
        {
            Some("cast a Villain spell".into())
        }
        SpendRestriction::ActivateAbility {
            source_filter,
            keyword: Some(keyword),
        } if keyword == "equip" && source_filter.is_empty_match() => {
            Some("activate equip abilities".into())
        }
        SpendRestriction::ActivateAbility {
            source_filter,
            keyword: None,
        } if is_canonical_spend_filter(
            source_filter,
            ObjectKind::Source,
            &["creature"],
            &[],
            &[],
        ) =>
        {
            Some("activate abilities of creature sources".into())
        }
        SpendRestriction::ActivateAbility {
            source_filter,
            keyword: None,
        } if is_canonical_spend_filter(source_filter, ObjectKind::Source, &[], &[], &["Hero"]) => {
            Some("activate an ability of a Hero source".into())
        }
        SpendRestriction::ActivateAbility {
            source_filter,
            keyword: None,
        } if is_canonical_spend_filter(
            source_filter,
            ObjectKind::Source,
            &[],
            &[],
            &["Villain"],
        ) =>
        {
            Some("activate an ability of a Villain source".into())
        }
        SpendRestriction::CastSpell { .. }
        | SpendRestriction::ActivateAbility { .. }
        | SpendRestriction::Or(_)
        | SpendRestriction::Unknown(_) => None,
    }
}

fn is_canonical_spend_filter(
    filter: &ObjectFilter,
    kind: ObjectKind,
    types: &[&str],
    not_types: &[&str],
    subtypes: &[&str],
) -> bool {
    let characteristics = &filter.characteristics;
    filter.kind == kind
        && filter.zone.is_none()
        && characteristics
            .types
            .iter()
            .map(String::as_str)
            .eq(types.iter().copied())
        && characteristics
            .not_types
            .iter()
            .map(String::as_str)
            .eq(not_types.iter().copied())
        && characteristics
            .subtypes
            .iter()
            .map(String::as_str)
            .eq(subtypes.iter().copied())
        && characteristics.not_subtypes.is_empty()
        && characteristics.supertypes.is_empty()
        && characteristics.keywords.is_empty()
        && characteristics.mana_value.is_none()
        && characteristics.power.is_none()
        && characteristics.toughness.is_none()
        && filter.context.is_empty()
        && filter.selection.is_empty()
        && filter.any_of.is_none()
}

pub(crate) fn emit_for_each_objects(f: &ObjectFilter) -> Option<String> {
    let ch = &f.characteristics;
    if ch.subtypes.len() == 1 && ch.types.as_slice() == ["creature"] {
        let ctrl = match f.context.controller {
            Some(crate::ir::ControllerRef::You) | None => " you control",
            _ => return None,
        };
        return Some(format!("for each {}{ctrl}", ch.subtypes[0]));
    }
    if ch.subtypes.len() == 1 && ch.types.is_empty() {
        let ctrl = match f.context.controller {
            Some(crate::ir::ControllerRef::You) | None => " you control",
            _ => return None,
        };
        return Some(format!("for each {}{ctrl}", ch.subtypes[0]));
    }
    None
}

fn emit_choose_one(arms: &[Vec<Effect>], ctx: &EmitCtx<'_>) -> Option<String> {
    if arms.len() != 2 {
        return None;
    }
    let left = emit_choose_arm(&arms[0], ctx)?;
    let right = emit_choose_arm(&arms[1], ctx)?;
    let elliptical = arms
        .iter()
        .all(|arm| matches!(arm.as_slice(), [Effect::CreateToken { .. }]));
    if elliptical {
        let right_np = right.strip_prefix("create ")?;
        return Some(format!("{left} or {right_np}"));
    }
    Some(format!("{left} or {right}"))
}

fn emit_choose_arm(effects: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    match effects {
        [e] => emit_effect(e, ctx),
        _ => None,
    }
}

pub(crate) fn emit_create_token(quantity: Option<&Quantity>, bp: &AsPermanent) -> Option<String> {
    if let Some(Quantity::ForEach {
        count: Count::Objects { filter },
    }) = quantity
    {
        let fe = emit_for_each_objects(filter)?;
        if let Some(pre) = bp.predefined.as_deref() {
            let label = crate::lexicon::display_token_name(pre);
            return Some(format!("create a {label} token {fe}"));
        }
        return None;
    }
    let amount = match quantity {
        Some(Quantity::Fixed { amount }) => *amount,
        _ => return None,
    };
    if amount < 1 {
        return None;
    }

    if let Some(pre) = bp.predefined.as_deref() {
        let label = crate::lexicon::display_token_name(pre);
        return Some(match amount {
            1 => format!("create a {label} token"),
            n => format!("create {n} {label} tokens"),
        });
    }

    let state = bp.state.as_ref()?;
    let power = state.power.as_deref()?;
    let toughness = state.toughness.as_deref()?;
    let color = match state.colors.as_deref() {
        Some([]) => "colorless".into(),
        colors => color_phrase(colors)?,
    };
    if state.subtypes.is_empty() {
        return None;
    }
    let subtypes = state.subtypes.join(" ");
    if !state.types.iter().any(|t| t == "creature") {
        return None;
    }
    let artifact = if state.types.iter().any(|t| t == "artifact") {
        " artifact"
    } else {
        ""
    };

    let mut with_parts: Vec<String> = Vec::new();
    for a in &bp.abilities {
        match a {
            Ability::KeywordAbility { keyword } => {
                with_parts.push(keyword.replace('_', " "));
            }
            Ability::StaticAbility {
                restrictions,
                effects,
                condition: None,
                ..
            } if effects.is_empty() && restrictions.as_slice() == [Restriction::MustAttack] => {
                with_parts.push(format!("\"{}\"", must_attack_quote()));
            }
            _ => return None,
        }
    }

    let qty = match amount {
        1 => "a".to_string(),
        2 => "two".to_string(),
        3 => "three".to_string(),
        n => n.to_string(),
    };
    let token_word = if amount == 1 { "token" } else { "tokens" };
    let mut s = format!(
        "create {qty} {power}/{toughness} {color} {subtypes}{artifact} creature {token_word}"
    );
    if state.name != state.subtypes[0] {
        s.push_str(" named ");
        s.push_str(&state.name);
    }
    if !with_parts.is_empty() {
        s.push_str(" with ");
        s.push_str(&join_with_list(&with_parts));
    }
    Some(s)
}

fn format_pump_axes(power: &PumpAxis, toughness: &PumpAxis) -> Option<String> {
    match (power, toughness) {
        (PumpAxis::Fixed { n: p }, PumpAxis::Fixed { n: t }) => Some(format_pt(*p, *t)),
        _ => {
            let neg = axis_negative(power) || axis_negative(toughness);
            Some(format!(
                "{}/{}",
                format_pump_axis(power, neg)?,
                format_pump_axis(toughness, neg)?
            ))
        }
    }
}

fn axis_negative(axis: &PumpAxis) -> bool {
    matches!(axis, PumpAxis::Fixed { n } if *n < 0) || matches!(axis, PumpAxis::X { sign: -1 })
}

fn format_pump_axis(axis: &PumpAxis, neg_context: bool) -> Option<String> {
    match axis {
        PumpAxis::Fixed { n } => Some(format_pt_half(*n, neg_context)),
        PumpAxis::X { sign: 1 } => Some("+X".into()),
        PumpAxis::X { sign: -1 } => Some("-X".into()),
        PumpAxis::X { .. } => None,
    }
}

fn emit_becomes(
    subject: Option<&ObjectRef>,
    change: &TypeChange,
    duration: Option<&Duration>,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    let subj = match subject {
        Some(s) => emit_copy_subject(s, ctx)?,
        None => "it".into(),
    };
    let leading_ueot =
        duration.is_some_and(|d| d.is_until_end_of_turn()) && !matches!(subject, None);

    let mut core = if leading_ueot {
        format!("until end of turn, {subj} becomes a")
    } else {
        format!("{subj} becomes a")
    };
    let reptil_style = change.abilities.is_empty()
        && !change.subtypes.is_empty()
        && (change.types.is_empty() || (change.types.len() == 1 && change.types[0] == "creature"));
    if let (Some(p), Some(t)) = (&change.power, &change.toughness) {
        if reptil_style {
            let subs = change.subtypes.join(" ");
            if leading_ueot {
                core = format!("until end of turn, {subj} becomes a {subs}");
            } else {
                core = format!("{subj} becomes a {subs}");
            }
            core.push_str(&format!(" with base power and toughness {p}/{t}"));
        } else {
            core.push(' ');
            core.push_str(&format!("{p}/{t}"));
            for s in &change.subtypes {
                core.push(' ');
                core.push_str(s);
            }
            for ty in &change.types {
                core.push(' ');
                core.push_str(ty);
            }
        }
    } else {
        for s in &change.subtypes {
            core.push(' ');
            core.push_str(s);
        }
        for ty in &change.types {
            core.push(' ');
            core.push_str(ty);
        }
    }
    if !change.keywords.is_empty() && change.abilities.is_empty() {
        let kws: Vec<String> = change
            .keywords
            .iter()
            .map(|k| {
                emit_keyword_slug(k)
                    .map(|s| lowercase_first(&s))
                    .unwrap_or_else(|| k.replace('_', " "))
            })
            .collect();
        core.push_str(" and gains ");
        core.push_str(&join_with_list(&kws));
    } else if !change.keywords.is_empty() {
        let kws: Vec<String> = change
            .keywords
            .iter()
            .map(|k| {
                emit_keyword_slug(k)
                    .map(|s| lowercase_first(&s))
                    .unwrap_or_else(|| k.replace('_', " "))
            })
            .collect();
        core.push_str(" with ");
        core.push_str(&join_with_list(&kws));
        for a in &change.abilities {
            core.push_str(" and \"");
            core.push_str(a);
            core.push('"');
        }
    } else {
        for a in &change.abilities {
            core.push_str(" with \"");
            core.push_str(a);
            core.push('"');
        }
    }
    if let Some(d) = duration {
        if !(leading_ueot && d.is_until_end_of_turn()) {
            core.push(' ');
            core.push_str(&emit_span(d, ctx)?);
        }
    }
    Some(core)
}

fn emit_look(zone: crate::ir::Zone, count: Option<i64>, anytime: bool) -> Option<String> {
    if anytime {
        return Some("you may look at the top card of your library any time".into());
    }
    if zone != crate::ir::Zone::Library {
        return None;
    }
    match count {
        None | Some(1) => Some("look at the top card of your library".into()),
        Some(n) => {
            let word = match n {
                2 => "two".into(),
                3 => "three".into(),
                4 => "four".into(),
                5 => "five".into(),
                6 => "six".into(),
                7 => "seven".into(),
                8 => "eight".into(),
                9 => "nine".into(),
                10 => "ten".into(),
                other => other.to_string(),
            };
            Some(format!("look at the top {word} cards of your library"))
        }
    }
}

fn emit_becomes_copy(
    subject: Option<&ObjectRef>,
    spec: &CopySpec,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    let source = emit_copy_what(&spec.source, ctx)?;
    let subj = match subject {
        Some(s) => emit_copy_subject(s, ctx)?,
        None => "it".into(),
    };
    let mut parts: Vec<String> = Vec::new();
    if let Some(d) = &spec.duration {
        // Leading duration for until-your-next-turn style; trailing for UEOT / aura.
        match d {
            d if d.is_until_your_next_turn() => {
                parts.push(emit_span(d, ctx)?);
                parts.push(format!("{subj} becomes a copy of {source}"));
            }
            _ => {
                let mut core = format!("{subj} becomes a copy of {source}");
                core.push(' ');
                core.push_str(&emit_span(d, ctx)?);
                parts.push(core);
            }
        }
    } else {
        parts.push(format!("{subj} becomes a copy of {source}"));
    }
    let mut s = parts.join(", ");
    if !spec.except.is_empty() {
        s.push_str(", except ");
        s.push_str(&emit_copy_except(&spec.except, ctx)?);
    }
    Some(s)
}

fn emit_copy_subject(s: &ObjectRef, ctx: &EmitCtx<'_>) -> Option<String> {
    emit_object_ref(s, ctx)
}

fn emit_copy_what(what: &ObjectRef, ctx: &EmitCtx<'_>) -> Option<String> {
    emit_object_ref(what, ctx)
}

fn emit_copy_except(ex: &CopyExcept, ctx: &EmitCtx<'_>) -> Option<String> {
    let he = if ex.name.is_some() { "he" } else { "it" };
    let his = if ex.name.is_some() { "his" } else { "its" };
    let mut chunks: Vec<String> = Vec::new();
    if let Some(name) = &ex.name {
        chunks.push(format!("{his} name is {name}"));
    }
    if ex.set_legendary == Some(false) {
        chunks.push("it isn't legendary".into());
    }
    let mut type_bits: Vec<String> = Vec::new();
    if ex.set_legendary == Some(true) {
        type_bits.push("legendary".into());
    }
    if let (Some(p), Some(t)) = (&ex.power, &ex.toughness) {
        type_bits.push(format!("{p}/{t}"));
    }
    for s in &ex.subtypes {
        type_bits.push(s.clone());
    }
    for t in &ex.types {
        type_bits.push(t.clone());
    }
    if !type_bits.is_empty() {
        let body = type_bits.join(" ");
        chunks.push(format!("{he}'s a {body}"));
    }
    if ex.in_addition_to_other_types {
        // Attach to previous type chunk when possible.
        if let Some(last) = chunks.last_mut() {
            if last.starts_with("he's a ") || last.starts_with("it's a ") {
                last.push_str(&format!(" in addition to {his} other types"));
            } else {
                chunks.push(format!("in addition to {his} other types"));
            }
        } else {
            chunks.push(format!("in addition to {his} other types"));
        }
    }
    if !ex.keywords.is_empty() {
        let kws: Vec<String> = ex
            .keywords
            .iter()
            .map(|k| {
                emit_keyword_slug(k)
                    .map(|s| lowercase_first(&s))
                    .unwrap_or_else(|| k.replace('_', " "))
            })
            .collect();
        let kw = join_with_list(&kws);
        chunks.push(format!("{he} has {kw}"));
    }
    for a in &ex.abilities {
        let quoted = emit_ability(a, ctx)?;
        chunks.push(format!("\"{quoted}\""));
    }
    if chunks.is_empty() {
        return None;
    }
    // Join: first chunks with ", "; before last keyword use ", and " when >1 and last is has
    if chunks.len() == 1 {
        return Some(chunks.remove(0));
    }
    // Taskmaster: "name and he's a …" (no comma before and)
    if chunks.len() == 2 && chunks[1].starts_with("he's a ") && chunks[0].contains("name is") {
        return Some(format!("{} and {}", chunks[0], chunks[1]));
    }
    let last = chunks.pop()?;
    if last.starts_with("he has ") || last.starts_with("it has ") {
        Some(format!("{}, and {last}", chunks.join(", ")))
    } else {
        chunks.push(last);
        Some(chunks.join(", "))
    }
}

fn emit_continuous_mods(
    mods: &[crate::ir::ContinuousMod],
    condition: Option<&crate::ir::Condition>,
) -> Option<String> {
    use crate::ir::ContinuousMod;
    if mods.is_empty() {
        return None;
    }
    if mods.len() == 2
        && matches!(mods[0], ContinuousMod::LoseAllAbilities { .. })
        && matches!(mods[1], ContinuousMod::CantBecomeUntapped { .. })
    {
        return Some("Enchanted creature loses all abilities and can't become untapped".into());
    }
    if mods.len() == 2
        && matches!(mods[0], ContinuousMod::CantAttackYou { .. })
        && matches!(mods[1], ContinuousMod::CantBlockCreaturesYouControl { .. })
    {
        return Some(
            "Creatures with flying can't attack you or block creatures you control".into(),
        );
    }
    if matches!(mods, [ContinuousMod::CastAsThoughFlash]) {
        let cond = match condition {
            Some(c)
                if matches!(
                    c,
                    crate::ir::Condition::Atom {
                        pred: crate::ir::CondPred::HasCastThisTurn {
                            who: crate::ir::PlayerSubject::Opponent,
                            ..
                        },
                    }
                ) =>
            {
                "an opponent has cast a spell this turn"
            }
            _ => return None,
        };
        return Some(format!(
            "As long as {cond}, you may cast spells as though they had flash"
        ));
    }
    None
}

fn emit_damage_x_amount(x: &XDef, dealer: Option<&ObjectRef>, ctx: &EmitCtx<'_>) -> Option<String> {
    match x {
        XDef::Characteristic { which, .. } => {
            let char_word = match which {
                CharacteristicKey::Power => "power",
                CharacteristicKey::Toughness => "toughness",
                CharacteristicKey::ManaValue => "mana value",
            };
            // Named dealers in grants often use "his" (Iron Fist); source anaphora follow face gender.
            let poss = match dealer {
                Some(ObjectRef::Source) | None => source_possessive(ctx),
                Some(ObjectRef::Filter { .. }) => "his",
                _ => source_possessive(ctx),
            };
            Some(format!("damage equal to {poss} {char_word}"))
        }
        XDef::Count { .. } => None,
        XDef::GreatestAmong { .. } => None,
    }
}

fn emit_granted_ability_quote(
    abilities: &[crate::ir::Ability],
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    use crate::ir::Ability;
    let [Ability::ActivatedAbility {
        costs: Some(costs),
        effects: Some(effects),
        ..
    }] = abilities
    else {
        return None;
    };
    let mut cost_parts = Vec::new();
    if let Some(s) = super::costs::emit_cost_combo(costs, ctx) {
        cost_parts.push(s);
    }
    if cost_parts.is_empty() {
        return None;
    }
    let cost = cost_parts.join(", ");
    let body = emit_spell_effects(effects, ctx)?
        .trim()
        .trim_end_matches('.')
        .to_string();
    if body.is_empty() {
        return None;
    }
    // Nested damage already includes dealer name; strip trailing period from emit_spell_effects.
    Some(format!("{cost}: {body}"))
}

fn emit_xdef_where(x: &XDef, ctx: &EmitCtx<'_>) -> Option<String> {
    match x {
        XDef::Characteristic { of, which } => {
            let char_word = match which {
                CharacteristicKey::Power => "power",
                CharacteristicKey::Toughness => "toughness",
                CharacteristicKey::ManaValue => "mana value",
            };
            if matches!(of, ObjectRef::Source) && ctx.grammatical_gender.is_some() {
                return Some(format!("{} {char_word}", source_possessive(ctx)));
            }
            let name = emit_object_ref(of, ctx)?;
            Some(format!("{name}'s {char_word}"))
        }
        XDef::Count { .. } => None,
        XDef::GreatestAmong { among, which } => {
            let char_word = match which {
                CharacteristicKey::Power => "power",
                CharacteristicKey::Toughness => "toughness",
                CharacteristicKey::ManaValue => "mana value",
            };
            let np = np_filter(among)?;
            Some(format!("the greatest {char_word} among {np}"))
        }
    }
}

pub(crate) fn emit_put_counters(
    counter: &str,
    on: &ObjectRef,
    quantity: &Quantity,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    let article_counter = counter_phrase(counter);
    let on_phrase = emit_object_ref(on, ctx)?;
    match quantity {
        Quantity::Fixed { amount: 1 } => Some(format!("put {article_counter} on {on_phrase}")),
        Quantity::Fixed { amount: 2 } => Some(format!("put two {counter} counters on {on_phrase}")),
        Quantity::Fixed { amount: 3 } => {
            Some(format!("put three {counter} counters on {on_phrase}"))
        }
        Quantity::Fixed { amount: n } if *n > 1 => {
            Some(format!("put {n} {counter} counters on {on_phrase}"))
        }
        Quantity::ForEach {
            count:
                Count::Counters {
                    counter: counted,
                    on: counted_on,
                },
        } => {
            let counted_on_phrase = emit_object_ref(counted_on, ctx)?;
            Some(format!(
                "put {article_counter} on {on_phrase} for each {counted} counter on {counted_on_phrase}"
            ))
        }
        _ => None,
    }
}

pub(crate) fn emit_object_ref(r: &ObjectRef, ctx: &EmitCtx<'_>) -> Option<String> {
    match r {
        ObjectRef::Source => match ctx.grammatical_gender {
            Some(crate::ir::GrammaticalGender::Feminine) => Some("her".into()),
            Some(crate::ir::GrammaticalGender::Masculine) => Some("him".into()),
            Some(crate::ir::GrammaticalGender::Neuter) => Some("it".into()),
            None if source_is_legendary(ctx) => {
                short_source_name(ctx).or_else(|| Some("it".into()))
            }
            None if !ctx.source_types.is_empty() || !ctx.source_subtypes.is_empty() => {
                Some(format!("this {}", source_noun(ctx)))
            }
            None => Some("it".into()),
        },
        ObjectRef::You => Some("you".into()),
        ObjectRef::Target { filter } => {
            let mut f = filter.clone();
            f.selection.targeted = true;
            np_filter(&f)
        }
        ObjectRef::Filter { filter } if filter.kind == crate::ir::ObjectKind::Source => ctx
            .source_name
            .map(|name| name.split(',').next().unwrap_or(name).trim().to_string()),
        ObjectRef::Filter { filter } => np_filter(filter),
        ObjectRef::SameAs { role, filter } => emit_same_as(*role, filter),
    }
}
