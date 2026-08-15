//! ObjectFilter → English NP.

use crate::ir::{ControllerRef, ObjectFilter, ObjectKind};
use crate::lexicon::pluralize_head;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerbNumber {
    Singular,
    Plural,
}

/// Emit a printed NP. Prefer structured fields; fall back to `filter.text`.
pub fn emit(filter: &ObjectFilter, number: VerbNumber) -> Option<String> {
    if let Some(t) = filter.text.as_deref() {
        let t = t.trim();
        if !t.is_empty() {
            return Some(t.to_string());
        }
    }
    emit_structured(filter, number)
}

fn emit_structured(filter: &ObjectFilter, number: VerbNumber) -> Option<String> {
    if filter.context.you_and_other {
        return emit_you_and_other(filter, number);
    }

    let mut head = filter_head_singular(filter)?;
    let plural = matches!(number, VerbNumber::Plural)
        || filter.context.bare_plural
        || filter.selection.quantity.as_deref() == Some("one_or_more");
    if plural
        && filter.characteristics.types.len() < 2
        && filter.characteristics.subtypes.len() <= 1
        && !matches!(filter.kind, ObjectKind::Card | ObjectKind::Spell)
    {
        head = pluralize_head(&head);
    }

    if matches!(filter.kind, ObjectKind::Card) {
        head = format!("{head} card");
    } else if matches!(filter.kind, ObjectKind::Spell) {
        head = format!("{head} spell");
    }

    if filter.selection.targeted {
        let mut parts = Vec::new();
        if let Some(q) = filter.selection.quantity.as_deref() {
            if let Some(n) = q.strip_prefix("up_to_") {
                parts.push(format!("up to {}", count_word(n)?));
            }
        }
        parts.push("target".to_string());
        if filter.context.nontoken {
            parts.push("nontoken".into());
        }
        for st in &filter.context.status {
            parts.push(st.clone());
        }
        parts.push(head);
        if let Some(c) = filter.context.controller {
            parts.push(controller_phrase(c).into());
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
    if filter.selection.quantity.as_deref() == Some("one_or_more") {
        parts.push("one or more".to_string());
    } else if filter.context.another {
        parts.push("another".to_string());
    } else if filter.context.bare_plural {
        // no article
    } else {
        let article_word = filter
            .context
            .status
            .first()
            .map(|s| s.as_str())
            .unwrap_or(head.as_str());
        parts.push(indefinite_article(article_word).to_string());
    }
    if filter.context.nontoken {
        parts.push("nontoken".into());
    }
    for st in &filter.context.status {
        parts.push(st.clone());
    }
    parts.push(head);
    if let Some(c) = filter.context.controller {
        parts.push(controller_phrase(c).into());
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

fn controller_phrase(c: ControllerRef) -> &'static str {
    match c {
        ControllerRef::You => "you control",
        ControllerRef::Opponent => "an opponent controls",
        ControllerRef::EachOpponent => "each opponent controls",
        ControllerRef::DefendingPlayer => "defending player controls",
    }
}

fn count_word(n: &str) -> Option<&'static str> {
    Some(match n {
        "1" => "one",
        "2" => "two",
        "3" => "three",
        "4" => "four",
        "5" => "five",
        "6" => "six",
        "7" => "seven",
        "8" => "eight",
        "9" => "nine",
        "10" => "ten",
        _ => return None,
    })
}

fn emit_you_and_other(filter: &ObjectFilter, _number: VerbNumber) -> Option<String> {
    let mut head = filter_head_singular(filter)?;
    // "you and other Heroes/creatures you control" — head is plural.
    head = pluralize_head(&head);
    Some(format!("you and other {head} you control"))
}

fn filter_head_singular(filter: &ObjectFilter) -> Option<String> {
    let ch = &filter.characteristics;
    if !ch.not_types.is_empty() {
        if ch.not_types.iter().any(|t| t == "land") && ch.types.iter().any(|t| t == "permanent") {
            return Some("nonland permanent".into());
        }
    }
    if ch.types.len() >= 2 {
        return Some(ch.types.join(" or "));
    }
    if let Some(st) = ch.subtypes.first() {
        return Some(st.clone());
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
        let f = ObjectMatch {
            text: Some("target creature an opponent controls".into()),
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("target creature an opponent controls")
        );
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
                quantity: Some("up_to_1".into()),
            },
            ..Default::default()
        };
        assert_eq!(
            emit(&f, VerbNumber::Singular).as_deref(),
            Some("up to one target creature card")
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
}
