//! Trigger when-clause emit (named + parametric filter).

use crate::ir::{Effect, Mode, Modal, ObjectFilter, TriggerEvent};

use super::effects::emit_effects_sentence;
use super::joins::join_triggered_effects;
use super::util::{
    indefinite_article, join_with_list, lowercase_first, source_noun,
};
use super::EmitCtx;

pub(crate) fn emit_triggered(when: &TriggerEvent, effects: &[Effect], ctx: &EmitCtx<'_>) -> Option<String> {
    let prefix = emit_trigger_event(when, ctx)?;
    let body = join_triggered_effects(effects, ctx)?;
    Some(format!("{prefix}{body}"))
}

pub(crate) fn emit_triggered_modal(when: &TriggerEvent, modal: &Modal, ctx: &EmitCtx<'_>) -> Option<String> {
    let prefix = emit_trigger_event(when, ctx)?;
    let choose = emit_choose(&modal.choose)?;
    let bullets = emit_modes(&modal.modes, ctx)?;
    // Mid-sentence after a trigger: "…, choose one —" not "…, Choose one —".
    Some(format!("{prefix}{}\n{bullets}", lowercase_first(&choose)))
}

pub(crate) fn emit_spell_modal(modal: &Modal, ctx: &EmitCtx<'_>) -> Option<String> {
    let choose = emit_choose(&modal.choose)?;
    let bullets = emit_modes(&modal.modes, ctx)?;
    Some(format!("{choose}\n{bullets}"))
}

pub(crate) fn emit_choose(choose: &str) -> Option<String> {
    match choose {
        "one" => Some("Choose one —".into()),
        "one_or_both" => Some("Choose one or both —".into()),
        "one_or_both_if_teamwork" => Some(
            "Choose one. If this spell was cast using teamwork, choose both instead.".into(),
        ),
        "one_not_chosen_this_turn" => {
            Some("Choose one that hasn't been chosen this turn —".into())
        }
        "two" => Some("Choose two —".into()),
        _ => None,
    }
}

pub(crate) fn emit_modes(modes: &[Mode], ctx: &EmitCtx<'_>) -> Option<String> {
    let mut lines = Vec::new();
    for m in modes {
        let body = emit_effects_sentence(&m.effects, ctx)?;
        let line = match &m.name {
            Some(n) if !n.is_empty() => format!("• {n} — {body}"),
            _ => format!("• {body}"),
        };
        lines.push(line);
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

pub(crate) fn emit_trigger_event(when: &TriggerEvent, ctx: &EmitCtx<'_>) -> Option<String> {
    // Named catalog only — never emit raw `when.text` as a full when-clause.
    if when.event == "raw" {
        return None;
    }
    if when.event == "begin_combat" && when.player.as_deref() == Some("you") {
        if when.text.is_some() || when.filter.is_some() {
            return None;
        }
        return Some("At the beginning of combat on your turn, ".into());
    }
    // Self-name events store the printed subject in `text` (operand, not raw when).
    if when.event.ends_with("_named") {
        let n = when.text.as_deref()?;
        return Some(match when.event.as_str() {
            "etb_named" => format!("When {n} enters, "),
            "dies_named" => format!("When {n} dies, "),
            "attacks_named" => format!("Whenever {n} attacks, "),
            "attacks_alone_named" => format!("Whenever {n} attacks alone, "),
            "combat_damage_to_player_named" => {
                format!("Whenever {n} deals combat damage to a player, ")
            }
            "dealt_damage_named" => format!("Whenever {n} is dealt damage, "),
            "etb_or_attacks_named" => format!("Whenever {n} enters or attacks, "),
            "tapped_teamwork_named" => {
                format!("Whenever {n} becomes tapped to pay a teamwork cost, ")
            }
            "cast_spell_targeting_named" => {
                format!("Whenever a player casts a spell that targets {n}, ")
            }
            _ => return None,
        });
    }

    // Parametric event + ObjectFilter / targetFilter (and optional counter / player).
    if when.filter.is_some() || when.target_filter.is_some() {
        return emit_parametric_trigger(when, when.filter.as_ref());
    }

    if when.text.is_some() || when.counter.is_some() {
        return None;
    }
    let noun = source_noun(ctx);
    Some(match when.event.as_str() {
        "etb" => format!("When this {noun} enters, "),
        "dies" => "When this creature dies, ".into(),
        "cast_noncreature_spell" => "Whenever you cast a noncreature spell, ".into(),
        "attacks_alone" => "Whenever a creature you control attacks alone, ".into(),
        "you_attack" => "Whenever you attack, ".into(),
        "you_gain_life" => "Whenever you gain life, ".into(),
        "you_draw_a_card" => "Whenever you draw a card, ".into(),
        "your_end_step" => "At the beginning of your end step, ".into(),
        "your_first_main" => "At the beginning of your first main phase, ".into(),
        "equipped_attacks" => "Whenever equipped creature attacks, ".into(),
        "equipped_attacks_alone" => "Whenever equipped creature attacks alone, ".into(),
        "equipped_becomes_tapped" => "Whenever equipped creature becomes tapped, ".into(),
        "enchanted_attacks_or_blocks" => {
            "Whenever enchanted creature attacks or blocks, ".into()
        }
        "you_discard_a_card" => "Whenever you discard a card, ".into(),
        "draw_second_card" => "Whenever you draw your second card each turn, ".into(),
        "creature_tapped_during_your_turn" => {
            "Whenever a creature you control becomes tapped during your turn, ".into()
        }
        "creatures_you_control_become_tapped" => {
            "Whenever one or more creatures you control become tapped, ".into()
        }
        "ability_targets_player_or_permanent" => {
            "Whenever a player or permanent becomes the target of an ability you control, ".into()
        }
        "other_nonland_returned_to_hand" => {
            "Whenever another nonland permanent you control is returned to its owner's hand, ".into()
        }
        "becomes_tapped" => "Whenever this becomes tapped, ".into(),
        "upkeep" => "At the beginning of your upkeep, ".into(),
        ev if ev.starts_with("plan_counter_") => {
            let n: i64 = ev.strip_prefix("plan_counter_")?.parse().ok()?;
            let word = match n {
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
            };
            format!("When the {word} plan counter is put on this enchantment, ")
        }
        _ => return None,
    })
}

pub(crate) fn emit_parametric_trigger(when: &TriggerEvent, filter: Option<&ObjectFilter>) -> Option<String> {
    match when.event.as_str() {
        "etb" => {
            let np = emit_object_filter_np(filter?, VerbNumber::Singular)?;
            Some(format!("Whenever {np} enters, "))
        }
        "dies" => {
            let np = emit_object_filter_np(filter?, VerbNumber::Singular)?;
            Some(format!("Whenever {np} dies, "))
        }
        "cast_spell" => {
            if let Some(target) = when.target_filter.as_ref() {
                let spell = emit_cast_spell_np(filter)?;
                let tgt = emit_object_filter_np(target, VerbNumber::Singular)?;
                Some(format!("Whenever you cast {spell} that targets {tgt}, "))
            } else {
                let filter = filter?;
                if !filter.not_types.is_empty()
                    && filter.not_types.iter().any(|t| t == "creature")
                    && filter.types.is_empty()
                    && filter.subtypes.is_empty()
                {
                    return Some("Whenever you cast a noncreature spell, ".into());
                }
                let head = emit_type_or_list(filter)?;
                let art = indefinite_article(&head);
                Some(format!("Whenever you cast {art} {head} spell, "))
            }
        }
        "put_counter" => {
            let counter = when.counter.as_deref()?;
            let np = emit_object_filter_np(filter?, VerbNumber::Singular)?;
            Some(format!(
                "Whenever you put a {counter} counter on {np}, "
            ))
        }
        "attacks" => {
            let filter = filter?;
            let plural = filter.quantity.as_deref() == Some("one_or_more");
            let np = emit_object_filter_np(
                filter,
                if plural {
                    VerbNumber::Plural
                } else {
                    VerbNumber::Singular
                },
            )?;
            let verb = if plural { "attack" } else { "attacks" };
            if when.player.as_deref() == Some("any") {
                Some(format!("Whenever {np} {verb} a player, "))
            } else {
                Some(format!("Whenever {np} {verb}, "))
            }
        }
        "deal_damage" => {
            let filter = filter?;
            let plural = filter.quantity.as_deref() == Some("one_or_more");
            let np = emit_object_filter_np(
                filter,
                if plural {
                    VerbNumber::Plural
                } else {
                    VerbNumber::Singular
                },
            )?;
            let verb = if plural { "deal" } else { "deals" };
            Some(format!("Whenever {np} {verb} damage to a player, "))
        }
        _ => None,
    }
}

pub(crate) fn emit_cast_spell_np(filter: Option<&ObjectFilter>) -> Option<String> {
    let Some(filter) = filter else {
        return Some("a spell".into());
    };
    if !filter.not_types.is_empty()
        && filter.not_types.iter().any(|t| t == "creature")
        && filter.types.is_empty()
        && filter.subtypes.is_empty()
    {
        return Some("a noncreature spell".into());
    }
    let head = emit_type_or_list(filter)?;
    let art = indefinite_article(&head);
    Some(format!("{art} {head} spell"))
}

fn emit_type_or_list(filter: &ObjectFilter) -> Option<String> {
    if filter.types.len() >= 2 {
        return Some(filter.types.join(" or "));
    }
    if let Some(st) = filter.subtypes.first() {
        return Some(st.clone());
    }
    filter.types.first().cloned()
}

#[derive(Clone, Copy)]
pub(crate) enum VerbNumber {
    Singular,
    Plural,
}

fn filter_head_singular(filter: &ObjectFilter) -> Option<String> {
    if !filter.not_types.is_empty() {
        // nonland permanent
        if filter.not_types.iter().any(|t| t == "land")
            && filter.types.iter().any(|t| t == "permanent")
        {
            return Some("nonland permanent".into());
        }
    }
    if filter.types.len() >= 2 {
        return Some(filter.types.join(" or "));
    }
    if let Some(st) = filter.subtypes.first() {
        return Some(st.clone());
    }
    filter.types.first().cloned()
}

pub(crate) fn emit_object_filter_np(filter: &ObjectFilter, number: VerbNumber) -> Option<String> {
    let mut head = filter_head_singular(filter)?;
    let plural = matches!(number, VerbNumber::Plural)
        || filter.quantity.as_deref() == Some("one_or_more");
    if plural && filter.types.len() < 2 && filter.subtypes.len() <= 1 {
        head = pluralize_head(&head);
    }

    let mut parts = Vec::new();
    if filter.quantity.as_deref() == Some("one_or_more") {
        parts.push("one or more".to_string());
    } else if filter.another {
        parts.push("another".to_string());
    } else {
        // Article agrees with the first spoken word (status or head).
        let article_word = filter.status.first().map(|s| s.as_str()).unwrap_or(head.as_str());
        parts.push(indefinite_article(article_word).to_string());
    }
    if filter.nontoken {
        parts.push("nontoken".into());
    }
    for st in &filter.status {
        parts.push(st.clone());
    }
    parts.push(head);
    if filter.controller.as_deref() == Some("you") {
        parts.push("you control".into());
    }
    if !filter.keywords.is_empty() {
        let kws: Vec<String> = filter
            .keywords
            .iter()
            .map(|k| k.replace('_', " "))
            .collect();
        parts.push(format!("with {}", join_with_list(&kws)));
    }
    Some(parts.join(" "))
}

fn pluralize_head(head: &str) -> String {
    crate::lexicon::pluralize_head(head)
}
