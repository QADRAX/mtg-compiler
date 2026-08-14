//! Shared oracle-effect text → typed `Effect` list (never emits `raw_effect`).

use crate::ir::{Effect, Target, TargetFilter};

/// Parses one or more effect sentences into typed IR.
///
/// Unrecognized text becomes [`Effect::Clause`] (compiled opaque clause).
pub fn parse_effect_text(text: &str) -> Vec<Effect> {
    let text = text.trim().trim_end_matches('.').trim();
    if text.is_empty() {
        return vec![];
    }
    // Single-pass: try whole text, else split sentences.
    if let Some(fx) = try_one(text) {
        return fx;
    }
    let parts: Vec<&str> = text
        .split(". ")
        .map(|s| s.trim().trim_end_matches('.'))
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() > 1 {
        let mut out = Vec::new();
        for p in parts {
            out.extend(parse_effect_text(p));
        }
        if !out.is_empty() {
            return out;
        }
    }
    vec![clause(text)]
}

fn clause(text: &str) -> Effect {
    Effect::Clause {
        verb: Some(detect_verb(text)),
        text: text.trim().trim_end_matches('.').to_string(),
    }
}

fn detect_verb(text: &str) -> String {
    let l = text.to_ascii_lowercase();
    for (needle, verb) in [
        ("create ", "create"),
        ("destroy ", "destroy"),
        ("exile ", "exile"),
        ("counter ", "counter"),
        ("draw ", "draw"),
        ("return ", "return"),
        ("put ", "put"),
        ("search ", "search"),
        ("look ", "look"),
        ("reveal ", "reveal"),
        ("mill ", "mill"),
        ("fight", "fight"),
        ("copy ", "copy"),
        ("gain ", "gain"),
        ("gains ", "gain"),
        ("gets ", "pump"),
        ("get ", "pump"),
        ("deals ", "damage"),
        ("deal ", "damage"),
        ("attach ", "attach"),
        ("sacrifice ", "sacrifice"),
        ("discard ", "discard"),
        ("untap ", "untap"),
        ("tap ", "tap"),
        ("scry ", "scry"),
        ("surveil ", "surveil"),
        ("connive", "connive"),
        ("transform ", "transform"),
    ] {
        if l.contains(needle) {
            return verb.into();
        }
    }
    "complex".into()
}

fn try_one(text: &str) -> Option<Vec<Effect>> {
    let lower = text.to_ascii_lowercase();

    if lower == "opponents_cant_cast_during_your_turn"
        || lower == "your opponents can't cast spells during your turn"
    {
        return Some(vec![Effect::OpponentsCantCast {
            during: "your_turn".into(),
        }]);
    }

    if let Some(fx) = try_draw(&lower) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_scry_surveil(&lower) {
        return Some(vec![fx]);
    }
    if lower == "it connives"
        || lower.ends_with(" connives")
        || lower == "connive"
        || lower.starts_with("connive.")
    {
        return Some(vec![Effect::Connive]);
    }
    if lower.starts_with("create ") {
        return Some(vec![Effect::CreateToken {
            text: text.to_string(),
        }]);
    }
    if lower.starts_with("destroy ") {
        return Some(vec![Effect::Destroy {
            filter: text["destroy ".len()..].trim().to_string(),
        }]);
    }
    if lower.starts_with("exile ") {
        return Some(vec![Effect::Exile {
            filter: text["exile ".len()..].trim().to_string(),
        }]);
    }
    if lower.starts_with("counter ") {
        return Some(vec![Effect::CounterSpell {
            text: text.to_string(),
        }]);
    }
    if lower.starts_with("mill ") {
        if let Some(n) = number_after(lower.strip_prefix("mill ")?) {
            return Some(vec![Effect::Mill { amount: n }]);
        }
    }
    if lower.starts_with("search ") {
        return Some(vec![Effect::SearchLibrary {
            text: text.to_string(),
        }]);
    }
    if lower.starts_with("return ") {
        return Some(vec![Effect::Return {
            text: text.to_string(),
        }]);
    }
    if lower.starts_with("look ") || lower.starts_with("reveal ") {
        return Some(vec![Effect::LookOrReveal {
            text: text.to_string(),
        }]);
    }
    if lower.contains(" fight") || lower.starts_with("fight ") || lower.ends_with(" fights")
        || lower.contains(" fights ")
    {
        return Some(vec![Effect::Fight {
            text: text.to_string(),
        }]);
    }
    if let Some(fx) = try_put_counters(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_pump(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_damage(&lower, text) {
        return Some(vec![fx]);
    }
    if let Some(fx) = try_gain_life(&lower) {
        return Some(vec![fx]);
    }
    if lower.starts_with("attach ") {
        return Some(vec![Effect::Attach {
            to: text["attach ".len()..].trim().to_string(),
        }]);
    }
    if lower.starts_with("transform ") {
        return Some(vec![Effect::TransformPermanent {
            text: Some(text.to_string()),
        }]);
    }
    if lower.starts_with("sacrifice this") || lower == "sacrifice it" {
        return Some(vec![Effect::SacrificeSelf]);
    }
    if lower.starts_with("copy ") {
        return Some(vec![Effect::Copy {
            text: text.to_string(),
        }]);
    }

    None
}

fn try_draw(lower: &str) -> Option<Effect> {
    if lower == "draw a card" || lower.starts_with("draw a card.") {
        return Some(Effect::DrawCards { amount: 1 });
    }
    if lower == "draw two cards" {
        return Some(Effect::DrawCards { amount: 2 });
    }
    if lower == "draw three cards" {
        return Some(Effect::DrawCards { amount: 3 });
    }
    if lower == "draw four cards" {
        return Some(Effect::DrawCards { amount: 4 });
    }
    if lower == "draw x cards" {
        return Some(Effect::DrawCards { amount: -1 });
    }
    let rest = lower.strip_prefix("draw ")?;
    if rest.contains(" then ") || rest.contains(" and ") && rest.contains("lose") {
        return None;
    }
    let n = rest.strip_suffix(" cards")?.trim();
    let amount = match n {
        "two" => 2,
        "three" => 3,
        "four" => 4,
        "x" => -1,
        _ => n.parse().ok()?,
    };
    Some(Effect::DrawCards { amount })
}

fn try_scry_surveil(lower: &str) -> Option<Effect> {
    if let Some(rest) = lower.strip_prefix("scry ") {
        let n = rest
            .split_whitespace()
            .next()?
            .trim_end_matches('.')
            .parse()
            .ok()?;
        if rest.contains(" then ") {
            return None;
        }
        return Some(Effect::Scry { amount: n });
    }
    if let Some(rest) = lower.strip_prefix("surveil ") {
        let n = rest
            .split_whitespace()
            .next()?
            .trim_end_matches('.')
            .parse()
            .ok()?;
        return Some(Effect::Surveil { amount: n });
    }
    None
}

fn try_put_counters(lower: &str, _text: &str) -> Option<Effect> {
    if !lower.starts_with("put ") || !lower.contains("counter") {
        return None;
    }
    // put a +1/+1 counter on X / put two +1/+1 counters on X
    let amount = if lower.starts_with("put a ") || lower.starts_with("put an ") {
        1
    } else if lower.starts_with("put two ") {
        2
    } else if lower.starts_with("put three ") {
        3
    } else {
        return None;
    };
    let counter = if lower.contains("+1/+1") {
        "+1/+1"
    } else if lower.contains("plan counter") {
        "plan"
    } else if lower.contains("shield counter") {
        "shield"
    } else if lower.contains("lore counter") {
        "lore"
    } else {
        return None;
    };
    let on = if lower.contains(" on each ") {
        "each"
    } else if lower.contains(" on target ") {
        "target"
    } else if lower.contains(" on this ")
        || lower.contains(" on it")
        || lower.contains(" on him")
        || lower.contains(" on her")
        || lower.contains(" on them")
    {
        "self"
    } else {
        "other"
    };
    // Multi-clause "put … and draw" → leave to splitter / clause
    if lower.contains(" and draw") || lower.contains(" and you") {
        return None;
    }
    Some(Effect::PutCounters {
        counter: counter.into(),
        amount,
        on: on.into(),
    })
}

fn try_pump(lower: &str, text: &str) -> Option<Effect> {
    // target creature gets +N/+M …
    let idx = lower
        .find(" gets +")
        .or_else(|| lower.find(" get +"))
        .or_else(|| lower.find(" gets -"))
        .or_else(|| lower.find(" get -"))?;
    let after = &lower[idx..];
    let after = after
        .strip_prefix(" gets ")
        .or_else(|| after.strip_prefix(" get "))?;
    let (power, toughness, _) = parse_pt(after)?;
    let filter = text[..text.len().min(idx)]
        .trim()
        .trim_end_matches(',')
        .to_string();
    let filter = if filter.is_empty() {
        "self".into()
    } else {
        filter
    };
    Some(Effect::Pump {
        power,
        toughness,
        filter,
        until_end_of_turn: lower.contains("until end of turn"),
    })
}

fn try_damage(lower: &str, text: &str) -> Option<Effect> {
    // deals N damage to …
    let idx = lower.find(" deals ")?;
    let after = &lower[idx + " deals ".len()..];
    let amount = if after.starts_with("x damage") {
        -1
    } else {
        let n = after.split_whitespace().next()?;
        n.parse().ok()?
    };
    if !after.contains("damage") {
        return None;
    }
    let any = lower.contains("to any target");
    Some(Effect::Damage {
        amount,
        targets: if any {
            vec![Target::Target {
                filter: TargetFilter::any_target(),
            }]
        } else {
            vec![Target::Target {
                filter: TargetFilter {
                    any_target: None,
                    text: Some(text.to_string()),
                },
            }]
        },
    })
}

fn try_gain_life(lower: &str) -> Option<Effect> {
    // you gain N life
    let rest = lower.strip_prefix("you gain ")?;
    let n = rest.strip_suffix(" life")?.trim();
    let amount: i64 = match n {
        "one" => 1,
        "two" => 2,
        "three" => 3,
        _ => n.parse().ok()?,
    };
    Some(Effect::GainLife { amount })
}

fn parse_pt(s: &str) -> Option<(i64, i64, &str)> {
    let s = s.trim();
    let bytes = s.as_bytes();
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b'/' {
        return None;
    }
    i += 1;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let (a, b) = s[..i].split_once('/')?;
    Some((a.parse().ok()?, b.parse().ok()?, s[i..].trim()))
}

fn number_after(s: &str) -> Option<i64> {
    let tok = s.split_whitespace().next()?.trim_end_matches('.');
    match tok {
        "one" | "a" | "an" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "x" => Some(-1),
        _ => tok.parse().ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types_create_and_draw() {
        let fx = parse_effect_text("Create a 1/1 white Soldier creature token.");
        assert!(matches!(fx[0], Effect::CreateToken { .. }));
        let fx = parse_effect_text("Draw a card");
        assert!(matches!(fx[0], Effect::DrawCards { amount: 1 }));
    }

    #[test]
    fn opaque_becomes_clause() {
        let fx = parse_effect_text(
            "until your next turn, Absorbing Man becomes a copy of up to one target artifact",
        );
        assert!(matches!(fx[0], Effect::Clause { .. }));
    }
}
