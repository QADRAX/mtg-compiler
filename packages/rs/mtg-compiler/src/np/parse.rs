//! English NP → [`ObjectFilter`].

use crate::ir::{
    Characteristics, ControllerRef, MatchContext, ObjectFilter, ObjectKind, ObjectMatch, ObjectRef,
    QuantitySpec, Selection,
};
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
    if let Some(f) = try_each_other(&lower, np) {
        return Some(f);
    }
    if let Some(f) = try_each(&lower, np) {
        return Some(f);
    }

    // `each of up to N` / `up to N` [target] …
    let (mut lower, mut orig, quantity) =
        if let Some((n, rest_l, rest_o)) = strip_each_of_up_to(&lower, np) {
            (rest_l, rest_o, Some(QuantitySpec::EachOfUpTo { n }))
        } else if let Some((n, rest_l, rest_o)) = strip_up_to(&lower, np) {
            (rest_l, rest_o, Some(QuantitySpec::UpTo { n }))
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
    if let Some(q) = quantity {
        f.selection.quantity = Some(q);
    }
    Some(f)
}

fn try_each_other(lower: &str, orig: &str) -> Option<ObjectFilter> {
    let rest = lower.strip_prefix("each other ")?.trim();
    let orig_rest = orig.get("each other ".len()..)?.trim();
    let mut f = parse_core_targeted(rest, orig_rest, false)?;
    f.context.another = true;
    f.context.bare_plural = true;
    Some(f)
}

/// Distributive `each creature you control` (not `each other` / `each of up to`).
fn try_each(lower: &str, orig: &str) -> Option<ObjectFilter> {
    if lower.starts_with("each other ") || lower.starts_with("each of ") {
        return None;
    }
    let rest = lower.strip_prefix("each ")?.trim();
    if rest.is_empty() {
        return None;
    }
    let orig_rest = orig
        .get("each ".len()..)
        .or_else(|| orig.get("Each ".len()..))?
        .trim();
    let mut f = parse_core_targeted(rest, orig_rest, false)?;
    f.context.each = true;
    Some(f)
}

/// `each of up to N …` → (n, remainder_lower, remainder_orig).
fn strip_each_of_up_to(lower: &str, orig: &str) -> Option<(i64, String, String)> {
    let rest = lower.strip_prefix("each of up to ")?;
    let (n, after_l) = take_count_word(rest)?;
    let ol = orig.to_ascii_lowercase();
    let start = ol.find("each of up to ")? + "each of up to ".len();
    let after_ol = &ol[start..];
    let (_, after_from_ol) = take_count_word(after_ol)?;
    let skip = after_ol.len() - after_from_ol.len();
    let after_o = orig.get(start + skip..)?.trim().to_string();
    Some((n, after_l.trim().to_string(), after_o))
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
    // `parse_core` may discover an inner `target` (e.g. `another target …`).
    f.selection.targeted = f.selection.targeted || targeted;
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

    let mut targeted = targeted;
    if let Some(r) = s.strip_prefix("target ") {
        targeted = true;
        s = r;
        o = strip_prefix_ci(o, "target ")
            .or_else(|| {
                if o.starts_with("Target ") {
                    Some(o["Target ".len()..].trim())
                } else {
                    None
                }
            })
            .unwrap_or(o);
    }

    if let Some(r) = s.strip_prefix("one or more ") {
        f.selection.quantity = Some(QuantitySpec::OneOrMore);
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

    if let Some(r) = s.strip_prefix("second target ") {
        f.selection.second_target = true;
        f.selection.targeted = true;
        targeted = true;
        s = r;
        o = strip_prefix_ci(o, "second target ")
            .or_else(|| {
                if o.starts_with("Second target ") {
                    Some(o["Second target ".len()..].trim())
                } else {
                    None
                }
            })
            .unwrap_or(o);
    }

    // Negation / token flags (may be comma-separated: `nonland, nontoken`).
    loop {
        if let Some(r) = s.strip_prefix("nontoken ") {
            f.context.nontoken = true;
            s = r;
            o = strip_prefix_ci(o, "nontoken ").unwrap_or(o);
        } else if let Some(r) = s.strip_prefix("nonland, ") {
            push_unique_str(&mut f.characteristics.not_types, "land");
            s = r;
            o = strip_prefix_ci(o, "nonland, ").unwrap_or(o);
        } else if let Some(r) = s.strip_prefix("nonland ") {
            push_unique_str(&mut f.characteristics.not_types, "land");
            s = r;
            o = strip_prefix_ci(o, "nonland ").unwrap_or(o);
        } else if let Some(r) = s.strip_prefix("noncreature ") {
            push_unique_str(&mut f.characteristics.not_types, "creature");
            s = r;
            o = strip_prefix_ci(o, "noncreature ").unwrap_or(o);
        } else if let Some(r) = s
            .strip_prefix("non-aura ")
            .or_else(|| s.strip_prefix("non-Aura "))
        {
            push_unique_str(&mut f.characteristics.not_subtypes, "Aura");
            s = r;
            o = strip_prefix_ci(o, "non-aura ")
                .or_else(|| strip_prefix_ci(o, "non-Aura "))
                .unwrap_or(o);
        } else {
            break;
        }
    }

    for st in ["attacking", "equipped", "enchanted"] {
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
        if let Some(cm) = parse_counter_with_tail(withs) {
            f.context.has_counter = Some(cm);
            s = head.trim();
            if let Some((oh, _)) = o.to_ascii_lowercase().rsplit_once(" with ") {
                let end = oh.len().min(o.len());
                o = o[..end].trim();
            }
        } else if let Some(kws) = parse_keyword_with_tail(withs) {
            f.characteristics.keywords = kws;
            s = head.trim();
            if let Some((oh, _)) = o.to_ascii_lowercase().rsplit_once(" with ") {
                let end = oh.len().min(o.len());
                o = o[..end].trim();
            }
        } else {
            return None;
        }
    }

    // Postposed relative status (`that's attacking alone`) before controller
    // suffixes so `creature you control that's attacking alone` peels cleanly.
    if let Some((head, status)) = s.rsplit_once(" that's ") {
        let status = status.trim();
        if !status.is_empty() && !status.contains(" and ") && !status.contains(',') {
            f.context.status.push(status.to_string());
            s = head.trim();
            if let Some((oh, _)) = o.to_ascii_lowercase().rsplit_once(" that's ") {
                let end = oh.len().min(o.len());
                o = o[..end].trim();
            }
        }
    }

    // `from a creature source` on ability-copy targets (before controller suffix).
    if let Some(r) = s.strip_suffix(" source") {
        if let Some((head, src)) = r.rsplit_once(" from a ") {
            f.context.from_source_type = Some(src.trim().to_string());
            s = head.trim();
            if let Some((oh, _)) = o.to_ascii_lowercase().rsplit_once(" from a ") {
                let end = oh.len().min(o.len());
                o = o[..end].trim();
            }
        } else if let Some((head, src)) = r.rsplit_once(" from an ") {
            f.context.from_source_type = Some(src.trim().to_string());
            s = head.trim();
            if let Some((oh, _)) = o.to_ascii_lowercase().rsplit_once(" from an ") {
                let end = oh.len().min(o.len());
                o = o[..end].trim();
            }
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
    } else if let Some(r) = s.strip_suffix(" your opponents control") {
        f.context.controller = Some(ControllerRef::Opponents);
        s = r.trim();
        o = o
            .strip_suffix(" your opponents control")
            .or_else(|| o.strip_suffix(" Your opponents control"))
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

    if s == "activated or triggered ability" {
        f.any_of = Some(vec![
            ObjectMatch {
                characteristics: Characteristics {
                    types: vec!["activated".into()],
                    ..Default::default()
                },
                ..Default::default()
            },
            ObjectMatch {
                characteristics: Characteristics {
                    types: vec!["triggered".into()],
                    ..Default::default()
                },
                ..Default::default()
            },
        ]);
        f.selection.targeted = targeted;
        return Some(f);
    }

    // `other than …` tip (before zone / or-split).
    if let Some((head, tip)) = s.rsplit_once(" other than ") {
        let tip = tip.trim();
        let tip_o = o
            .to_ascii_lowercase()
            .rsplit_once(" other than ")
            .map(|(_, t)| {
                let start = o.len() - t.len();
                o.get(start..).unwrap_or(tip).trim()
            })
            .unwrap_or(tip);
        let tip_f = parse_core(tip, tip_o, false)?;
        f.context.other_than = Some(Box::new(ObjectRef::Filter { filter: tip_f }));
        s = head.trim();
        if let Some((oh, _)) = o.to_ascii_lowercase().rsplit_once(" other than ") {
            let end = oh.len().min(o.len());
            o = o[..end].trim();
        }
    }

    // Zone peels only on leaf phrases (not while `or` remains — would steal from later arms).
    let is_disjunction = s.contains(" or ") || s.contains(", or ");
    if !is_disjunction {
        if let Some(r) = s.strip_suffix(" on the battlefield") {
            f.zone = Some(crate::ir::Zone::Battlefield);
            s = r.trim();
            o = o
                .strip_suffix(" on the battlefield")
                .or_else(|| o.strip_suffix(" On the battlefield"))
                .unwrap_or(o)
                .trim();
        } else if let Some(r) = s
            .strip_suffix(" in a graveyard")
            .or_else(|| s.strip_suffix(" in your graveyard"))
        {
            f.zone = Some(crate::ir::Zone::Graveyard);
            s = r.trim();
            o = if let Some(x) = o.strip_suffix(" in a graveyard") {
                x.trim()
            } else if let Some(x) = o.strip_suffix(" in your graveyard") {
                x.trim()
            } else {
                o
            };
        }
    }

    // Trailing card/spell applies to the whole NP (including type ORs).
    if let Some(r) = s.strip_suffix(" cards") {
        f.kind = ObjectKind::Card;
        s = r.trim();
        o = o
            .strip_suffix(" cards")
            .or_else(|| o.strip_suffix(" Cards"))
            .unwrap_or(o)
            .trim();
    } else if let Some(r) = s.strip_suffix(" card") {
        f.kind = ObjectKind::Card;
        s = r.trim();
        o = o
            .strip_suffix(" card")
            .or_else(|| o.strip_suffix(" Card"))
            .unwrap_or(o)
            .trim();
    } else if let Some(r) = s.strip_suffix(" spells") {
        f.kind = ObjectKind::Spell;
        s = r.trim();
        o = o
            .strip_suffix(" spells")
            .or_else(|| o.strip_suffix(" Spells"))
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

    if s.is_empty() {
        return None;
    }

    // `instant and/or sorcery` (card kind already stripped).
    if let Some(types) = parse_and_or_types(s) {
        f.characteristics.types = types;
        f.selection.targeted = targeted;
        return Some(f);
    }

    // Type OR / list OR — flat types, shared negation, or parent `any_of`.
    if let Some(parts) = split_disjuncts(s) {
        if parts.len() >= 2 {
            if let Some(f_any) = try_any_of_arms(&parts, &f, targeted) {
                return Some(f_any);
            }
            // Flat two-type OR with optional shared negation.
            if parts.len() == 2 {
                let mut types = Vec::new();
                let mut shared_not: Option<String> = None;
                let mut ok = true;
                for p in &parts {
                    let mut piece = p.as_str();
                    let mut local_not: Option<&str> = None;
                    if let Some(r) = piece.strip_prefix("noncreature ") {
                        local_not = Some("creature");
                        piece = r;
                    } else if let Some(r) = piece.strip_prefix("nonland ") {
                        local_not = Some("land");
                        piece = r;
                    }
                    if !is_card_type(piece) {
                        ok = false;
                        break;
                    }
                    match (&shared_not, local_not) {
                        (None, Some(n)) => shared_not = Some(n.into()),
                        (Some(a), Some(b)) if a == b => {}
                        (Some(_), Some(_)) | (Some(_), None) => {
                            ok = false;
                            break;
                        }
                        (None, None) => {}
                    }
                    types.push(piece.to_string());
                }
                if ok {
                    f.characteristics.types = types;
                    if let Some(n) = shared_not {
                        push_unique_str(&mut f.characteristics.not_types, &n);
                    }
                    f.selection.targeted = targeted;
                    return Some(f);
                }
            }
            return None;
        }
    }

    // Bare permanent (possibly after nonland/nontoken peels).
    if s == "permanent" || s == "permanents" {
        f.context.bare_plural = is_plural_card_type_head(s) && !targeted;
        f.selection.targeted = targeted;
        return Some(f);
    }

    // Bare “spell” after stripping “target ” / demonstratives.
    if s == "spell" || s == "spells" {
        f.kind = ObjectKind::Spell;
        f.selection.targeted = targeted;
        return Some(f);
    }
    if s == "card" || s == "cards" {
        f.kind = ObjectKind::Card;
        f.selection.targeted = targeted;
        return Some(f);
    }

    // Single-token heads only — multi-word leftovers stay as filter_text.
    if s.contains(' ') || s.contains(',') {
        return None;
    }

    // Proper names (Killmonger, Hercules) — not known types/subtypes.
    if !targeted
        && o.chars().next().is_some_and(|c| c.is_uppercase())
        && singular_card_type_head(s).is_none()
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
    {
        return None;
    }

    let was_plural = !targeted
        && (matches!(s, "heroes" | "villains" | "soldiers" | "aliens" | "robots")
            || is_plural_card_type_head(s));

    let (canon, printed) = normalize_head(s, o)?;
    if is_card_type(&canon) {
        f.characteristics.types.push(canon);
    } else {
        f.characteristics.subtypes.push(printed);
    }
    if was_plural && !targeted {
        f.context.bare_plural = true;
    }
    Some(f)
}

fn parse_and_or_types(s: &str) -> Option<Vec<String>> {
    let (a, b) = s.split_once(" and/or ")?;
    let a = a.trim();
    let b = b.trim();
    if is_card_type(a) && is_card_type(b) {
        Some(vec![a.to_string(), b.to_string()])
    } else {
        None
    }
}

fn split_disjuncts(s: &str) -> Option<Vec<String>> {
    if let Some((head, last)) = s.rsplit_once(", or ") {
        let mut parts: Vec<String> = head
            .split(", ")
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect();
        parts.push(last.trim().to_string());
        if parts.len() >= 2 {
            return Some(parts);
        }
    }
    if s.contains(" or ") {
        let parts: Vec<String> = s
            .split(" or ")
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect();
        if parts.len() >= 2 {
            return Some(parts);
        }
    }
    None
}

fn needs_any_of(arms: &[ObjectMatch]) -> bool {
    if arms.len() > 2 {
        return true;
    }
    if arms.iter().any(|a| {
        a.zone.is_some()
            || !a.characteristics.not_subtypes.is_empty()
            || !matches!(a.kind, ObjectKind::Permanent)
    }) {
        return true;
    }
    uneven_type_subtype_heads(arms)
}

/// `Hero or enchantment card` — subtype head vs type head cannot flatten.
fn uneven_type_subtype_heads(arms: &[ObjectMatch]) -> bool {
    let [a, b] = arms else {
        return false;
    };
    let a_ch = &a.characteristics;
    let b_ch = &b.characteristics;
    let a_sub_only = !a_ch.subtypes.is_empty() && a_ch.types.is_empty();
    let b_type_only = !b_ch.types.is_empty() && b_ch.subtypes.is_empty();
    let b_sub_only = !b_ch.subtypes.is_empty() && b_ch.types.is_empty();
    let a_type_only = !a_ch.types.is_empty() && a_ch.subtypes.is_empty();
    (a_sub_only && b_type_only) || (a_type_only && b_sub_only)
}

fn try_any_of_arms(
    parts: &[String],
    parent_proto: &ObjectMatch,
    targeted: bool,
) -> Option<ObjectFilter> {
    let mut arms = Vec::new();
    for p in parts {
        let mut arm = parse_core(p, p, false)?;
        arm.selection = Selection::default();
        // Reject nested unresolved text / nested any_of in arms.
        if arm.any_of.is_some() {
            return None;
        }
        arms.push(arm);
    }
    if !needs_any_of(&arms) {
        return None;
    }
    if !matches!(parent_proto.kind, ObjectKind::Permanent) {
        for arm in &mut arms {
            arm.kind = parent_proto.kind;
        }
    }
    Some(ObjectMatch {
        kind: parent_proto.kind,
        any_of: Some(arms),
        selection: Selection {
            targeted,
            quantity: parent_proto.selection.quantity.clone(),
            ..Default::default()
        },
        context: MatchContext {
            another: parent_proto.context.another,
            nontoken: parent_proto.context.nontoken,
            ..MatchContext::default()
        },
        ..ObjectMatch::default()
    })
}

fn push_unique_str(v: &mut Vec<String>, s: &str) {
    if !v.iter().any(|x| x == s) {
        v.push(s.to_string());
    }
}

fn strip_prefix_ci<'a>(orig: &'a str, prefix: &str) -> Option<&'a str> {
    let ol = orig.to_ascii_lowercase();
    let pl = prefix.to_ascii_lowercase();
    if ol.starts_with(&pl) {
        Some(orig.get(prefix.len()..)?.trim())
    } else {
        None
    }
}

fn normalize_head(lower: &str, orig: &str) -> Option<(String, String)> {
    let lower = lower.trim();
    let orig = orig.trim();
    if let Some(singular) = singular_card_type_head(lower) {
        let canon = singular.to_string();
        return Some((canon.clone(), canon));
    }
    let canon = match lower {
        "heroes" | "hero" => "Hero".into(),
        "villains" | "villain" => "Villain".into(),
        "merfolk" => "Merfolk".into(),
        other if is_card_type(other) => other.to_string(),
        other => {
            if !orig.is_empty() && orig.split_whitespace().count() == 1 {
                if orig.chars().next().is_some_and(|c| c.is_uppercase()) {
                    orig.to_string()
                } else {
                    title_case_word(other)
                }
            } else {
                title_case_word(other)
            }
        }
    };
    Some((canon.clone(), canon))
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

fn singular_card_type_head(lower: &str) -> Option<&'static str> {
    match lower {
        "creature" | "creatures" => Some("creature"),
        "artifact" | "artifacts" => Some("artifact"),
        "enchantment" | "enchantments" => Some("enchantment"),
        "land" | "lands" => Some("land"),
        "permanent" | "permanents" => Some("permanent"),
        "vehicle" | "vehicles" => Some("vehicle"),
        "planeswalker" | "planeswalkers" => Some("planeswalker"),
        "battle" | "battles" => Some("battle"),
        "instant" | "instants" => Some("instant"),
        "sorcery" | "sorceries" => Some("sorcery"),
        _ => None,
    }
}

fn is_plural_card_type_head(lower: &str) -> bool {
    singular_card_type_head(lower).is_some_and(|sing| sing != lower)
}

fn parse_counter_with_tail(withs: &str) -> Option<crate::ir::CounterMatch> {
    let w = withs.trim();
    let w = w
        .strip_prefix("a ")
        .or_else(|| w.strip_prefix("an "))
        .unwrap_or(w);
    let (name, rest) = if let Some(r) = w.rsplit_once(" counters on ") {
        r
    } else if let Some(r) = w.rsplit_once(" counter on ") {
        r
    } else {
        return None;
    };
    let name = name.trim();
    if !crate::lexicon::is_counter(name) {
        return None;
    }
    let pron = rest.trim();
    if pron != "them" && pron != "it" {
        return None;
    }
    Some(crate::ir::CounterMatch {
        counter: name.to_string(),
        at_least: 1,
    })
}

fn parse_keyword_with_tail(withs: &str) -> Option<Vec<String>> {
    if withs.contains(',') {
        return None;
    }
    let pieces: Vec<&str> = withs.split(" and ").map(|k| k.trim()).collect();
    if pieces.is_empty() || pieces.len() > 4 {
        return None;
    }
    if pieces.iter().any(|k| k.is_empty()) {
        return None;
    }
    let kws: Vec<String> = pieces.into_iter().map(|k| k.replace(' ', "_")).collect();
    if kws.iter().any(|k| !crate::lexicon::is_keyword(k)) {
        return None;
    }
    Some(kws)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_creatures_your_opponents_control() {
        let f = parse("creatures your opponents control");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert_eq!(f.context.controller, Some(ControllerRef::Opponents));
        assert!(!f.is_empty_match());
    }

    #[test]
    fn parse_each_creature_you_control() {
        let f = parse("each creature you control");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert_eq!(f.context.controller, Some(ControllerRef::You));
        assert!(f.context.each);
        assert!(!f.context.bare_plural);
        assert!(!f.is_empty_match());
    }

    #[test]
    fn parse_target_creature_you_control() {
        let f = parse("target creature you control");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert_eq!(f.context.controller, Some(ControllerRef::You));
        assert!(f.selection.targeted);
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
    }

    #[test]
    fn parse_target_villain_card() {
        let f = parse("target Villain card");
        assert_eq!(f.kind, ObjectKind::Card);
        assert_eq!(f.characteristics.subtypes, vec!["Villain"]);
        assert!(f.selection.targeted);
    }

    #[test]
    fn parse_target_creature_an_opponent_controls() {
        let f = parse("target creature an opponent controls");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert_eq!(f.context.controller, Some(ControllerRef::Opponent));
        assert!(f.selection.targeted);
    }

    #[test]
    fn parse_target_creature_defending_player_controls() {
        let f = parse("target creature defending player controls");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert_eq!(f.context.controller, Some(ControllerRef::DefendingPlayer));
        assert!(f.selection.targeted);
    }

    #[test]
    fn parse_that_card_is_typed() {
        let f = parse("that card");
        assert!(matches!(f.kind, ObjectKind::Card));
    }

    #[test]
    fn parse_that_creature_is_typed() {
        let f = parse("that creature");
        assert_eq!(f.characteristics.types, vec!["creature"]);
    }

    #[test]
    fn parse_the_exiled_card_is_typed() {
        let f = parse("the exiled card");
        assert!(matches!(f.kind, ObjectKind::Card));
        assert_eq!(f.zone, Some(crate::ir::Zone::Exile));
    }

    #[test]
    fn parse_this_card_is_typed() {
        let f = parse("this card");
        assert!(matches!(f.kind, ObjectKind::Card));
    }

    #[test]
    fn parse_up_to_one_target_creature_card() {
        let f = parse("up to one target creature card");
        assert!(matches!(f.kind, ObjectKind::Card));
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert!(f.selection.targeted);
        assert_eq!(f.selection.quantity, Some(QuantitySpec::UpTo { n: 1 }));
    }

    #[test]
    fn parse_up_to_one_target_creature_you_control() {
        let f = parse("up to one target creature you control");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert_eq!(f.context.controller, Some(ControllerRef::You));
        assert!(f.selection.targeted);
        assert_eq!(f.selection.quantity, Some(QuantitySpec::UpTo { n: 1 }));
    }

    #[test]
    fn parse_each_of_up_to_two_target_creatures() {
        let f = parse("each of up to two target creatures");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert!(f.selection.targeted);
        assert_eq!(
            f.selection.quantity,
            Some(QuantitySpec::EachOfUpTo { n: 2 })
        );
    }

    #[test]
    fn parse_up_to_one_target_nonland_nontoken_permanent() {
        let f = parse("up to one target nonland, nontoken permanent");
        assert_eq!(f.characteristics.not_types, vec!["land"]);
        assert!(f.characteristics.types.is_empty());
        assert!(f.context.nontoken);
        assert!(f.selection.targeted);
        assert_eq!(f.selection.quantity, Some(QuantitySpec::UpTo { n: 1 }));
    }

    #[test]
    fn parse_another_target_nonland_nontoken_permanent() {
        let f = parse("another target nonland, nontoken permanent");
        assert!(f.context.another);
        assert!(f.context.nontoken);
        assert!(f.selection.targeted, "{f:?}");
        assert_eq!(f.characteristics.not_types, vec!["land"]);
    }

    #[test]
    fn parse_noncreature_artifact_or_enchantment() {
        let f = parse("target noncreature artifact or noncreature enchantment");
        assert_eq!(f.characteristics.types, vec!["artifact", "enchantment"]);
        assert_eq!(f.characteristics.not_types, vec!["creature"]);
        assert!(f.selection.targeted);
    }

    #[test]
    fn parse_instant_and_or_sorcery_cards() {
        let f = parse("up to two target instant and/or sorcery cards");
        assert!(matches!(f.kind, ObjectKind::Card));
        assert_eq!(f.characteristics.types, vec!["instant", "sorcery"]);
        assert_eq!(f.selection.quantity, Some(QuantitySpec::UpTo { n: 2 }));
    }

    #[test]
    fn parse_creature_card_in_graveyard_arm() {
        let f = parse("creature card in a graveyard");
        assert!(matches!(f.kind, ObjectKind::Card), "{f:?}");
        assert_eq!(f.zone, Some(crate::ir::Zone::Graveyard), "{f:?}");
        assert_eq!(f.characteristics.types, vec!["creature"]);
    }

    #[test]
    fn parse_taskmaster_zone_or() {
        let f =
            parse("up to one target creature on the battlefield or creature card in a graveyard");
        let arms = f.any_of.as_ref().expect("any_of");
        assert_eq!(arms.len(), 2, "{f:?}");
        assert_eq!(
            arms[0].zone,
            Some(crate::ir::Zone::Battlefield),
            "{:?}",
            arms[0]
        );
        assert_eq!(arms[0].characteristics.types, vec!["creature"]);
        assert_eq!(
            arms[1].zone,
            Some(crate::ir::Zone::Graveyard),
            "{:?}",
            arms[1]
        );
        assert!(
            matches!(arms[1].kind, ObjectKind::Card),
            "arm1={:?}",
            arms[1]
        );
        assert_eq!(f.selection.quantity, Some(QuantitySpec::UpTo { n: 1 }));
        assert!(f.selection.targeted);
    }

    #[test]
    fn parse_absorbing_man_or() {
        let f = parse("up to one target artifact, non-Aura enchantment, or land");
        let arms = f.any_of.as_ref().expect("any_of");
        assert_eq!(arms.len(), 3);
        assert_eq!(arms[0].characteristics.types, vec!["artifact"]);
        assert_eq!(arms[1].characteristics.types, vec!["enchantment"]);
        assert_eq!(arms[1].characteristics.not_subtypes, vec!["Aura"]);
        assert_eq!(arms[2].characteristics.types, vec!["land"]);
    }

    #[test]
    fn parse_creature_other_than_enchanted() {
        let f = parse("up to one target creature other than enchanted creature");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        let tip = f.context.other_than.as_ref().expect("other_than");
        match tip.as_ref() {
            ObjectRef::Filter { filter } => {
                assert_eq!(filter.characteristics.types, vec!["creature"]);
                assert_eq!(filter.context.status, vec!["enchanted"]);
                assert!(true);
            }
            other => panic!("expected Filter tip, got {other:?}"),
        }
    }

    #[test]
    fn from_printed_that_card() {
        use crate::ir::{DiscourseRole, ObjectRef};
        assert!(matches!(
            ObjectRef::from_printed("that card"),
            ObjectRef::SameAs {
                role: DiscourseRole::ExiledByEffect,
                filter,
            } if matches!(filter.kind, ObjectKind::Card)
        ));
    }

    #[test]
    fn from_printed_those_cards() {
        use crate::ir::{DiscourseRole, ObjectRef};
        assert!(matches!(
            ObjectRef::from_printed("those cards"),
            ObjectRef::SameAs {
                role: DiscourseRole::ExiledByEffect,
                ..
            }
        ));
    }

    #[test]
    fn parse_creatures_you_control_with_plus_one_counters() {
        let f = try_parse("creatures you control with +1/+1 counters on them").expect("parse");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert_eq!(f.context.controller, Some(ControllerRef::You));
        assert!(f.context.bare_plural);
        assert!(f.characteristics.keywords.is_empty());
        assert_eq!(
            f.context.has_counter,
            Some(crate::ir::CounterMatch {
                counter: "+1/+1".into(),
                at_least: 1,
            })
        );
    }

    #[test]
    fn parse_creature_with_a_plus_one_counter_on_it() {
        let f = try_parse("a creature with a +1/+1 counter on it").expect("parse");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert!(f.characteristics.keywords.is_empty());
        assert_eq!(
            f.context.has_counter.as_ref().map(|c| c.counter.as_str()),
            Some("+1/+1")
        );
    }

    #[test]
    fn parse_rejects_quantified_counter_name() {
        assert!(try_parse("creatures with three +1/+1 counters on them").is_none());
    }

    #[test]
    fn parse_rejects_counter_name_with_minimum_quantity() {
        assert!(try_parse("creatures with two or more quest counters on them").is_none());
    }

    #[test]
    fn parse_rejects_uncataloged_counter_after_an_article() {
        assert!(try_parse("a creature with an oil counter on it").is_none());
    }

    #[test]
    fn parse_creatures_with_flying_stays_keyword() {
        let f = try_parse("creatures with flying").expect("parse");
        assert_eq!(f.characteristics.keywords, vec!["flying"]);
        assert!(f.context.has_counter.is_none());
    }

    #[test]
    fn parse_creatures_with_unknown_tail_fails() {
        assert!(try_parse("creatures with foo").is_none());
    }

    #[test]
    fn parse_mixed_keyword_and_counter_with_fails() {
        assert!(try_parse("creatures with flying and +1/+1 counters on them").is_none());
    }

    #[test]
    fn parse_rejects_pseudo_keyword_smuggle_shape() {
        assert!(try_parse("creatures with +1/+1_counters_on_them").is_none());
    }

    #[test]
    fn parse_rejects_empty_keyword_conjunct() {
        assert!(try_parse("creatures with flying and").is_none());
    }

    #[test]
    fn parse_rejects_double_and_keyword_conjunct() {
        assert!(try_parse("creatures with flying and and trample").is_none());
    }

    #[test]
    fn parse_artifacts_you_control_sentence_initial() {
        let f = try_parse("Artifacts you control").expect("parse");
        assert_eq!(f.characteristics.types, vec!["artifact"]);
        assert_eq!(f.context.controller, Some(ControllerRef::You));
        assert!(f.context.bare_plural);
    }

    #[test]
    fn parse_enchantments_you_control_sentence_initial() {
        let f = try_parse("Enchantments you control").expect("parse");
        assert_eq!(f.characteristics.types, vec!["enchantment"]);
        assert!(f.context.bare_plural);
    }

    #[test]
    fn parse_creatures_you_control_still_works() {
        let f = try_parse("Creatures you control").expect("parse");
        assert_eq!(f.characteristics.types, vec!["creature"]);
        assert!(f.context.bare_plural);
    }

    #[test]
    fn parse_proper_name_still_rejected() {
        assert!(try_parse("Killmonger").is_none());
    }

    #[test]
    fn parse_planeswalkers_you_control_sentence_initial() {
        let f = try_parse("Planeswalkers you control").expect("parse");
        assert_eq!(f.characteristics.types, vec!["planeswalker"]);
        assert!(f.characteristics.subtypes.is_empty());
        assert!(f.context.bare_plural);
    }

    #[test]
    fn parse_sorceries_bare_plural() {
        let f = try_parse("sorceries").expect("parse");
        assert_eq!(f.characteristics.types, vec!["sorcery"]);
        assert!(f.context.bare_plural);
    }

    #[test]
    fn parse_copy_target_activated_or_triggered_ability() {
        let f = try_parse("target activated or triggered ability you control from a creature source")
            .expect("parse");
        assert!(f.selection.targeted);
        assert_eq!(f.context.controller, Some(crate::ir::ControllerRef::You));
        assert_eq!(
            f.context.from_source_type.as_deref(),
            Some("creature")
        );
        let any_of = f.any_of.as_ref().expect("any_of");
        assert_eq!(any_of.len(), 2);
        assert_eq!(any_of[0].characteristics.types, ["activated"]);
        assert_eq!(any_of[1].characteristics.types, ["triggered"]);
    }
}
