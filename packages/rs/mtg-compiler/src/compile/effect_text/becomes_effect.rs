//! Compile “becomes a …” (non-copy) into typed `TypeChange`.

use crate::ir::{Duration, Effect, ObjectRef, TypeChange};
use crate::lexicon::is_keyword;

const CARD_TYPES: &[&str] = &[
    "artifact",
    "creature",
    "enchantment",
    "land",
    "planeswalker",
    "battle",
    "kindred",
    "tribal",
    "instant",
    "sorcery",
];

pub(super) fn try_becomes(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    if !lower.contains(" becomes a ") || lower.contains(" becomes a copy of ") {
        return None;
    }
    // Conditional gate stays keep-text until If-effect IR (Iron Man Armor).
    if lower.starts_with("if ") {
        return Some(keep_becomes(text));
    }
    let marker = " becomes a ";
    let idx = lower.find(marker)?;
    let before_l = lower[..idx].trim();
    let before_t = text[..idx].trim();
    let after_l = lower[idx + marker.len()..].trim();
    let after_t = text[idx + marker.len()..].trim();

    let (mut duration, subject_l, subject_t) = peel_leading_duration(before_l, before_t);
    let (dur2, after_l, after_t) = peel_trailing_duration(after_l, after_t);
    if duration.is_none() {
        duration = dur2;
    }

    let subject = if subject_l.is_empty() {
        None
    } else {
        Some(ObjectRef::from_printed(subject_t))
    };

    let Some(change) = parse_type_change(after_l, after_t) else {
        return Some(keep_becomes(text));
    };
    if change.is_empty() {
        return Some(keep_becomes(text));
    }

    Some(Effect::Becomes {
        subject,
        change,
        duration,
        text: None,
    })
}

fn keep_becomes(text: &str) -> Effect {
    Effect::Becomes {
        subject: None,
        change: TypeChange::default(),
        duration: None,
        text: Some(text.to_string()),
    }
}

fn peel_leading_duration<'a>(before_l: &'a str, before_t: &'a str) -> (Option<Duration>, &'a str, &'a str) {
    for phrase in [
        "until the end of your next turn",
        "until your next turn",
        "until end of turn",
    ] {
        if let Some(rest) = before_l.strip_prefix(phrase) {
            let rest_l = rest.trim_start_matches(',').trim();
            let rest_t = before_t
                .get(phrase.len()..)
                .unwrap_or("")
                .trim_start_matches(',')
                .trim();
            return (Duration::parse_english(phrase), rest_l, rest_t);
        }
    }
    (None, before_l, before_t)
}

fn peel_trailing_duration<'a>(body_l: &'a str, body_t: &'a str) -> (Option<Duration>, &'a str, &'a str) {
    for phrase in [
        "until the end of your next turn",
        "until your next turn",
        "until end of turn",
    ] {
        if let Some(rest) = body_l.strip_suffix(phrase) {
            let rest_l = rest.trim_end_matches(',').trim();
            let rest_t = if body_t.len() >= phrase.len()
                && body_t[body_t.len() - phrase.len()..].eq_ignore_ascii_case(phrase)
            {
                body_t[..body_t.len() - phrase.len()]
                    .trim_end_matches(',')
                    .trim()
            } else {
                rest_l
            };
            return (Duration::parse_english(phrase), rest_l, rest_t);
        }
    }
    (None, body_l, body_t)
}

fn parse_type_change(lower: &str, orig: &str) -> Option<TypeChange> {
    let mut change = TypeChange::default();
    let mut work_l = lower.trim().to_string();
    let mut work_t = orig.trim().to_string();

    // Quoted abilities.
    while let Some(start) = work_l.find('"') {
        let after = start + 1;
        let Some(end_rel) = work_l[after..].find('"') else {
            break;
        };
        let end = after + end_rel;
        let quoted = work_t.get(after..end).unwrap_or(&work_l[after..end]).to_string();
        change.abilities.push(quoted);
        work_l = format!("{}{}", &work_l[..start], &work_l[end + 1..]);
        work_t = work_l.clone();
    }

    // "with base power and toughness N/M"
    if let Some(i) = work_l.find("with base power and toughness ") {
        let after = i + "with base power and toughness ".len();
        let rest = &work_l[after..];
        let (pt, rest2) = rest
            .split_once(|c: char| c.is_whitespace())
            .map(|(a, b)| (a, b.trim()))
            .unwrap_or((rest.trim(), ""));
        if let Some((p, t)) = pt.split_once('/') {
            change.power = Some(p.to_string());
            change.toughness = Some(t.to_string());
        } else {
            return None;
        }
        let before = work_l[..i].trim().trim_end_matches(',').trim();
        work_l = format!("{before} {rest2}").trim().to_string();
        work_t = work_l.clone();
    }

    // "and gains KW…" / "and gain KW…" / "with KW and …"
    for gains in [" and gains ", " and gain "] {
        if let Some(i) = work_l.find(gains) {
            let kw_part = work_l[i + gains.len()..].trim();
            for part in kw_part.split(" and ") {
                let slug = part.trim().to_ascii_lowercase().replace(' ', "_");
                if !slug.is_empty() {
                    change.keywords.push(slug);
                }
            }
            work_l = work_l[..i].trim().to_string();
            work_t = work_l.clone();
            break;
        }
    }

    // Leading "with KW …" after types (Iron Man: with flying and "…")
    if let Some(i) = work_l.find(" with ") {
        let after = work_l[i + " with ".len()..].to_string();
        let mut kw_chunks = Vec::new();
        let mut rest = after.as_str();
        loop {
            let (word, next) = rest
                .split_once(" and ")
                .map(|(a, b)| (a.trim(), b.trim()))
                .unwrap_or((rest.trim(), ""));
            let slug = word.to_ascii_lowercase().replace(' ', "_");
            if is_keyword(&slug) {
                kw_chunks.push(slug);
                rest = next;
                if next.is_empty() {
                    break;
                }
                continue;
            }
            break;
        }
        if !kw_chunks.is_empty() {
            change.keywords.extend(kw_chunks);
            work_l = work_l[..i].trim().to_string();
            work_t = work_l.clone();
        }
    }

    // Remaining: optional N/M then types/subtypes
    let mut words: Vec<&str> = work_l
        .split_whitespace()
        .filter(|w| !w.is_empty())
        .collect();
    if let Some(pt) = words.first().copied() {
        if let Some((p, t)) = pt.split_once('/') {
            if p.chars().all(|c| c.is_ascii_digit()) && t.chars().all(|c| c.is_ascii_digit()) {
                change.power = Some(p.to_string());
                change.toughness = Some(t.to_string());
                words.remove(0);
            }
        }
    }
    let words_t: Vec<&str> = work_t.split_whitespace().collect();
    let skip = words_t.len().saturating_sub(words.len());
    let rest_t: Vec<&str> = words_t.into_iter().skip(skip).collect();
    for (i, w) in words.iter().enumerate() {
        let printed = rest_t.get(i).copied().unwrap_or(*w);
        let wl = w.to_ascii_lowercase();
        if CARD_TYPES.contains(&wl.as_str()) {
            change.types.push(wl);
        } else {
            let sub = if printed.chars().next().is_some_and(|c| c.is_uppercase()) {
                printed.to_string()
            } else {
                let mut cs = printed.chars();
                match cs.next() {
                    Some(f) => f.to_uppercase().collect::<String>() + cs.as_str(),
                    None => printed.to_string(),
                }
            };
            change.subtypes.push(sub);
        }
    }

    Some(change)
}
