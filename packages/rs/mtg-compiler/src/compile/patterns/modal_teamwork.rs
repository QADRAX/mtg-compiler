//! Teamwork additional cost + modal choose (spell or triggered).

use crate::compile::ability_word::split_mode_ability_word;
use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::{Ability, AdditionalCost, CostPatch, Mode, Modal, TriggerEvent};

/// Parses `Teamwork N` into a cost patch (not an ability).
pub fn try_parse_teamwork(
    _raw: &str,
    stripped: &str,
    _ctx: &PatternCtx<'_>,
) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase();
    if !lower.starts_with("teamwork ") {
        return None;
    }
    let n: i64 = lower
        .trim_start_matches("teamwork ")
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    Some(PatternMatch {
        pattern_id: "",
        abilities: vec![],
        use_lines: vec![],
        cost_patch: Some(CostPatch::additional(AdditionalCost::teamwork(n))),
    })
}

/// Parses choose-one (+ bullets) into a spell or triggered modal ability.
pub fn try_parse_modal(raw: &str, stripped: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower_raw = raw.to_ascii_lowercase();
    let lower_stripped = stripped.to_ascii_lowercase();
    if !has_choose(&lower_raw) && !has_choose(&lower_stripped) {
        return None;
    }
    if !raw.contains('•') {
        return None;
    }
    let modes: Vec<_> = raw
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with('•'))
        .map(|l| {
            let text = l.trim_start_matches('•').trim();
            let (name, body) = split_mode_ability_word(text);
            let mut mode = Mode::with_effects(crate::compile::parse_effect_text(body));
            mode.name = name;
            mode
        })
        .collect();
    if modes.is_empty() {
        return None;
    }
    let choose = choose_kind(&lower_raw);
    let modal = Modal { choose, modes };

    if let Some(when) = trigger_when(&lower_raw, raw, &ctx.card.name) {
        return Some(PatternMatch::abilities(
            "",
            vec![Ability::TriggeredAbility {
                name: None,
                when: Some(when),
                condition: None,
                restrictions: vec![],
                effects: vec![],
                modal: Some(modal),
                limits: None,
                oracle_paragraph: None,
            }],
        ));
    }

    Some(PatternMatch::abilities(
        "",
        vec![Ability::SpellAbility {
            effects: None,
            modal: Some(modal),
            oracle_paragraph: None,
        }],
    ))
}

fn has_choose(lower: &str) -> bool {
    lower.contains("choose one")
        || lower.contains("choose two")
        || lower.contains("choose up to")
        || lower.contains("choose that many")
}

fn choose_kind(lower: &str) -> String {
    if lower.contains("using teamwork") {
        "one_or_both_if_teamwork".into()
    } else if lower.contains("that hasn't been chosen") {
        "one_not_chosen_this_turn".into()
    } else if lower.contains("choose one or both") {
        "one_or_both".into()
    } else if lower.contains("choose up to that many") {
        "up_to_that_many".into()
    } else if lower.contains("choose up to x") {
        "up_to_x".into()
    } else if lower.contains("choose two") {
        "two".into()
    } else {
        "one".into()
    }
}

fn trigger_when(lower: &str, raw: &str, card_name: &str) -> Option<TriggerEvent> {
    let header = lower.split('•').next().unwrap_or(lower);
    let header_orig = raw.split('•').next().unwrap_or(raw);
    if header.contains("whenever you cast a noncreature spell") {
        return Some(TriggerEvent::named("cast_noncreature_spell"));
    }
    if header.contains("whenever another nontoken hero you control enters") {
        return Some(TriggerEvent::filtered(
            "etb",
            crate::ir::ObjectFilter {
                characteristics: crate::ir::Characteristics {
                    subtypes: vec!["Hero".into()],
                    ..Default::default()
                },
                context: crate::ir::MatchContext {
                    controller: Some(crate::ir::ControllerRef::You),
                    another: true,
                    nontoken: true,
                    ..Default::default()
                },
                ..Default::default()
            },
        ));
    }
    if header.contains("becomes tapped") {
        return Some(TriggerEvent::named("becomes_tapped"));
    }
    if header.contains("at the beginning of your upkeep") {
        return Some(TriggerEvent::named("upkeep"));
    }
    if let Some(when) = named_etb_modal(header, header_orig, card_name) {
        return Some(when);
    }
    if header.contains("when ") && header.contains(" enters") {
        return Some(TriggerEvent::named("etb"));
    }
    if header.starts_with("whenever ") || header.starts_with("when ") || header.starts_with("at the ")
    {
        return Some(TriggerEvent::raw(header.trim().trim_end_matches(',')));
    }
    None
}

fn named_etb_modal(header_lower: &str, header_orig: &str, card_name: &str) -> Option<TriggerEvent> {
    // Header is `When Name enters, choose one —` — only the when-clause matters.
    let chunk = header_lower
        .split(',')
        .next()
        .unwrap_or(header_lower)
        .trim();
    let chunk_orig = header_orig.split(',').next().unwrap_or(header_orig).trim();
    let (subj_l, suf) = if let Some(s) = chunk.strip_prefix("when ") {
        if let Some(s) = s.strip_suffix(" enters") {
            (s.trim(), " enters")
        } else {
            return None;
        }
    } else {
        return None;
    };
    let card = card_name.to_ascii_lowercase();
    let ok = subj_l == card
        || (card.starts_with(subj_l)
            && ({
                let rest = &card[subj_l.len()..];
                rest.is_empty() || rest.starts_with(',') || rest.starts_with(' ')
            }));
    if !ok {
        return None;
    }
    let suf_chars = suf.chars().count();
    let when_chars = "when ".chars().count();
    let orig_chars: Vec<char> = chunk_orig.chars().collect();
    if orig_chars.len() < when_chars + suf_chars {
        return None;
    }
    let subj: String = orig_chars[when_chars..orig_chars.len() - suf_chars]
        .iter()
        .collect::<String>()
        .trim()
        .to_string();
    Some(TriggerEvent {
        event: "etb_named".into(),
        player: None,
        filter: None,
        target_filter: None,
        text: Some(subj),
        counter: None,
    })
}

