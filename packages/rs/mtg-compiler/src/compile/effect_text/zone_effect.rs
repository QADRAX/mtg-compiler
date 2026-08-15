//! Compile look / reveal / search / counter into typed IR.

use crate::ir::{Effect, SearchPut, Zone};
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

pub(super) fn try_reveal(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    // Typed Reveal is “reveal … from among them …”; plain “reveal the top N …” stays residual.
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

pub(super) fn try_counter(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    let rest = lower.strip_prefix("counter ")?;
    let filter_t = if text.len() >= 8 && text[..8].eq_ignore_ascii_case("counter ") {
        text[8..].trim()
    } else {
        rest
    };
    Some(Effect::CounterSpell {
        filter: np::parse(filter_t),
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
