//! English NP → [`ObjectFilter`].

use crate::ir::{ControllerRef, MatchContext, ObjectFilter, ObjectKind, ObjectMatch};
use crate::np::filter_text;

/// Parse a noun phrase into an [`ObjectFilter`].
///
/// Structured when possible; otherwise [`filter_text`] escape.
pub fn parse(np: &str) -> ObjectFilter {
    let trimmed = np.trim().trim_end_matches('.').trim();
    if trimmed.is_empty() {
        return ObjectFilter::default();
    }
    try_parse(trimmed).unwrap_or_else(|| filter_text(trimmed))
}

fn try_parse(np: &str) -> Option<ObjectFilter> {
    let lower = np.to_ascii_lowercase();
    // Pronouns — keep exact printed form (not demonstrative tips).
    if matches!(
        lower.as_str(),
        "he" | "she" | "it" | "they" | "him" | "her" | "them"
    ) {
        return Some(filter_text(np));
    }
    // Demonstrative noun tips (ObjectRef wraps that/those/the/this).
    if let Some(f) = try_demonstrative_tip(&lower) {
        return Some(f);
    }
    if let Some(f) = try_you_and_other(&lower, np) {
        return Some(f);
    }

    // `up to N [target] …`
    let (mut lower, mut orig, up_to) = if let Some((n, rest_l, rest_o)) = strip_up_to(&lower, np)
    {
        (rest_l, rest_o, Some(n))
    } else {
        (lower, np.to_string(), None)
    };

    let targeted;
    if let Some(rest) = lower.strip_prefix("target ") {
        let o = orig
            .strip_prefix("target ")
            .or_else(|| orig.strip_prefix("Target "))
            .unwrap_or(&orig)
            .trim();
        lower = rest.to_string();
        orig = o.to_string();
        targeted = true;
    } else {
        targeted = false;
    }
    let mut f = parse_core_targeted(&lower, &orig, targeted)?;
    if let Some(n) = up_to {
        f.selection.quantity = Some(format!("up_to_{n}"));
    }
    Some(f)
}

/// `up to one …` / `up to 2 …` → (n, remainder_lower, remainder_orig).
fn strip_up_to(lower: &str, orig: &str) -> Option<(i64, String, String)> {
    let rest = lower.strip_prefix("up to ")?;
    let (n, after_l) = take_count_word(rest)?;
    let ol = orig.to_ascii_lowercase();
    let start = ol.find("up to ")? + "up to ".len();
    let after_ol = &ol[start..];
    let (_, after_from_ol) = take_count_word(after_ol)?;
    let skip = after_ol.len() - after_from_ol.len();
    let after_o = orig.get(start + skip..)?.trim().to_string();
    Some((n, after_l.trim().to_string(), after_o))
}

fn take_count_word(s: &str) -> Option<(i64, &str)> {
    let s = s.trim_start();
    for (word, n) in [
        ("one ", 1i64),
        ("two ", 2),
        ("three ", 3),
        ("four ", 4),
        ("five ", 5),
        ("six ", 6),
        ("seven ", 7),
        ("eight ", 8),
        ("nine ", 9),
        ("ten ", 10),
    ] {
        if let Some(rest) = s.strip_prefix(word) {
            return Some((n, rest));
        }
    }
    let mut i = 0usize;
    let b = s.as_bytes();
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return None;
    }
    if i < s.len() && !s[i..].starts_with(' ') && !s[i..].is_empty() {
        // require separator unless end
        if s.as_bytes().get(i).is_some_and(|c| c.is_ascii_alphabetic()) {
            return None;
        }
    }
    let n: i64 = s[..i].parse().ok()?;
    let rest = s[i..].trim_start();
    Some((n, rest))
}

/// `that card` / `this creature` / `the exiled card` → structured tip (no `text`).
fn try_demonstrative_tip(lower: &str) -> Option<ObjectFilter> {
    let rest = lower
        .strip_prefix("that ")
        .or_else(|| lower.strip_prefix("those "))
        .or_else(|| lower.strip_prefix("the "))
        .or_else(|| lower.strip_prefix("this "))?;
    Some(demonstrative_noun_tip(rest)?)
}

fn demonstrative_noun_tip(rest: &str) -> Option<ObjectFilter> {
    use crate::ir::{Characteristics, Zone};
    match rest {
        "card" | "cards" => Some(ObjectMatch {
            kind: ObjectKind::Card,
            ..Default::default()
        }),
        "spell" | "spells" => Some(ObjectMatch {
            kind: ObjectKind::Spell,
            ..Default::default()
        }),
        "creature" | "creatures" => Some(ObjectMatch {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            ..Default::default()
        }),
        "permanent" | "permanents" => Some(ObjectMatch {
            characteristics: Characteristics {
                types: vec!["permanent".into()],
                ..Default::default()
            },
            ..Default::default()
        }),
        "land" | "lands" => Some(ObjectMatch {
            characteristics: Characteristics {
                types: vec!["land".into()],
                ..Default::default()
            },
            ..Default::default()
        }),
        "exiled card" => Some(ObjectMatch {
            kind: ObjectKind::Card,
            zone: Some(Zone::Exile),
            ..Default::default()
        }),
        _ => None,
    }
}

fn parse_core_targeted(lower: &str, orig: &str, targeted: bool) -> Option<ObjectFilter> {
    let mut f = parse_core(lower, orig, targeted)?;
    f.selection.targeted = targeted;
    Some(f)
}

fn try_you_and_other(lower: &str, orig: &str) -> Option<ObjectFilter> {
    // you and other Heroes you control / you and other creatures you control
    let rest = lower.strip_prefix("you and other ")?;
    let rest = rest.strip_suffix(" you control")?;
    let orig_rest = orig
        .to_ascii_lowercase()
        .find("you and other ")
        .and_then(|i| {
            let s = &orig[i + "you and other ".len()..];
            s.strip_suffix(" you control")
                .or_else(|| s.strip_suffix(" You control"))
        })
        .unwrap_or(rest);
    let mut f = ObjectMatch {
        context: MatchContext {
            another: true,
            controller: Some(ControllerRef::You),
            you_and_other: true,
            ..MatchContext::default()
        },
        ..ObjectMatch::default()
    };
    let (canon, printed) = normalize_head(rest.trim(), orig_rest.trim())?;
    if is_card_type(&canon) {
        f.characteristics.types.push(canon);
    } else {
        f.characteristics.subtypes.push(printed);
    }
    Some(f)
}

fn parse_core(lower: &str, orig: &str, targeted: bool) -> Option<ObjectFilter> {
    let mut s = lower.trim();
    let mut o = orig.trim();
    let mut f = ObjectMatch::default();

    if let Some(r) = s.strip_prefix("another ") {
        f.context.another = true;
        s = r;
        o = o
            .strip_prefix("another ")
            .or_else(|| o.strip_prefix("Another "))
            .unwrap_or(o)
            .trim();
    }
    if let Some(r) = s.strip_prefix("nontoken ") {
        f.context.nontoken = true;
        s = r;
        o = o
            .strip_prefix("nontoken ")
            .or_else(|| o.strip_prefix("Nontoken "))
            .unwrap_or(o)
            .trim();
    }
    if let Some(r) = s.strip_prefix("one or more ") {
        f.selection.quantity = Some("one_or_more".into());
        s = r;
        o = o
            .strip_prefix("one or more ")
            .or_else(|| o.strip_prefix("One or more "))
            .unwrap_or(o)
            .trim();
    } else if let Some(r) = s.strip_prefix("an ") {
        s = r;
        o = o
            .strip_prefix("an ")
            .or_else(|| o.strip_prefix("An "))
            .unwrap_or(o)
            .trim();
    } else if let Some(r) = s.strip_prefix("a ") {
        s = r;
        o = o
            .strip_prefix("a ")
            .or_else(|| o.strip_prefix("A "))
            .unwrap_or(o)
            .trim();
    }

    for st in ["attacking", "equipped"] {
        let pref = format!("{st} ");
        if let Some(r) = s.strip_prefix(&pref) {
            f.context.status.push(st.to_string());
            s = r;
            let olen = pref.len();
            if o.len() >= olen {
                o = o[olen..].trim();
            }
        }
    }

    if let Some((head, withs)) = s.rsplit_once(" with ") {
        let kws: Vec<String> = withs
            .split(" and ")
            .map(|k| k.trim().replace(' ', "_"))
            .filter(|k| !k.is_empty() && !k.contains(','))
            .collect();
        if kws.is_empty() || kws.len() > 4 {
            return None;
        }
        f.characteristics.keywords = kws;
        s = head.trim();
        if let Some((oh, _)) = o.to_ascii_lowercase().rsplit_once(" with ") {
            let end = oh.len().min(o.len());
            o = o[..end].trim();
        }
    }

    // Controller suffixes — longer phrases first.
    if let Some(r) = s.strip_suffix(" defending player controls") {
        f.context.controller = Some(ControllerRef::DefendingPlayer);
        s = r.trim();
        o = o
            .strip_suffix(" defending player controls")
            .or_else(|| o.strip_suffix(" Defending player controls"))
            .unwrap_or(o)
            .trim();
    } else if let Some(r) = s.strip_suffix(" an opponent controls") {
        f.context.controller = Some(ControllerRef::Opponent);
        s = r.trim();
        o = o
            .strip_suffix(" an opponent controls")
            .or_else(|| o.strip_suffix(" An opponent controls"))
            .unwrap_or(o)
            .trim();
    } else if let Some(r) = s.strip_suffix(" you control") {
        f.context.controller = Some(ControllerRef::You);
        s = r.trim();
        o = o
            .strip_suffix(" you control")
            .or_else(|| o.strip_suffix(" You control"))
            .unwrap_or(o)
            .trim();
    }

    // CR 109.2 kind words.
    if let Some(r) = s.strip_suffix(" card") {
        f.kind = ObjectKind::Card;
        s = r.trim();
        o = o
            .strip_suffix(" card")
            .or_else(|| o.strip_suffix(" Card"))
            .unwrap_or(o)
            .trim();
    } else if let Some(r) = s.strip_suffix(" spell") {
        f.kind = ObjectKind::Spell;
        s = r.trim();
        o = o
            .strip_suffix(" spell")
            .or_else(|| o.strip_suffix(" Spell"))
            .unwrap_or(o)
            .trim();
    }

    if s.is_empty() || s.contains(',') {
        return None;
    }

    if s.contains(" or ") {
        let parts: Vec<&str> = s.split(" or ").map(str::trim).collect();
        if parts.len() == 2 && parts.iter().all(|p| is_card_type(p)) {
            f.characteristics.types = parts.iter().map(|p| (*p).to_string()).collect();
            return Some(f);
        }
        return None;
    }

    if s == "nonland permanent" || s == "nonland permanents" {
        f.characteristics.types.push("permanent".into());
        f.characteristics.not_types.push("land".into());
        return Some(f);
    }

    // Bare “spell” after stripping “target ” / demonstratives.
    if s == "spell" || s == "spells" {
        f.kind = ObjectKind::Spell;
        return Some(f);
    }
    if s == "card" || s == "cards" {
        f.kind = ObjectKind::Card;
        return Some(f);
    }

    // Single-token heads only — multi-word leftovers stay as filter_text.
    if s.contains(' ') {
        return None;
    }

    // Proper names (Killmonger, Hercules) — not known types/subtypes.
    if !targeted
        && o.chars().next().is_some_and(|c| c.is_uppercase())
        && !matches!(
            s,
            "hero"
                | "heroes"
                | "villain"
                | "villains"
                | "merfolk"
                | "soldier"
                | "soldiers"
                | "alien"
                | "aliens"
                | "robot"
                | "robots"
                | "gamma"
        )
        && !is_card_type(s)
    {
        return None;
    }

    let was_plural = matches!(
        s,
        "creatures"
            | "artifacts"
            | "enchantments"
            | "lands"
            | "permanents"
            | "vehicles"
            | "heroes"
            | "villains"
            | "soldiers"
            | "aliens"
            | "robots"
    );

    let (canon, printed) = normalize_head(s, o)?;
    if is_card_type(&canon) {
        f.characteristics.types.push(canon);
    } else {
        f.characteristics.subtypes.push(printed);
    }
    if was_plural {
        f.context.bare_plural = true;
    }
    Some(f)
}

fn normalize_head(lower: &str, orig: &str) -> Option<(String, String)> {
    let lower = lower.trim();
    let orig = orig.trim();
    let (canon, is_type) = match lower {
        "creatures" | "creature" => ("creature".into(), true),
        "artifacts" | "artifact" => ("artifact".into(), true),
        "enchantments" | "enchantment" => ("enchantment".into(), true),
        "lands" | "land" => ("land".into(), true),
        "permanents" | "permanent" => ("permanent".into(), true),
        "vehicles" | "vehicle" => ("vehicle".into(), true),
        "heroes" | "hero" => ("Hero".into(), false),
        "villains" | "villain" => ("Villain".into(), false),
        "merfolk" => ("Merfolk".into(), false),
        other if is_card_type(other) => (other.to_string(), true),
        other => {
            let printed = if !orig.is_empty() && orig.split_whitespace().count() == 1 {
                if orig.chars().next().is_some_and(|c| c.is_uppercase()) {
                    orig.to_string()
                } else {
                    title_case_word(other)
                }
            } else {
                title_case_word(other)
            };
            (printed, false)
        }
    };
    if is_type {
        Some((canon.clone(), canon))
    } else {
        Some((canon.clone(), canon))
    }
}

fn title_case_word(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_ascii_uppercase().to_string() + c.as_str(),
        None => String::new(),
    }
}

fn is_card_type(s: &str) -> bool {
    matches!(
        s,
        "creature"
            | "artifact"
            | "enchantment"
            | "land"
            | "planeswalker"
            | "battle"
            | "permanent"
            | "vehicle"
            | "instant"
            | "sorcery"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_target_creature_you_control() {
        let f = parse("target creature you control");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert_eq!(f.context.controller, Some(ControllerRef::You));
        assert!(f.selection.targeted);
        assert!(f.text.is_none());
    }

    #[test]
    fn parse_another_villain() {
        let f = parse("another Villain");
        assert!(f.context.another);
        assert_eq!(f.characteristics.subtypes, vec!["Villain"]);
    }

    #[test]
    fn parse_you_and_other_heroes() {
        let f = parse("you and other Heroes you control");
        assert!(f.context.you_and_other);
        assert!(f.context.another);
        assert_eq!(f.characteristics.subtypes, vec!["Hero"]);
        assert_eq!(f.context.controller, Some(ControllerRef::You));
    }

    #[test]
    fn parse_target_artifact_or_enchantment_card() {
        let f = parse("target artifact or enchantment card");
        assert_eq!(f.kind, ObjectKind::Card);
        assert_eq!(f.characteristics.types, vec!["artifact", "enchantment"]);
        assert!(f.selection.targeted);
        assert!(f.text.is_none());
    }

    #[test]
    fn parse_target_villain_card() {
        let f = parse("target Villain card");
        assert_eq!(f.kind, ObjectKind::Card);
        assert_eq!(f.characteristics.subtypes, vec!["Villain"]);
        assert!(f.selection.targeted);
        assert!(f.text.is_none());
    }

    #[test]
    fn parse_target_creature_an_opponent_controls() {
        let f = parse("target creature an opponent controls");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert_eq!(f.context.controller, Some(ControllerRef::Opponent));
        assert!(f.selection.targeted);
        assert!(f.text.is_none());
    }

    #[test]
    fn parse_target_creature_defending_player_controls() {
        let f = parse("target creature defending player controls");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert_eq!(f.context.controller, Some(ControllerRef::DefendingPlayer));
        assert!(f.selection.targeted);
        assert!(f.text.is_none());
    }

    #[test]
    fn parse_that_card_is_typed() {
        let f = parse("that card");
        assert!(matches!(f.kind, ObjectKind::Card));
        assert!(f.text.is_none());
    }

    #[test]
    fn parse_that_creature_is_typed() {
        let f = parse("that creature");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert!(f.text.is_none());
    }

    #[test]
    fn parse_the_exiled_card_is_typed() {
        let f = parse("the exiled card");
        assert!(matches!(f.kind, ObjectKind::Card));
        assert_eq!(f.zone, Some(crate::ir::Zone::Exile));
        assert!(f.text.is_none());
    }

    #[test]
    fn parse_this_card_is_typed() {
        let f = parse("this card");
        assert!(matches!(f.kind, ObjectKind::Card));
        assert!(f.text.is_none());
    }

    #[test]
    fn parse_up_to_one_target_creature_card() {
        let f = parse("up to one target creature card");
        assert!(matches!(f.kind, ObjectKind::Card));
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert!(f.selection.targeted);
        assert_eq!(f.selection.quantity.as_deref(), Some("up_to_1"));
        assert!(f.text.is_none());
    }

    #[test]
    fn parse_up_to_one_target_creature_you_control() {
        let f = parse("up to one target creature you control");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert_eq!(f.context.controller, Some(ControllerRef::You));
        assert!(f.selection.targeted);
        assert_eq!(f.selection.quantity.as_deref(), Some("up_to_1"));
        assert!(f.text.is_none());
    }

    #[test]
    fn from_printed_that_card() {
        use crate::ir::ObjectRef;
        assert!(matches!(
            ObjectRef::from_printed("that card"),
            ObjectRef::That { filter } if matches!(filter.kind, ObjectKind::Card) && filter.text.is_none()
        ));
    }

    #[test]
    fn from_printed_those_cards() {
        use crate::ir::ObjectRef;
        assert!(matches!(
            ObjectRef::from_printed("those cards"),
            ObjectRef::Those { .. }
        ));
    }
}
