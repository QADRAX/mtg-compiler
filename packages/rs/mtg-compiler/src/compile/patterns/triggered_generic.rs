//! Generic When/Whenever/At-the-beginning triggers (ability-word optional).

use crate::compile::ability_word::split_ability_word;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, Effect, Restriction, TriggerEvent};

/// Parses unmatched triggered abilities into a typed frame + best-effort effects.
pub fn try_parse(_raw: &str, stripped: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let (ability_name, body_src) = split_ability_word(stripped);
    let (body, once_per_turn) = strip_once_per_turn(body_src);
    let lower = body.to_ascii_lowercase();
    let when = if lower.starts_with("whenever ") {
        classify_trigger(
            &lower["whenever ".len()..],
            &body["whenever ".len()..],
            &ctx.card.name,
        )
    } else if lower.starts_with("when ") {
        classify_trigger(
            &lower["when ".len()..],
            &body["when ".len()..],
            &ctx.card.name,
        )
    } else if lower.starts_with("at the beginning of ") {
        let rest_l = &lower["at the beginning of ".len()..];
        if rest_l.starts_with("combat on your turn") {
            TriggerEvent::begin_combat_you()
        } else {
            classify_trigger(
                rest_l,
                &body["at the beginning of ".len()..],
                &ctx.card.name,
            )
        }
    } else if lower.starts_with("at the beginning ") {
        classify_trigger(
            &lower["at the beginning ".len()..],
            &body["at the beginning ".len()..],
            &ctx.card.name,
        )
    } else {
        return None;
    };

    let effects = payoff_effects(&body);
    let restrictions = if once_per_turn {
        vec![Restriction::OncePerTurn]
    } else {
        vec![]
    };
    Some(PatternMatch::abilities(
        "",
        vec![Ability::TriggeredAbility {
            name: ability_name,
            when: Some(when),
            condition: None,
            restrictions,
            effects,
            modal: None,
            limits: None,
            oracle_paragraph: None,
        }],
    ))
}

/// Classifies a when/whenever/at chunk into a named event, or `raw` if unknown.
fn classify_trigger(lower_after: &str, orig_after: &str, card_name: &str) -> TriggerEvent {
    let stop = lower_after
        .find(',')
        .or_else(|| lower_after.find('.'))
        .unwrap_or(lower_after.len());
    let chunk = lower_after[..stop].trim();
    let orig_chunk = orig_after[..orig_after.len().min(stop)].trim();

    if let Some(ev) = named_trigger(chunk) {
        return TriggerEvent::named(ev);
    }
    if let Some((ev, subject)) = self_named_trigger(chunk, orig_chunk, card_name) {
        return TriggerEvent {
            event: ev.into(),
            player: None,
            filter: None,
            text: Some(subject),
        };
    }
    TriggerEvent::raw(orig_chunk)
}

fn named_trigger(chunk: &str) -> Option<&'static str> {
    // P0 — self ETB / dies
    if matches!(
        chunk,
        "this creature enters"
            | "this artifact enters"
            | "this enchantment enters"
            | "this aura enters"
            | "this vehicle enters"
            | "this land enters"
            | "this equipment enters"
            | "this permanent enters"
    ) {
        return Some("etb");
    }
    if chunk == "this creature dies" {
        return Some("dies");
    }

    // P0 — common board events
    if chunk == "a creature you control attacks alone" {
        return Some("attacks_alone");
    }
    if chunk == "another villain you control enters" {
        return Some("etb_other_villain");
    }
    if chunk == "a villain you control enters" {
        return Some("etb_villain");
    }
    if chunk == "you cast a noncreature spell" {
        return Some("cast_noncreature_spell");
    }

    // P1 — you / phase
    if chunk == "you attack" {
        return Some("you_attack");
    }
    if chunk == "you gain life" {
        return Some("you_gain_life");
    }
    if chunk == "you draw a card" {
        return Some("you_draw_a_card");
    }
    if chunk == "your end step" {
        return Some("your_end_step");
    }
    if chunk == "your first main phase" {
        return Some("your_first_main");
    }

    // P1 — attached / cast targeting
    if chunk == "equipped creature attacks" {
        return Some("equipped_attacks");
    }
    if chunk == "equipped creature attacks alone" {
        return Some("equipped_attacks_alone");
    }
    if chunk == "equipped creature becomes tapped" {
        return Some("equipped_becomes_tapped");
    }
    if chunk == "enchanted creature attacks or blocks" {
        return Some("enchanted_attacks_or_blocks");
    }
    if chunk == "you cast a spell that targets a creature you control" {
        return Some("cast_spell_targeting_creature_you_control");
    }

    // Extra stable P1 from MSH frequency
    if chunk == "another creature you control enters" {
        return Some("etb_other_creature");
    }
    if chunk == "a creature you control enters" {
        return Some("etb_creature_you_control");
    }
    if chunk == "an artifact you control enters" {
        return Some("etb_artifact_you_control");
    }
    if chunk == "another artifact you control enters" {
        return Some("etb_other_artifact");
    }
    if chunk == "a villain you control dies" {
        return Some("dies_villain");
    }
    if chunk == "you discard a card" {
        return Some("you_discard_a_card");
    }
    if chunk == "you cast a villain spell" {
        return Some("cast_villain_spell");
    }
    if chunk == "landfall" || chunk == "a land you control enters" {
        return Some("landfall");
    }
    if chunk == "one or more merfolk you control attack a player" {
        return Some("merfolk_attack_player");
    }
    if chunk == "a creature you control becomes tapped during your turn" {
        return Some("creature_tapped_during_your_turn");
    }
    if chunk == "an equipment you control enters" {
        return Some("etb_equipment_you_control");
    }
    if chunk == "an attacking creature you control dies" {
        return Some("dies_attacking_creature_you_control");
    }
    if chunk == "an equipped creature you control attacks" {
        return Some("equipped_creature_you_control_attacks");
    }
    if chunk == "you put a +1/+1 counter on another creature" {
        return Some("put_p1p1_on_other_creature");
    }
    if chunk == "you put a +1/+1 counter on a creature" {
        return Some("put_p1p1_on_a_creature");
    }
    if chunk == "a player or permanent becomes the target of an ability you control" {
        return Some("ability_targets_player_or_permanent");
    }
    if chunk == "one or more heroes you control deal damage to a player" {
        return Some("heroes_deal_damage_to_player");
    }
    if chunk == "another nonland permanent you control is returned to its owner's hand" {
        return Some("other_nonland_returned_to_hand");
    }

    None
}

/// `{CardName} enters/attacks/dies…` → named event + subject operand in `text`.
fn self_named_trigger(
    chunk_lower: &str,
    chunk_orig: &str,
    card_name: &str,
) -> Option<(&'static str, String)> {
    let suffixes: &[(&str, &str)] = &[
        (" becomes tapped to pay a teamwork cost", "tapped_teamwork_named"),
        (" enters or attacks", "etb_or_attacks_named"),
        (" attacks alone", "attacks_alone_named"),
        (" deals combat damage to a player", "combat_damage_to_player_named"),
        (" is dealt damage", "dealt_damage_named"),
        (" enters", "etb_named"),
        (" enter", "etb_named"),
        (" attacks", "attacks_named"),
        (" dies", "dies_named"),
    ];
    for (suf, ev) in suffixes {
        if let Some(subj_l) = chunk_lower.strip_suffix(suf) {
            let subj_l = subj_l.trim();
            if name_matches_subject(subj_l, card_name) {
                let suf_chars = suf.chars().count();
                let orig_chars: Vec<char> = chunk_orig.chars().collect();
                if orig_chars.len() >= suf_chars {
                    let subj: String = orig_chars[..orig_chars.len() - suf_chars]
                        .iter()
                        .collect::<String>()
                        .trim()
                        .to_string();
                    return Some((*ev, subj));
                }
            }
        }
    }
    None
}

fn name_matches_subject(subject_lower: &str, card_name: &str) -> bool {
    let card = card_name.to_ascii_lowercase();
    if subject_lower.is_empty() {
        return false;
    }
    if subject_lower == card {
        return true;
    }
    // "Bullseye" ↔ "Bullseye, Death Dealer"; "Thor" ↔ "Thor, God of Thunder"
    if card.starts_with(subject_lower) {
        let rest = &card[subject_lower.len()..];
        return rest.is_empty()
            || rest.starts_with(',')
            || rest.starts_with(' ')
            || rest.starts_with("//");
    }
    // DFC front: "Bruce Banner // The Incredible Hulk" — match either face short name
    if let Some((a, b)) = card.split_once(" // ") {
        return name_matches_subject(subject_lower, a) || name_matches_subject(subject_lower, b);
    }
    false
}

fn strip_once_per_turn(s: &str) -> (String, bool) {
    let lower = s.to_ascii_lowercase();
    const PHRASE: &str = "this ability triggers only once each turn";
    if let Some(idx) = lower.rfind(PHRASE) {
        let head = s[..idx].trim().trim_end_matches('.').trim().to_string();
        (head, true)
    } else {
        (s.to_string(), false)
    }
}

fn payoff_effects(body: &str) -> Vec<Effect> {
    let payoff = if let Some(idx) = body.find(',') {
        body[idx + 1..].trim().trim_end_matches('.')
    } else {
        body.trim().trim_end_matches('.')
    };
    crate::compile::parse_effect_text(payoff)
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/triggered_generic.rs"]
mod tests;
