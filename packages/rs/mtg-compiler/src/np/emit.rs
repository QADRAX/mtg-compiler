//! ObjectFilter → English NP.

use crate::ir::{ControllerRef, ObjectFilter, ObjectKind, ObjectRef, QuantitySpec};
use crate::lexicon::pluralize_head;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerbNumber {
    Singular,
    Plural,
}

/// Emit a printed NP from structured fields only.
pub fn emit(filter: &ObjectFilter, number: VerbNumber) -> Option<String> {
    emit_structured(filter, number)
}

fn emit_structured(filter: &ObjectFilter, number: VerbNumber) -> Option<String> {
    if filter.context.you_and_other {
        return emit_you_and_other(filter, number);
    }
    if let Some(arms) = filter.any_of.as_ref() {
        return emit_any_of(filter, arms, number);
    }

    let mut head = filter_head_singular(filter)?;
    let each_other = filter.context.another && filter.context.bare_plural;
    let plural = !filter.context.each
        && (matches!(number, VerbNumber::Plural)
            || (filter.context.bare_plural && !each_other)
            || matches!(filter.selection.quantity, Some(QuantitySpec::OneOrMore)));
    if plural
        && filter.characteristics.types.len() < 2
        && filter.characteristics.subtypes.len() <= 1
        && !matches!(filter.kind, ObjectKind::Card | ObjectKind::Spell)
    {
        head = pluralize_head(&head);
    }

    if matches!(filter.kind, ObjectKind::Card) {
        let plural_card = match filter.selection.quantity.as_ref() {
            Some(QuantitySpec::UpTo { n })
            | Some(QuantitySpec::Exactly { n })
            | Some(QuantitySpec::EachOfUpTo { n }) => *n > 1,
            Some(QuantitySpec::OneOrMore) => true,
            None => false,
        };
        head = if plural_card {
            format!("{head} cards")
        } else {
            format!("{head} card")
        };
    } else if matches!(filter.kind, ObjectKind::Spell) {
        head = format!("{head} spell");
    }

    if filter.selection.targeted || filter.selection.second_target {
        let land_nontoken_perm = filter.context.nontoken
            && filter.characteristics.not_types.iter().any(|t| t == "land")
            && filter.characteristics.types.is_empty();
        let mut parts = Vec::new();
        match filter.selection.quantity.as_ref() {
            Some(QuantitySpec::UpTo { n }) => {
                parts.push(format!("up to {}", count_word_i64(*n)?));
            }
            Some(QuantitySpec::EachOfUpTo { n }) => {
                parts.push(format!("each of up to {}", count_word_i64(*n)?));
            }
            Some(QuantitySpec::Exactly { n }) => {
                parts.push(count_word_i64(*n)?.to_string());
            }
            Some(QuantitySpec::OneOrMore) | None => {}
        }
        if filter.context.another {
            parts.push("another".into());
        }
        push_target_prefix(&mut parts, &filter.selection);
        if filter.context.nontoken && !land_nontoken_perm {
            parts.push("nontoken".into());
        }
        let (prefix_status, relative_status) = split_status(&filter.context.status);
        for st in prefix_status {
            parts.push(st.to_string());
        }
        parts.push(head);
        if let Some(c) = filter.context.controller {
            parts.push(controller_phrase(c).into());
        }
        if let Some(src) = &filter.context.from_source_type {
            let article = indefinite_article(src);
            parts.push(format!("from {article} {src} source"));
        }
        if let Some(other) = &filter.context.other_than {
            let tip = match other.as_ref() {
                ObjectRef::Filter { filter: tip_f } | ObjectRef::Target { filter: tip_f } => {
                    emit_structured(tip_f, VerbNumber::Singular)?
                }
                _ => return None,
            };
            let tip = tip
                .strip_prefix("a ")
                .or_else(|| tip.strip_prefix("an "))
                .unwrap_or(&tip);
            parts.push(format!("other than {tip}"));
        }
        push_relative_status(&mut parts, &relative_status);
        if let Some(cm) = &filter.context.has_counter {
            let plural = filter.context.bare_plural || matches!(number, VerbNumber::Plural);
            parts.push(emit_counter_clause(cm, plural));
        }
        if !filter.characteristics.keywords.is_empty() {
            let kws: Vec<String> = filter
                .characteristics
                .keywords
                .iter()
                .map(|k| k.replace('_', " "))
                .collect();
            parts.push(format!("with {}", join_with_list(&kws)));
        }
        return Some(parts.join(" "));
    }

    let mut parts = Vec::new();
    let land_nontoken_perm = filter.context.nontoken
        && filter.characteristics.not_types.iter().any(|t| t == "land")
        && filter.characteristics.types.is_empty();
    if matches!(filter.selection.quantity, Some(QuantitySpec::OneOrMore)) {
        parts.push("one or more".to_string());
    } else if each_other {
        parts.push("each other".to_string());
    } else if filter.context.each {
        parts.push("each".to_string());
    } else if filter.context.another {
        parts.push("another".to_string());
    } else if filter.context.bare_plural || matches!(number, VerbNumber::Plural) {
        // no article
    } else {
        let article_word = filter
            .context
            .status
            .iter()
            .find(|s| !status_is_relative(s))
            .map(|s| s.as_str())
            .unwrap_or(head.as_str());
        parts.push(indefinite_article(article_word).to_string());
    }
    if filter.context.nontoken && !land_nontoken_perm {
        parts.push("nontoken".into());
    }
    let (prefix_status, relative_status) = split_status(&filter.context.status);
    for st in prefix_status {
        parts.push(st.to_string());
    }
    parts.push(head);
    if let Some(c) = filter.context.controller {
        parts.push(controller_phrase(c).into());
    }
    if let Some(src) = &filter.context.from_source_type {
        let article = indefinite_article(src);
        parts.push(format!("from {article} {src} source"));
    }
    push_relative_status(&mut parts, &relative_status);
    if let Some(cm) = &filter.context.has_counter {
        let plural = filter.context.bare_plural || matches!(number, VerbNumber::Plural);
        parts.push(emit_counter_clause(cm, plural));
    }
    if !filter.characteristics.keywords.is_empty() {
        let kws: Vec<String> = filter
            .characteristics
            .keywords
            .iter()
            .map(|k| k.replace('_', " "))
            .collect();
        parts.push(format!("with {}", join_with_list(&kws)));
    }
    Some(parts.join(" "))
}

fn status_is_relative(st: &str) -> bool {
    st.contains(' ')
}

fn split_status(status: &[String]) -> (Vec<&str>, Vec<&str>) {
    let mut prefix = Vec::new();
    let mut relative = Vec::new();
    for st in status {
        if status_is_relative(st) {
            relative.push(st.as_str());
        } else {
            prefix.push(st.as_str());
        }
    }
    (prefix, relative)
}

fn push_relative_status(parts: &mut Vec<String>, relative: &[&str]) {
    for st in relative {
        parts.push(format!("that's {st}"));
    }
}

fn emit_counter_clause(cm: &crate::ir::CounterMatch, plural: bool) -> String {
    if plural {
        format!("with {} counters on them", cm.counter)
    } else {
        format!("with a {} counter on it", cm.counter)
    }
}

fn controller_phrase(c: ControllerRef) -> &'static str {
    match c {
        ControllerRef::You => "you control",
        ControllerRef::Opponent => "an opponent controls",
        ControllerRef::Opponents => "your opponents control",
        ControllerRef::EachOpponent => "each opponent controls",
        ControllerRef::DefendingPlayer => "defending player controls",
    }
}

fn count_word_i64(n: i64) -> Option<&'static str> {
    Some(match n {
        1 => "one",
        2 => "two",
        3 => "three",
        4 => "four",
        5 => "five",
        6 => "six",
        7 => "seven",
        8 => "eight",
        9 => "nine",
        10 => "ten",
        _ => return None,
    })
}

fn emit_any_of(parent: &ObjectFilter, arms: &[ObjectFilter], number: VerbNumber) -> Option<String> {
    let mut arm_strs = Vec::new();
    for a in arms {
        let mut leaf = emit_structured(a, number)?;
        // Drop leading articles on leaf arms when parent supplies target.
        if parent.selection.targeted {
            if let Some(r) = leaf.strip_prefix("a ") {
                leaf = r.to_string();
            } else if let Some(r) = leaf.strip_prefix("an ") {
                leaf = r.to_string();
            }
        }
        // Zone suffixes for leaf emit.
        if let Some(z) = a.zone {
            let zphrase = match z {
                crate::ir::Zone::Battlefield => "on the battlefield",
                crate::ir::Zone::Graveyard => "in a graveyard",
                _ => return None,
            };
            if !leaf.contains(zphrase) {
                leaf = format!("{leaf} {zphrase}");
            }
        }
        arm_strs.push(leaf);
    }
    let body = if arms.len() == 2
        && arms[0].characteristics.types.as_slice() == ["activated"]
        && arms[1].characteristics.types.as_slice() == ["triggered"]
    {
        "activated or triggered ability".into()
    } else {
        match arm_strs.as_slice() {
            [] => return None,
            [one] => one.clone(),
            [a, b] => format!("{a} or {b}"),
            _ => {
                let (last, rest) = arm_strs.split_last()?;
                format!("{}, or {last}", rest.join(", "))
            }
        }
    };
    if matches!(parent.kind, ObjectKind::Card) && !parent.selection.targeted {
        let mut heads = Vec::new();
        for a in arms {
            heads.push(filter_head_singular(a)?);
        }
        let body = match heads.as_slice() {
            [] => return None,
            [one] => format!("{one} card"),
            [a, b] => format!("{a} or {b} card"),
            _ => {
                let (last, rest) = heads.split_last()?;
                format!("{}, or {last} card", rest.join(", "))
            }
        };
        return Some(body);
    }
    if parent.selection.targeted {
        let mut parts = Vec::new();
        match parent.selection.quantity.as_ref() {
            Some(QuantitySpec::UpTo { n }) => {
                parts.push(format!("up to {}", count_word_i64(*n)?));
            }
            Some(QuantitySpec::EachOfUpTo { n }) => {
                parts.push(format!("each of up to {}", count_word_i64(*n)?));
            }
            _ => {}
        }
        push_target_prefix(&mut parts, &parent.selection);
        parts.push(body);
        if let Some(c) = parent.context.controller {
            parts.push(controller_phrase(c).into());
        }
        if let Some(src) = &parent.context.from_source_type {
            let article = indefinite_article(src);
            parts.push(format!("from {article} {src} source"));
        }
        return Some(parts.join(" "));
    }
    Some(body)
}

fn push_target_prefix(parts: &mut Vec<String>, selection: &crate::ir::Selection) {
    if selection.second_target {
        parts.push("a".into());
        parts.push("second".into());
        parts.push("target".into());
    } else if selection.targeted {
        parts.push("target".into());
    }
}

fn emit_you_and_other(filter: &ObjectFilter, _number: VerbNumber) -> Option<String> {
    let mut head = filter_head_singular(filter)?;
    // "you and other Heroes/creatures you control" — head is plural.
    head = pluralize_head(&head);
    Some(format!("you and other {head} you control"))
}

fn filter_head_singular(filter: &ObjectFilter) -> Option<String> {
    let ch = &filter.characteristics;
    if ch.not_types.iter().any(|t| t == "land") && ch.types.is_empty() {
        return Some(if filter.context.nontoken {
            "nonland, nontoken permanent".into()
        } else {
            "nonland permanent".into()
        });
    }
    if ch.not_types.iter().any(|t| t == "creature") && ch.types.len() == 2 {
        return Some(format!(
            "noncreature {} or noncreature {}",
            ch.types[0], ch.types[1]
        ));
    }
    if ch.not_types.iter().any(|t| t == "creature") && ch.types.len() == 1 {
        return Some(format!("noncreature {}", ch.types[0]));
    }
    if ch.types.as_slice() == ["activated"] {
        return Some("activated ability".into());
    }
    if ch.types.as_slice() == ["triggered"] {
        return Some("triggered ability".into());
    }
    if ch.types.as_slice() == ["instant", "sorcery"] {
        return Some("instant and/or sorcery".into());
    }
    if ch.types.len() >= 2 {
        return Some(ch.types.join(" or "));
    }
    if let Some(st) = ch.subtypes.first() {
        let head = if ch.not_subtypes.iter().any(|s| s == "Aura") && st == "enchantment" {
            "non-Aura enchantment".to_string()
        } else {
            st.clone()
        };
        return Some(head);
    }
    if ch.not_subtypes.iter().any(|s| s == "Aura") && ch.types.as_slice() == ["enchantment"] {
        return Some("non-Aura enchantment".into());
    }
    ch.types.first().cloned()
}

fn indefinite_article(head: &str) -> &'static str {
    let c = head.chars().next().map(|c| c.to_ascii_lowercase());
    match c {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

fn join_with_list(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        _ => {
            let (last, rest) = parts.split_last().unwrap();
            format!("{}, and {last}", rest.join(", "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Characteristics, MatchContext, ObjectMatch, Selection};

    #[test]
    fn emit_creatures_your_opponents_control() {
        let f = ObjectFilter {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            context: MatchContext {
                controller: Some(ControllerRef::Opponents),
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Plural),
            Some("creatures your opponents control".into())
        );
    }

    #[test]
    fn emit_creature_you_control() {
        let f = ObjectMatch {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            context: MatchContext {
                controller: Some(ControllerRef::You),
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("a creature you control")
        );
    }

    #[test]
    fn emit_each_creature_you_control() {
        let f = ObjectMatch {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            context: MatchContext {
                controller: Some(ControllerRef::You),
                each: true,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("each creature you control")
        );
    }

    #[test]
    fn emit_target_creature() {
        let f = ObjectMatch {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            selection: Selection {
                targeted: true,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("target creature")
        );
    }

    #[test]
    fn emit_another_villain() {
        let f = ObjectMatch {
            characteristics: Characteristics {
                subtypes: vec!["Villain".into()],
                ..Default::default()
            },
            context: MatchContext {
                another: true,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("another Villain")
        );
    }

    #[test]
    fn emit_you_and_other_heroes() {
        let f = ObjectMatch {
            characteristics: Characteristics {
                subtypes: vec!["Hero".into()],
                ..Default::default()
            },
            context: MatchContext {
                another: true,
                you_and_other: true,
                controller: Some(ControllerRef::You),
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Plural).as_deref(),
            Some("you and other Heroes you control")
        );
    }

    #[test]
    fn emit_text_escape() {
        // Free-text NP escape hatch is gone; empty filter does not invent English.
        let f = ObjectMatch {
            ..Default::default()
        };
        assert!(emit(&f, VerbNumber::Singular).is_none());
    }

    #[test]
    fn emit_up_to_one_target_creature_card() {
        let f = ObjectMatch {
            kind: ObjectKind::Card,
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            selection: Selection {
                targeted: true,
                quantity: Some(QuantitySpec::UpTo { n: 1 }),
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("up to one target creature card")
        );
    }

    #[test]
    fn emit_noncreature_artifact_or_enchantment() {
        let f = ObjectMatch {
            characteristics: Characteristics {
                types: vec!["artifact".into(), "enchantment".into()],
                not_types: vec!["creature".into()],
                ..Default::default()
            },
            selection: Selection {
                targeted: true,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("target noncreature artifact or noncreature enchantment")
        );
    }

    #[test]
    fn emit_instant_and_or_sorcery_cards() {
        let f = ObjectMatch {
            kind: ObjectKind::Card,
            characteristics: Characteristics {
                types: vec!["instant".into(), "sorcery".into()],
                ..Default::default()
            },
            selection: Selection {
                targeted: true,
                quantity: Some(QuantitySpec::UpTo { n: 2 }),
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("up to two target instant and/or sorcery cards")
        );
    }

    #[test]
    fn emit_artifact_or_enchantment_card_targeted() {
        let f = ObjectMatch {
            kind: ObjectKind::Card,
            characteristics: Characteristics {
                types: vec!["artifact".into(), "enchantment".into()],
                ..Default::default()
            },
            selection: Selection {
                targeted: true,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("target artifact or enchantment card")
        );
    }

    #[test]
    fn emit_creature_opponent_controls_targeted() {
        let f = ObjectMatch {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            context: MatchContext {
                controller: Some(ControllerRef::Opponent),
                ..Default::default()
            },
            selection: Selection {
                targeted: true,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("target creature an opponent controls")
        );
    }

    #[test]
    fn emit_defending_player_controls() {
        let f = ObjectMatch {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            context: MatchContext {
                controller: Some(ControllerRef::DefendingPlayer),
                ..Default::default()
            },
            selection: Selection {
                targeted: true,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("target creature defending player controls")
        );
    }

    #[test]
    fn emit_creatures_you_control_with_plus_one_counters() {
        let f = ObjectFilter {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            context: MatchContext {
                controller: Some(ControllerRef::You),
                bare_plural: true,
                has_counter: Some(crate::ir::CounterMatch {
                    counter: "+1/+1".into(),
                    at_least: 1,
                }),
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Plural),
            Some("creatures you control with +1/+1 counters on them".into())
        );
    }

    #[test]
    fn emit_creatures_with_flying_unchanged() {
        let f = ObjectFilter {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                keywords: vec!["flying".into()],
                ..Default::default()
            },
            context: MatchContext {
                bare_plural: true,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Plural),
            Some("creatures with flying".into())
        );
    }

    #[test]
    fn emit_creature_with_a_plus_one_counter_on_it() {
        let f = ObjectFilter {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            context: MatchContext {
                has_counter: Some(crate::ir::CounterMatch {
                    counter: "+1/+1".into(),
                    at_least: 1,
                }),
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular),
            Some("a creature with a +1/+1 counter on it".into())
        );
    }

    #[test]
    fn emit_second_target_artifact_you_control() {
        let f = crate::np::parse("a second target artifact you control");
        assert!(f.selection.second_target);
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("a second target artifact you control")
        );
    }

    #[test]
    fn emit_copy_target_activated_or_triggered_ability() {
        let f = ObjectFilter {
            any_of: Some(vec![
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
            ]),
            context: MatchContext {
                controller: Some(crate::ir::ControllerRef::You),
                from_source_type: Some("creature".into()),
                ..Default::default()
            },
            selection: Selection {
                targeted: true,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular),
            Some(
                "target activated or triggered ability you control from a creature source".into()
            )
        );
    }
}
