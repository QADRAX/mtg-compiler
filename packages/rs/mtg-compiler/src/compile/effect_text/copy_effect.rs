//! Compile “becomes a copy of” / “copy …” into typed IR.

use crate::compile::patterns::parse_activated_line;
use crate::ir::{Ability, CopyExcept, CopySpec, Duration, Effect, ObjectRef, Restriction};
use crate::lexicon::is_keyword;
use crate::np;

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

pub(super) fn try_becomes_copy(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    let marker = " becomes a copy of ";
    let idx = lower.find(marker)?;
    let before_l = lower[..idx].trim();
    let before_t = text[..idx].trim();
    let after_l = lower[idx + marker.len()..].trim();
    let after_t = text[idx + marker.len()..].trim();

    let (source_l, source_t, except_l, except_t) = split_except(after_l, after_t);

    let (mut duration, subject_l, subject_t) = peel_leading_duration(before_l, before_t);
    let (dur2, source_l, source_t) = peel_trailing_duration(source_l, source_t);
    if duration.is_none() {
        duration = dur2;
    }

    if subject_l.is_empty() || source_l.is_empty() {
        return Some(keep_becomes_copy(text));
    }

    let subject = Some(parse_copy_subject(subject_l, subject_t));
    let source = parse_copy_source(source_l, source_t);

    let except = if let (Some(el), Some(et)) = (except_l, except_t) {
        match parse_copy_except(el, et) {
            Some(ex) => ex,
            None => return Some(keep_becomes_copy(text)),
        }
    } else {
        CopyExcept::default()
    };

    Some(Effect::BecomesCopy {
        subject,
        spec: CopySpec {
            source,
            except,
            duration,
        },
    })
}

pub(super) fn try_copy(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    if !lower.starts_with("copy ") {
        return None;
    }
    let rest_l = lower["copy ".len()..].trim();
    let rest_t = if text.len() >= 5 && text[..5].eq_ignore_ascii_case("copy ") {
        text[5..].trim()
    } else {
        rest_l
    };
    if rest_l.is_empty() {
        return Some(Effect::Copy {
            what: ObjectRef::filter_text(""),
        });
    }
    let what = parse_copy_source(rest_l, rest_t);
    Some(Effect::Copy { what })
}

fn keep_becomes_copy(_text: &str) -> Effect {
    Effect::Unknown
}

fn split_except<'a>(
    after_l: &'a str,
    after_t: &'a str,
) -> (&'a str, &'a str, Option<&'a str>, Option<&'a str>) {
    for sep in [", except ", " except "] {
        if let Some(i) = after_l.find(sep) {
            return (
                after_l[..i].trim(),
                after_t[..i].trim(),
                Some(after_l[i + sep.len()..].trim()),
                Some(after_t[i + sep.len()..].trim()),
            );
        }
    }
    (after_l, after_t, None, None)
}

fn peel_leading_duration<'a>(
    before_l: &'a str,
    before_t: &'a str,
) -> (Option<Duration>, &'a str, &'a str) {
    for phrase in [
        "until this aura leaves the battlefield",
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

fn peel_trailing_duration<'a>(
    source_l: &'a str,
    source_t: &'a str,
) -> (Option<Duration>, &'a str, &'a str) {
    for phrase in [
        "until this aura leaves the battlefield",
        "until the end of your next turn",
        "until your next turn",
        "until end of turn",
    ] {
        if let Some(rest) = source_l.strip_suffix(phrase) {
            let rest_l = rest.trim_end_matches(',').trim();
            let rest_t = if source_t.len() >= phrase.len()
                && source_t[source_t.len() - phrase.len()..].eq_ignore_ascii_case(phrase)
            {
                source_t[..source_t.len() - phrase.len()]
                    .trim_end_matches(',')
                    .trim()
            } else {
                rest_l
            };
            return (Duration::parse_english(phrase), rest_l, rest_t);
        }
    }
    (None, source_l, source_t)
}

fn parse_copy_subject(lower: &str, orig: &str) -> ObjectRef {
    let l = lower.trim();
    let o = orig.trim();
    if l.starts_with("target ")
        || l.starts_with("enchanted creature")
        || l.starts_with("equipped creature")
    {
        ObjectRef::Filter {
            filter: np::parse(o),
        }
    } else {
        super::printed_ref(o)
    }
}

fn parse_copy_source(lower: &str, orig: &str) -> ObjectRef {
    let l = lower.trim();
    let o = orig.trim();
    if l.starts_with("target ")
        || l.starts_with("up to one target ")
        || l.starts_with("up to one other target ")
        || l.starts_with("a second target ")
        || l.starts_with("another target ")
    {
        ObjectRef::Target {
            filter: np::parse(o),
        }
    } else {
        super::printed_ref(o)
    }
}

fn parse_copy_except(lower: &str, orig: &str) -> Option<CopyExcept> {
    let mut ex = CopyExcept::default();
    let mut work_l = lower.trim().to_string();
    let mut work_t = orig.trim().to_string();

    // Quoted abilities.
    while let Some(start) = work_l.find('"') {
        let after = start + 1;
        let Some(end_rel) = work_l[after..].find('"') else {
            break;
        };
        let end = after + end_rel;
        let quoted = work_t
            .get(after..end)
            .unwrap_or(&work_l[after..end])
            .to_string();
        ex.abilities.push(parse_copy_except_ability(&quoted));
        let mut next_l = String::new();
        next_l.push_str(&work_l[..start]);
        next_l.push_str(&work_l[end + 1..]);
        let mut next_t = String::new();
        next_t.push_str(&work_t[..start.min(work_t.len())]);
        if end + 1 <= work_t.len() {
            next_t.push_str(&work_t[end + 1..]);
        }
        work_l = next_l;
        work_t = next_t;
    }

    // Name: his/its/her name is …
    for name_pref in ["his name is ", "its name is ", "her name is "] {
        if let Some(i) = work_l.find(name_pref) {
            let after = i + name_pref.len();
            let end = work_l[after..]
                .find(" and he's ")
                .or_else(|| work_l[after..].find(" and she's "))
                .or_else(|| work_l[after..].find(" and it's "))
                .or_else(|| work_l[after..].find(", he's "))
                .or_else(|| work_l[after..].find(", she's "))
                .or_else(|| work_l[after..].find(", it's "))
                .or_else(|| work_l[after..].find(", and he "))
                .or_else(|| work_l[after..].find(", and she "))
                .or_else(|| work_l[after..].find(", and it "))
                .or_else(|| work_l[after..].find(" and he"))
                .map(|r| after + r)
                .unwrap_or(work_l.len());
            let name = work_t.get(after..end).unwrap_or(&work_l[after..end]).trim();
            let name = name.trim_end_matches(',').trim();
            if !name.is_empty() {
                ex.name = Some(name.to_string());
            }
            let mut next_l = String::new();
            next_l.push_str(work_l[..i].trim_end_matches(',').trim_end());
            let rest = work_l[end..].trim_start_matches(',').trim();
            let rest = rest.strip_prefix("and ").unwrap_or(rest).trim();
            if !next_l.is_empty() && !rest.is_empty() {
                next_l.push_str(", ");
            }
            next_l.push_str(rest);
            work_l = next_l;
            // Recover casing for remainder from orig when possible
            work_t = work_l.clone();
            break;
        }
    }

    if work_l.contains("isn't legendary") || work_l.contains("is not legendary") {
        ex.set_legendary = Some(false);
        work_l = work_l
            .replace("it isn't legendary", "")
            .replace("isn't legendary", "")
            .replace("is not legendary", "");
        work_t = work_t
            .replace("it isn't legendary", "")
            .replace("isn't legendary", "")
            .replace("is not legendary", "");
    }

    if work_l.contains("in addition to his other types")
        || work_l.contains("in addition to its other types")
        || work_l.contains("in addition to her other types")
    {
        ex.in_addition_to_other_types = true;
        for p in [
            "in addition to his other types",
            "in addition to its other types",
            "in addition to her other types",
        ] {
            work_l = work_l.replace(p, "");
            // case-insensitive replace on orig is harder; rebuild from lower positions later
        }
        work_t = work_t
            .replace("in addition to his other types", "")
            .replace("in addition to its other types", "")
            .replace("in addition to her other types", "");
    }

    // has/gains keywords
    for verb in ["has ", "gains ", "have ", "gain "] {
        while let Some(i) = work_l.find(verb) {
            // only "he has" / "and he has" / "it has"
            let slice = work_l[i + verb.len()..].trim();
            let kw_end = slice
                .find(',')
                .or_else(|| slice.find(" and "))
                .unwrap_or(slice.len());
            let kw_phrase = slice[..kw_end].trim();
            if kw_phrase.is_empty() {
                break;
            }
            for part in kw_phrase.split(" and ") {
                let slug = part.trim().to_ascii_lowercase().replace(' ', "_");
                if is_keyword(&slug) || slug.chars().all(|c| c.is_ascii_alphabetic() || c == '_') {
                    ex.keywords.push(slug);
                }
            }
            let remove_from = work_l[..i]
                .rfind("he ")
                .or_else(|| work_l[..i].rfind("she "))
                .or_else(|| work_l[..i].rfind("it "))
                .or_else(|| work_l[..i].rfind("and "))
                .unwrap_or(i);
            let remove_to = i + verb.len() + kw_end;
            work_l = format!(
                "{}{}",
                work_l[..remove_from].trim_end_matches(',').trim_end(),
                work_l
                    .get(remove_to..)
                    .unwrap_or("")
                    .trim_start_matches(',')
                    .trim_start()
            );
            // Approximate work_t cleanup
            work_t = work_l.clone(); // casing lost for residual; ok if residual empty
        }
    }

    // he's a legendary … / she's a … / it's a …
    let type_prefixes = [
        "he's a ",
        "she's a ",
        "it's a ",
        "it is a ",
        "he is a ",
        "she is a ",
    ];
    for pref in type_prefixes {
        if let Some(i) = work_l.find(pref) {
            let body_l = work_l[i + pref.len()..].trim();
            let body_t = work_t.get(i + pref.len()..).unwrap_or(body_l).trim();
            parse_type_phrase(body_l, body_t, &mut ex);
            work_l = work_l[..i].trim_end_matches(',').trim_end().to_string();
            let _ = work_t; // casing for type body already consumed
            work_t.clear();
            break;
        }
    }

    // Bare "legendary" leftover
    if work_l.contains("legendary") && ex.set_legendary.is_none() {
        ex.set_legendary = Some(true);
        work_l = work_l.replace("legendary", "");
    }

    let residual_s = work_l.replace(',', " ");
    let residual: Vec<&str> = residual_s
        .split_whitespace()
        .filter(|w| !w.is_empty() && *w != "and" && *w != "a" && *w != "an")
        .collect();
    if !residual.is_empty() {
        return None;
    }
    Some(ex)
}

fn parse_type_phrase(lower: &str, orig: &str, ex: &mut CopyExcept) {
    let mut words_l: Vec<&str> = lower
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty() && *w != "and" && *w != "a" && *w != "an")
        .collect();
    let words_t: Vec<&str> = orig
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty() && !w.eq_ignore_ascii_case("and") && *w != "a" && *w != "an")
        .collect();
    if words_l.first().copied() == Some("legendary") {
        ex.set_legendary = Some(true);
        words_l.remove(0);
    }
    if let Some(pt) = words_l.first().copied() {
        if let Some((p, t)) = pt.split_once('/') {
            if p.chars().all(|c| c.is_ascii_digit()) && t.chars().all(|c| c.is_ascii_digit()) {
                ex.power = Some(p.to_string());
                ex.toughness = Some(t.to_string());
                words_l.remove(0);
            }
        }
    }
    let skip = words_t.len().saturating_sub(words_l.len());
    let rest_t: Vec<&str> = words_t.into_iter().skip(skip).collect();
    for (i, w) in words_l.iter().enumerate() {
        let printed = rest_t.get(i).copied().unwrap_or(*w);
        if CARD_TYPES.contains(w) {
            ex.types.push((*w).to_string());
        } else {
            // Prefer printed casing for subtypes.
            let sub = if printed.chars().next().is_some_and(|c| c.is_uppercase()) {
                printed.to_string()
            } else {
                let mut cs = printed.chars();
                match cs.next() {
                    Some(f) => f.to_uppercase().collect::<String>() + cs.as_str(),
                    None => printed.to_string(),
                }
            };
            ex.subtypes.push(sub);
        }
    }
}

fn parse_copy_except_ability(text: &str) -> Ability {
    let trimmed = text.trim().trim_end_matches('.').trim();
    if trimmed.is_empty() {
        return Ability::Unknown;
    }
    if trimmed.eq_ignore_ascii_case("this token attacks each combat if able") {
        return Ability::StaticAbility {
            name: None,
            layer: None,
            condition: None,
            restrictions: vec![Restriction::MustAttack],
            effects: vec![],
            resolution: crate::ir::ResolutionKind::StaticContinuous,
        };
    }
    if let Some(ab) = parse_activated_line(trimmed, None) {
        let closed = match &ab {
            Ability::ActivatedAbility {
                effects: Some(eff), ..
            } if !eff.is_empty() && !eff.iter().any(|e| matches!(e, Effect::Unknown)) => true,
            _ => false,
        };
        return if closed { ab } else { Ability::Unknown };
    }
    if is_keyword(trimmed) {
        return Ability::keyword(trimmed.to_ascii_lowercase().replace(' ', "_"));
    }
    Ability::Unknown
}
