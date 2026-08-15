//! Teamwork additional cost + modal choose (spell or triggered).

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
        cost_patch: Some(CostPatch::additional(AdditionalCost::Teamwork {
            power: n,
        })),
    })
}

/// Parses choose-one (+ bullets) into a spell or triggered modal ability.
pub fn try_parse_modal(raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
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
            let text = l.trim_start_matches('•').trim().to_string();
            let body = strip_mode_name(&text);
            Mode::with_effects(crate::compile::parse_effect_text(body))
        })
        .collect();
    if modes.is_empty() {
        return None;
    }
    let choose = choose_kind(&lower_raw);
    let modal = Modal { choose, modes };

    if let Some(when) = trigger_when(&lower_raw) {
        return Some(PatternMatch::abilities(
            "",
            vec![Ability::TriggeredAbility {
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

fn trigger_when(lower: &str) -> Option<TriggerEvent> {
    let header = lower.split('•').next().unwrap_or(lower);
    if header.contains("whenever you cast a noncreature spell") {
        return Some(TriggerEvent::named("cast_noncreature_spell"));
    }
    if header.contains("whenever another nontoken hero you control enters") {
        return Some(TriggerEvent::named("etb_other_nontoken_hero"));
    }
    if header.contains("becomes tapped") {
        return Some(TriggerEvent::named("becomes_tapped"));
    }
    if header.contains("at the beginning of your upkeep") {
        return Some(TriggerEvent::named("upkeep"));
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

fn strip_mode_name(text: &str) -> &str {
    if let Some((_, rest)) = text.split_once('—') {
        if !text.contains(':') && text.split('—').next().map(|s| s.len()).unwrap_or(0) <= 32 {
            return rest.trim();
        }
    }
    text
}
