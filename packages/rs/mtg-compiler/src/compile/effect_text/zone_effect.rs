//! Compile look / reveal / search / counter into typed IR.

use crate::ir::{CastCondition, Effect, ObjectFilter, ObjectRef, SearchPut, Zone};
use crate::np;

pub(super) fn try_look(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    // "look at the top N cards of your library" / "look at the top card of your library"
    let rest = lower.strip_prefix("look at the top ")?;
    let (count, after) = if rest.starts_with("card ") {
        (Some(1i64), rest.strip_prefix("card ")?)
    } else if let Some((n_s, rem)) = rest.split_once(" cards ") {
        let n: i64 = n_s.trim().parse().ok().or_else(|| word_number(n_s.trim()))?;
        (Some(n), rem)
    } else {
        return None;
    };
    let after = after.strip_prefix("of ")?.trim();
    let zone = if after.starts_with("your library") || after == "your library" {
        Zone::Library
    } else {
        return None;
    };
    let _ = text;
    Some(Effect::Look {
        zone,
        count,
        anytime: false,
        text: None,
    })
}

/// `Reveal the top N cards of your library`.
pub(super) fn try_reveal_top(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let _ = text;
    let rest = lower.strip_prefix("reveal the top ")?;
    let (count, after) = if rest.starts_with("card ") {
        (Some(1i64), rest.strip_prefix("card ")?)
    } else if let Some((n_s, rem)) = rest.split_once(" cards ") {
        let n: i64 = n_s.trim().parse().ok().or_else(|| word_number(n_s.trim()))?;
        (Some(n), rem)
    } else {
        return None;
    };
    let after = after.strip_prefix("of ")?.trim();
    if !(after.starts_with("your library") || after == "your library") {
        return None;
    }
    Some(Effect::Reveal {
        filter: ObjectFilter::default(),
        count,
        to_hand: false,
        optional: false,
        text: None,
    })
}

pub(super) fn try_reveal(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    // Typed Reveal is “reveal … from among them …”; plain “reveal the top N …” → try_reveal_top.
    if !lower.contains("from among them") {
        return None;
    }
    let optional = lower.starts_with("you may reveal ");
    let rest_l = if optional {
        lower.strip_prefix("you may reveal ")?
    } else {
        lower.strip_prefix("reveal ")?
    };
    let to_hand = rest_l.contains("into your hand") || rest_l.contains("put it into your hand");
    let filter_l = rest_l
        .split(" from among them")
        .next()
        .unwrap_or(rest_l)
        .trim();
    let filter_t = {
        let start = if optional {
            text.to_ascii_lowercase()
                .find("you may reveal ")
                .map(|i| i + "you may reveal ".len())
        } else {
            text.to_ascii_lowercase()
                .find("reveal ")
                .map(|i| i + "reveal ".len())
        };
        if let Some(s) = start {
            let slice = &text[s..];
            let sl = slice.to_ascii_lowercase();
            let end = sl
                .find(" from among them")
                .or_else(|| sl.find(" and put"))
                .unwrap_or(slice.len());
            slice[..end].trim()
        } else {
            filter_l
        }
    };
    if filter_l.is_empty() {
        return None;
    }
    Some(Effect::Reveal {
        filter: np::parse(filter_t),
        count: None,
        to_hand,
        optional,
        text: None,
    })
}

pub(super) fn try_search(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    if !lower.starts_with("search your library for ") {
        return None;
    }
    let shuffle = lower.contains("then shuffle") || lower.ends_with("shuffle");
    let tapped = lower.contains("onto the battlefield tapped");
    let to_bf = lower.contains("onto the battlefield");
    let to_hand = lower.contains("into your hand") || lower.contains("put it into your hand");
    let put = if to_bf {
        SearchPut::Battlefield { tapped }
    } else if to_hand {
        SearchPut::Hand
    } else {
        // Incomplete search (e.g. only "search …") — keep residual
        return Some(Effect::Search {
            zone: Zone::Library,
            filter: np::parse(""),
            put: SearchPut::Hand,
            shuffle,
            text: Some(text.to_string()),
        });
    };
    // Filter between "for " and ", put"
    let after_for = lower.strip_prefix("search your library for ")?;
    let filter_end = after_for
        .find(", put ")
        .or_else(|| after_for.find(" put "))
        .unwrap_or(after_for.len());
    let filter_l = after_for[..filter_end].trim();
    let filter_t = {
        let tl = text.to_ascii_lowercase();
        let Some(i) = tl.find("search your library for ") else {
            return None;
        };
        let slice = &text[i + "search your library for ".len()..];
        let sl = slice.to_ascii_lowercase();
        let end = sl
            .find(", put ")
            .or_else(|| sl.find(" put "))
            .unwrap_or(slice.len());
        slice[..end].trim()
    };
    if filter_l.is_empty() {
        return None;
    }
    Some(Effect::Search {
        zone: Zone::Library,
        filter: np::parse(filter_t),
        put,
        shuffle,
        text: None,
    })
}

/// `Counter that spell unless … pays {4} instead if this spell was cast using teamwork.`
pub(super) fn try_counter_teamwork_instead(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    const TAIL: &str = " instead if this spell was cast using teamwork";
    if !lower.contains(TAIL) && !lower.ends_with(TAIL.trim_start()) {
        // allow without leading space variants
        if !lower.contains("instead if this spell was cast using teamwork") {
            return None;
        }
    }
    let cut = lower.find(" instead if this spell was cast using teamwork")?;
    let head_l = lower[..cut].trim();
    let head_t = {
        let tl = text.to_ascii_lowercase();
        let Some(i) = tl.find(" instead if this spell was cast using teamwork") else {
            return None;
        };
        text[..i].trim()
    };
    let inner = try_counter(head_l, head_t)?;
    let Effect::CounterSpell {
        what,
        unless_pays,
        text: None,
    } = inner
    else {
        return None;
    };
    Some(Effect::IfCast {
        when: CastCondition::additional_paid("teamwork"),
        instead: true,
        effects: vec![Effect::CounterSpell {
            what,
            unless_pays,
            text: None,
        }],
        text: None,
    })
}

pub(super) fn try_counter(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    if lower.contains("instead if this spell was cast using teamwork") {
        return None;
    }
    let rest = lower.strip_prefix("counter ")?;
    let rest_orig = if text.len() >= 8 && text[..8].eq_ignore_ascii_case("counter ") {
        text[8..].trim()
    } else {
        rest
    };
    const UNLESS: &str = " unless its controller pays ";
    let (head_l, unless_pays) = if let Some(i) = rest.find(UNLESS) {
        let mana = rest[i + UNLESS.len()..].trim().trim_end_matches('.');
        (&rest[..i], Some(mana.to_string()))
    } else {
        (rest, None)
    };
    let head_orig = {
        let ol = rest_orig.to_ascii_lowercase();
        if let Some(i) = ol.find(UNLESS) {
            rest_orig[..i].trim()
        } else {
            rest_orig.trim()
        }
    };
    let what = if head_l.starts_with("target ") {
        ObjectRef::Target {
            filter: np::parse(head_orig),
        }
    } else {
        ObjectRef::from_printed(head_orig)
    };
    Some(Effect::CounterSpell {
        what,
        unless_pays,
        text: None,
    })
}

/// Fallback: keep full look/reveal/cast-from-among English as Look residual or Clause via caller.
pub(super) fn look_reveal_keep_text(text: &str) -> Effect {
    Effect::Look {
        zone: Zone::Library,
        count: None,
        anytime: false,
        text: Some(text.trim().trim_end_matches('.').to_string()),
    }
}

fn word_number(s: &str) -> Option<i64> {
    Some(match s {
        "one" => 1,
        "two" => 2,
        "three" => 3,
        "four" => 4,
        "five" => 5,
        "six" => 6,
        "seven" => 7,
        "eight" => 8,
        "nine" => 9,
        "ten" => 10,
        _ => return None,
    })
}
