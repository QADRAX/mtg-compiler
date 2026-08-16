//! Trigger when-clause emit from [`TriggerPred`] / [`Event`].

use crate::ir::{
    AbilityOrSpellFilter, Effect, Event, EventExpr, EventSubject, Instant, Modal, Mode,
    ObjectFilter, ObjectKind, PlayerSubject, QuantitySpec, StepOrPhase, TapReason, TriggerPred,
    TriggerTiming, TurnWhich, TurnWhose,
};
use crate::np::{self, VerbNumber};

use super::effects::emit_effects_sentence;
use super::joins::join_triggered_effects;
use super::util::{indefinite_article, lowercase_first, source_is_legendary, source_noun};
use super::EmitCtx;

pub(crate) fn emit_triggered(
    when: &TriggerPred,
    effects: &[Effect],
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    let prefix = emit_trigger_event(when, ctx)?;
    let body = join_triggered_effects(effects, ctx)?;
    Some(format!("{prefix}{body}"))
}

pub(crate) fn emit_triggered_modal(
    when: &TriggerPred,
    modal: &Modal,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    let prefix = emit_trigger_event(when, ctx)?;
    let choose = emit_choose(&modal.choose)?;
    let bullets = emit_modes(&modal.modes, ctx)?;
    // Mid-sentence after a trigger: "…, choose one —" not "…, Choose one \u{2014}".
    Some(format!("{prefix}{}\n{bullets}", lowercase_first(&choose)))
}

pub(crate) fn emit_spell_modal(modal: &Modal, ctx: &EmitCtx<'_>) -> Option<String> {
    let choose = emit_choose(&modal.choose)?;
    let bullets = emit_modes(&modal.modes, ctx)?;
    Some(format!("{choose}\n{bullets}"))
}

pub(crate) fn emit_choose(choose: &str) -> Option<String> {
    match choose {
        "one" => Some("Choose one \u{2014}".into()),
        "one_or_both" => Some("Choose one or both \u{2014}".into()),
        "one_or_both_if_teamwork" => {
            Some("Choose one. If this spell was cast using teamwork, choose both instead.".into())
        }
        "one_not_chosen_this_turn" => {
            Some("Choose one that hasn't been chosen this turn \u{2014}".into())
        }
        "two" => Some("Choose two \u{2014}".into()),
        _ => None,
    }
}

pub(crate) fn emit_modes(modes: &[Mode], ctx: &EmitCtx<'_>) -> Option<String> {
    let mut lines = Vec::new();
    for m in modes {
        let body = emit_effects_sentence(&m.effects, ctx)?;
        let line = match &m.name {
            Some(n) if !n.is_empty() => format!("\u{2022} {n} \u{2014} {body}"),
            _ => format!("\u{2022} {body}"),
        };
        lines.push(line);
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

pub(crate) fn emit_trigger_event(when: &TriggerPred, ctx: &EmitCtx<'_>) -> Option<String> {
    match &when.event {
        EventExpr::Or { events } => emit_or_trigger(when.timing, events, ctx),
        EventExpr::And { .. } | EventExpr::Unknown => None,
        EventExpr::Atom { event } => emit_atom_trigger(when.timing, event, ctx),
    }
}

fn emit_or_trigger(
    timing: TriggerTiming,
    events: &[EventExpr],
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    // Whenever NAME enters or attacks
    if events.len() == 2 {
        if let (
            EventExpr::Atom {
                event: Event::Enters { who: w1 },
            },
            EventExpr::Atom {
                event:
                    Event::Attacks {
                        who: w2,
                        alone: false,
                        defending: None,
                    },
            },
        ) = (&events[0], &events[1])
        {
            if w1 == w2 {
                if let Some(n) = emit_subject_name(w1, ctx) {
                    return Some(format!("Whenever {n} enters or attacks, "));
                }
            }
        }
        // enchanted attacks or blocks
        if let (
            EventExpr::Atom {
                event:
                    Event::Attacks {
                        who: EventSubject::Filter { filter: f1 },
                        alone: false,
                        defending: None,
                    },
            },
            EventExpr::Atom {
                event:
                    Event::Blocks {
                        who: EventSubject::Filter { filter: f2 },
                    },
            },
        ) = (&events[0], &events[1])
        {
            if f1 == f2 && is_enchanted_creature(f1) {
                return Some("Whenever enchanted creature attacks or blocks, ".into());
            }
        }
    }
    let _ = timing;
    None
}

fn emit_atom_trigger(timing: TriggerTiming, event: &Event, ctx: &EmitCtx<'_>) -> Option<String> {
    match event {
        Event::BeginningOf { at } | Event::EndOf { at } => emit_instant_trigger(at),
        Event::Enters { who } => emit_enters(timing, who, ctx),
        Event::Dies { who } => emit_dies(timing, who, ctx),
        Event::Attacks {
            who,
            alone,
            defending,
        } => emit_attacks(who, *alone, defending.as_ref(), ctx),
        Event::Blocks { who } => {
            let phrase = emit_subject_np(who, ctx, VerbNumber::Singular)?;
            Some(format!("Whenever {phrase} blocks, "))
        }
        Event::Casts {
            who,
            spell,
            targets,
        } => emit_casts(*who, spell, targets.as_ref(), ctx),
        Event::Draws { who, ordinal } => emit_draws(*who, *ordinal),
        Event::GainsLife { who } => {
            if *who == PlayerSubject::You {
                Some("Whenever you gain life, ".into())
            } else {
                None
            }
        }
        Event::Discards { who } => {
            if *who == PlayerSubject::You {
                Some("Whenever you discard a card, ".into())
            } else {
                None
            }
        }
        Event::DealsDamage { who, combat, to } => emit_deals_damage(who, *combat, to.as_ref(), ctx),
        Event::IsDealtDamage { who } => emit_is_dealt_damage(who, ctx),
        Event::BecomesTapped { who, reason } => emit_becomes_tapped(who, reason.as_ref(), ctx),
        Event::BecomesTarget { who, of } => emit_becomes_target(who, of.as_ref(), ctx),
        Event::PutCounter {
            counter,
            on,
            who,
            ordinal,
        } => emit_put_counter(counter, on, who.as_ref(), *ordinal, ctx),
        Event::ReturnsToHand { who } => {
            let phrase = emit_subject_np(who, ctx, VerbNumber::Singular)?;
            Some(format!(
                "Whenever {phrase} is returned to its owner's hand, "
            ))
        }
        Event::Leaves { .. } | Event::Unknown => None,
    }
}

fn emit_instant_trigger(at: &Instant) -> Option<String> {
    match at {
        Instant::BeginningOf {
            step: StepOrPhase::BeginCombat,
            whose: TurnWhose::You,
            which: TurnWhich::This,
        } => Some("At the beginning of combat on your turn, ".into()),
        Instant::BeginningOf {
            step: StepOrPhase::Upkeep,
            whose: TurnWhose::You,
            which: TurnWhich::This,
        } => Some("At the beginning of your upkeep, ".into()),
        Instant::BeginningOf {
            step: StepOrPhase::EndStep,
            whose: TurnWhose::You,
            which: TurnWhich::This,
        } => Some("At the beginning of your end step, ".into()),
        Instant::BeginningOf {
            step: StepOrPhase::PreCombatMain,
            whose: TurnWhose::You,
            which: TurnWhich::This,
        } => Some("At the beginning of your first main phase, ".into()),
        _ => None,
    }
}

fn emit_enters(timing: TriggerTiming, who: &EventSubject, ctx: &EmitCtx<'_>) -> Option<String> {
    match who {
        EventSubject::Ref {
            object: crate::ir::ObjectRef::This | crate::ir::ObjectRef::Source,
        }
        | EventSubject::SourceName => {
            if let Some(n) = emit_legendary_source_name(ctx) {
                let word = match timing {
                    TriggerTiming::Whenever => "Whenever",
                    _ => "When",
                };
                return Some(format!("{word} {n} enters, "));
            }
            let noun = source_noun(ctx);
            Some(format!("When this {noun} enters, "))
        }
        EventSubject::Filter { filter } => {
            let phrase = np::emit(filter, VerbNumber::Singular)?;
            Some(format!("Whenever {phrase} enters, "))
        }
        _ => None,
    }
}

fn emit_dies(timing: TriggerTiming, who: &EventSubject, ctx: &EmitCtx<'_>) -> Option<String> {
    match who {
        EventSubject::Ref {
            object: crate::ir::ObjectRef::This | crate::ir::ObjectRef::Source,
        }
        | EventSubject::SourceName => {
            if let Some(n) = emit_legendary_source_name(ctx) {
                let word = match timing {
                    TriggerTiming::Whenever => "Whenever",
                    _ => "When",
                };
                return Some(format!("{word} {n} dies, "));
            }
            Some("When this creature dies, ".into())
        }
        EventSubject::Filter { filter } => {
            let phrase = np::emit(filter, VerbNumber::Singular)?;
            Some(format!("Whenever {phrase} dies, "))
        }
        _ => None,
    }
}

fn emit_attacks(
    who: &EventSubject,
    alone: bool,
    defending: Option<&EventSubject>,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    let alone_sfx = if alone { " alone" } else { "" };
    match who {
        EventSubject::SourceName
        | EventSubject::Ref {
            object: crate::ir::ObjectRef::This | crate::ir::ObjectRef::Source,
        } => {
            let n = emit_source_trigger_np(ctx)?;
            Some(format!("Whenever {n} attacks{alone_sfx}, "))
        }
        EventSubject::Player {
            player: PlayerSubject::You,
        } => Some("Whenever you attack, ".into()),
        EventSubject::Filter { filter } => {
            if is_equipped_creature(filter) {
                return Some(if alone {
                    "Whenever equipped creature attacks alone, ".into()
                } else {
                    "Whenever equipped creature attacks, ".into()
                });
            }
            let plural = matches!(filter.selection.quantity, Some(QuantitySpec::OneOrMore));
            let phrase = np::emit(
                filter,
                if plural {
                    VerbNumber::Plural
                } else {
                    VerbNumber::Singular
                },
            )?;
            let verb = if plural { "attack" } else { "attacks" };
            if matches!(
                defending,
                Some(EventSubject::Player {
                    player: PlayerSubject::AnyPlayer
                })
            ) {
                Some(format!("Whenever {phrase} {verb} a player, "))
            } else if alone {
                Some(format!("Whenever {phrase} {verb} alone, "))
            } else {
                Some(format!("Whenever {phrase} {verb}, "))
            }
        }
        _ => None,
    }
}

fn emit_casts(
    who: PlayerSubject,
    spell: &ObjectFilter,
    targets: Option<&ObjectFilter>,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    if who == PlayerSubject::AnyPlayer {
        if let Some(t) = targets {
            if t.kind == ObjectKind::Source {
                let n = short_source_name(ctx)?;
                return Some(format!(
                    "Whenever a player casts a spell that targets {n}, "
                ));
            }
        }
    }
    if who != PlayerSubject::You {
        return None;
    }
    if let Some(target) = targets {
        let spell_np = emit_cast_spell_np(Some(spell))?;
        let tgt = np::emit(target, VerbNumber::Singular)?;
        return Some(format!("Whenever you cast {spell_np} that targets {tgt}, "));
    }
    if is_noncreature_spell(spell) {
        return Some("Whenever you cast a noncreature spell, ".into());
    }
    if spell.characteristics.is_empty()
        && spell.context.is_empty()
        && spell.selection.is_empty()
        && spell.any_of.is_none()
    {
        return Some("Whenever you cast a spell, ".into());
    }
    let head = emit_type_or_list(spell)?;
    let art = indefinite_article(&head);
    Some(format!("Whenever you cast {art} {head} spell, "))
}

fn emit_draws(who: PlayerSubject, ordinal: Option<u32>) -> Option<String> {
    match (who, ordinal) {
        (PlayerSubject::You, Some(2)) => {
            Some("Whenever you draw your second card each turn, ".into())
        }
        (PlayerSubject::AnyPlayer, Some(2)) => {
            Some("Whenever a player draws their second card each turn, ".into())
        }
        (PlayerSubject::You, None) => Some("Whenever you draw a card, ".into()),
        _ => None,
    }
}

fn emit_is_dealt_damage(who: &EventSubject, ctx: &EmitCtx<'_>) -> Option<String> {
    match who {
        EventSubject::Filter { filter } => {
            let phrase = np::emit(filter, VerbNumber::Singular)?;
            Some(format!("Whenever {phrase} is dealt damage, "))
        }
        _ => {
            let phrase = emit_subject_name(who, ctx)?;
            Some(format!("Whenever {phrase} is dealt damage, "))
        }
    }
}

fn emit_deals_damage(
    who: &EventSubject,
    combat: bool,
    to: Option<&EventSubject>,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    let to_player = matches!(
        to,
        Some(EventSubject::Player {
            player: PlayerSubject::AnyPlayer
        })
    );
    match who {
        EventSubject::SourceName
        | EventSubject::Ref {
            object: crate::ir::ObjectRef::This | crate::ir::ObjectRef::Source,
        } if combat && to_player => {
            let n = emit_source_trigger_np(ctx)?;
            Some(format!("Whenever {n} deals combat damage to a player, "))
        }
        EventSubject::Filter { filter } if to_player => {
            let plural = matches!(filter.selection.quantity, Some(QuantitySpec::OneOrMore));
            let phrase = np::emit(
                filter,
                if plural {
                    VerbNumber::Plural
                } else {
                    VerbNumber::Singular
                },
            )?;
            let verb = if plural { "deal" } else { "deals" };
            Some(format!("Whenever {phrase} {verb} damage to a player, "))
        }
        _ => None,
    }
}

fn emit_becomes_tapped(
    who: &EventSubject,
    reason: Option<&TapReason>,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    match (who, reason) {
        (
            EventSubject::SourceName
            | EventSubject::Ref {
                object: crate::ir::ObjectRef::This | crate::ir::ObjectRef::Source,
            },
            Some(TapReason::TeamworkCost),
        ) => {
            let n = emit_source_trigger_np(ctx)?;
            Some(format!(
                "Whenever {n} becomes tapped to pay a teamwork cost, "
            ))
        }
        (
            EventSubject::Ref {
                object: crate::ir::ObjectRef::This | crate::ir::ObjectRef::Source,
            },
            None,
        ) => Some("Whenever this becomes tapped, ".into()),
        (EventSubject::Filter { filter }, None) => {
            if is_equipped_creature(filter) {
                return Some("Whenever equipped creature becomes tapped, ".into());
            }
            let plural = matches!(filter.selection.quantity, Some(QuantitySpec::OneOrMore));
            let phrase = np::emit(
                filter,
                if plural {
                    VerbNumber::Plural
                } else {
                    VerbNumber::Singular
                },
            )?;
            let verb = if plural { "become" } else { "becomes" };
            Some(format!("Whenever {phrase} {verb} tapped, "))
        }
        _ => None,
    }
}

fn emit_becomes_target(
    who: &EventSubject,
    of: Option<&AbilityOrSpellFilter>,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    match (who, of) {
        (EventSubject::Filter { filter }, Some(AbilityOrSpellFilter::AbilityYouControl))
            if filter.kind == ObjectKind::AnyTarget =>
        {
            Some(
                "Whenever a player or permanent becomes the target of an ability you control, "
                    .into(),
            )
        }
        (
            EventSubject::SourceName
            | EventSubject::Ref {
                object: crate::ir::ObjectRef::This | crate::ir::ObjectRef::Source,
            },
            Some(AbilityOrSpellFilter::Spell),
        ) => {
            let n = emit_source_trigger_np(ctx)?;
            Some(format!(
                "Whenever a player casts a spell that targets {n}, "
            ))
        }
        _ => None,
    }
}

fn emit_put_counter(
    counter: &str,
    on: &EventSubject,
    who: Option<&PlayerSubject>,
    ordinal: Option<u32>,
    ctx: &EmitCtx<'_>,
) -> Option<String> {
    if let Some(n) = ordinal {
        if counter == "plan"
            && matches!(
                on,
                EventSubject::Ref {
                    object: crate::ir::ObjectRef::This | crate::ir::ObjectRef::Source
                }
            )
        {
            let word = ordinal_word(n)?;
            return Some(format!(
                "When the {word} plan counter is put on this enchantment, "
            ));
        }
    }
    if who == Some(&PlayerSubject::You) {
        if let EventSubject::Filter { filter } = on {
            let phrase = np::emit(filter, VerbNumber::Singular)?;
            return Some(format!(
                "Whenever you put a {counter} counter on {phrase}, "
            ));
        }
    }
    let _ = ctx;
    None
}

fn ordinal_word(n: u32) -> Option<&'static str> {
    Some(match n {
        1 => "first",
        2 => "second",
        3 => "third",
        4 => "fourth",
        5 => "fifth",
        6 => "sixth",
        7 => "seventh",
        8 => "eighth",
        9 => "ninth",
        10 => "tenth",
        _ => return None,
    })
}

fn emit_legendary_source_name(ctx: &EmitCtx<'_>) -> Option<String> {
    if source_is_legendary(ctx) {
        short_source_name(ctx).map(|s| s.to_string())
    } else {
        None
    }
}

fn emit_source_trigger_np(ctx: &EmitCtx<'_>) -> Option<String> {
    if let Some(n) = emit_legendary_source_name(ctx) {
        Some(n)
    } else {
        Some(format!("this {}", source_noun(ctx)))
    }
}

fn short_source_name<'a>(ctx: &'a EmitCtx<'_>) -> Option<&'a str> {
    ctx.source_name
        .map(|s| s.split(',').next().unwrap_or(s).trim())
}

fn emit_subject_name(who: &EventSubject, ctx: &EmitCtx<'_>) -> Option<String> {
    match who {
        EventSubject::SourceName
        | EventSubject::Ref {
            object: crate::ir::ObjectRef::This | crate::ir::ObjectRef::Source,
        } => emit_source_trigger_np(ctx),
        _ => None,
    }
}

fn emit_subject_np(who: &EventSubject, ctx: &EmitCtx<'_>, number: VerbNumber) -> Option<String> {
    match who {
        EventSubject::Filter { filter } => np::emit(filter, number),
        EventSubject::SourceName
        | EventSubject::Ref {
            object: crate::ir::ObjectRef::This | crate::ir::ObjectRef::Source,
        } => emit_source_trigger_np(ctx),
        _ => None,
    }
}

fn is_equipped_creature(filter: &ObjectFilter) -> bool {
    filter.context.status.iter().any(|s| s == "equipped")
        && filter.characteristics.types.iter().any(|t| t == "creature")
}

fn is_enchanted_creature(filter: &ObjectFilter) -> bool {
    filter.context.status.iter().any(|s| s == "enchanted")
        && filter.characteristics.types.iter().any(|t| t == "creature")
}

fn is_noncreature_spell(filter: &ObjectFilter) -> bool {
    !filter.characteristics.not_types.is_empty()
        && filter
            .characteristics
            .not_types
            .iter()
            .any(|t| t == "creature")
        && filter.characteristics.types.is_empty()
        && filter.characteristics.subtypes.is_empty()
}

pub(crate) fn emit_cast_spell_np(filter: Option<&ObjectFilter>) -> Option<String> {
    let Some(filter) = filter else {
        return Some("a spell".into());
    };
    if is_noncreature_spell(filter) {
        return Some("a noncreature spell".into());
    }
    if filter.characteristics.is_empty()
        && filter.context.is_empty()
        && filter.selection.is_empty()
        && filter.any_of.is_none()
    {
        return Some("a spell".into());
    }
    let head = emit_type_or_list(filter)?;
    let art = indefinite_article(&head);
    Some(format!("{art} {head} spell"))
}

fn emit_type_or_list(filter: &ObjectFilter) -> Option<String> {
    let ch = &filter.characteristics;
    if ch.types.len() >= 2 {
        return Some(ch.types.join(" or "));
    }
    if let Some(st) = ch.subtypes.first() {
        return Some(st.clone());
    }
    ch.types.first().cloned()
}
