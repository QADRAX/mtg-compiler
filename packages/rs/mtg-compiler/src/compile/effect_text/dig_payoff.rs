//! Dig payoffs after Look/Reveal (cast/put from among, put rest, put from hand).

use crate::ir::{Effect, ObjectFilter, QuantitySpec, Zone};
use crate::np;

pub(super) fn try_dig_payoff(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');

    if let Some(fx) = try_may_cast_from_among(lower, text) {
        return Some(fx);
    }
    if let Some(fx) = try_put_from_among(lower, text) {
        return Some(fx);
    }
    if lower == "put the rest into your graveyard" {
        return Some(Effect::PutRest {
            zone: Zone::Graveyard,
        });
    }
    if let Some(fx) = try_put_onto_battlefield(lower, text) {
        return Some(fx);
    }
    None
}

fn try_may_cast_from_among(lower: &str, text: &str) -> Option<Effect> {
    let optional = lower.starts_with("you may cast ");
    let rest = if optional {
        lower.strip_prefix("you may cast ")?
    } else {
        lower.strip_prefix("cast ")?
    };
    if !rest.contains("from among them") {
        return None;
    }
    let without = rest.contains("without paying its mana cost")
        || rest.contains("without paying their mana costs");
    let (before, after_among) = rest.split_once(" from among them")?;
    let filter_part = before.trim().strip_prefix("a ").unwrap_or(before.trim());
    let filter = if filter_part == "spell" || filter_part == "spells" {
        ObjectFilter {
            kind: crate::ir::ObjectKind::Spell,
            ..ObjectFilter::default()
        }
    } else {
        np::parse(filter_part)
    };
    let after_among = after_among.trim();
    // Residual MV / other text → Unknown (no English on the graph).
    let mut residual = after_among.to_string();
    for suffix in [
        " without paying its mana cost",
        " without paying their mana costs",
    ] {
        if let Some(stripped) = residual.strip_suffix(suffix) {
            residual = stripped.trim().to_string();
            break;
        }
    }
    let residual = residual.trim_start_matches(',').trim();
    if !residual.is_empty() {
        return Some(Effect::Unknown);
    }
    let _ = text;
    Some(Effect::MayCastFromAmong {
        optional,
        without_paying_mana_cost: without,
        filter,
    })
}

fn try_put_from_among(lower: &str, text: &str) -> Option<Effect> {
    let optional = lower.starts_with("you may put ");
    let rest = if optional {
        lower.strip_prefix("you may put ")?
    } else if lower.starts_with("put ") {
        lower.strip_prefix("put ")?
    } else {
        return None;
    };
    if !rest.contains("from among them") && !rest.contains("from among those cards") {
        return None;
    }
    let (among, zone) = if rest.contains("from among those cards") {
        (
            " from among those cards",
            if rest.contains("into your hand") {
                Zone::Hand
            } else if rest.contains("onto the battlefield") {
                Zone::Battlefield
            } else {
                return None;
            },
        )
    } else if rest.contains("onto the battlefield") {
        (" from among them", Zone::Battlefield)
    } else if rest.contains("into your hand") {
        (" from among them", Zone::Hand)
    } else {
        return None;
    };
    let before = rest.split(among).next()?.trim();
    let quantity = if before.starts_with("any number of ") {
        Some(QuantitySpec::OneOrMore)
    } else {
        None
    };
    let mut np_s = before
        .strip_prefix("any number of ")
        .unwrap_or(before)
        .trim();
    np_s = np_s.strip_prefix("a ").unwrap_or(np_s).trim();
    let filter = np::parse(np_s);
    if filter.is_empty_match() {
        return None;
    }
    let _ = text;
    Some(Effect::PutFromAmong {
        filter,
        zone,
        optional,
        quantity,
    })
}

fn try_put_onto_battlefield(lower: &str, text: &str) -> Option<Effect> {
    // you may put a land card from your hand onto the battlefield tapped
    let optional = lower.starts_with("you may put ");
    let rest = if optional {
        lower.strip_prefix("you may put ")?
    } else {
        lower.strip_prefix("put ")?
    };
    if !rest.contains("from your hand") || !rest.contains("onto the battlefield") {
        return None;
    }
    if rest.contains("from among them") {
        return None;
    }
    let tapped = rest.contains("onto the battlefield tapped");
    let filter_s = rest.split(" from your hand").next()?.trim();
    let filter_s = filter_s.strip_prefix("a ").unwrap_or(filter_s);
    let filter = np::parse(filter_s);
    let _ = text;
    Some(Effect::PutOntoBattlefield {
        filter,
        from: Zone::Hand,
        optional,
        tapped,
    })
}
