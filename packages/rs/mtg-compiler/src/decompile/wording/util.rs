//! Shared string / NP helpers for oracle emit.

use super::EmitCtx;

pub(crate) fn indefinite_article(head: &str) -> &'static str {
    let c = head.chars().next().map(|c| c.to_ascii_lowercase());
    match c {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

pub(crate) fn source_possessive(ctx: &EmitCtx<'_>) -> &'static str {
    match ctx.grammatical_gender {
        Some(crate::ir::GrammaticalGender::Feminine) => "her",
        Some(crate::ir::GrammaticalGender::Masculine) => "his",
        Some(crate::ir::GrammaticalGender::Neuter) | None => "its",
    }
}

pub(crate) fn source_noun(ctx: &EmitCtx<'_>) -> &'static str {
    let sub = |name: &str| {
        ctx.source_subtypes
            .iter()
            .any(|s| s.eq_ignore_ascii_case(name))
    };
    if sub("Equipment") {
        "Equipment"
    } else if sub("Aura") {
        "Aura"
    } else if sub("Vehicle") {
        "Vehicle"
    } else if sub("Saga") {
        "Saga"
    } else if ctx.source_types.iter().any(|t| t == "enchantment") {
        "enchantment"
    } else if ctx.source_types.iter().any(|t| t == "creature") {
        "creature"
    } else if ctx.source_types.iter().any(|t| t == "artifact") {
        "artifact"
    } else if ctx.source_types.iter().any(|t| t == "land") {
        "land"
    } else {
        "permanent"
    }
}

pub(crate) fn format_pt(power: i64, toughness: i64) -> String {
    let neg = power < 0 || toughness < 0;
    format!("{}/{}", format_pt_half(power, neg), format_pt_half(toughness, neg))
}

pub(crate) fn format_pt_half(n: i64, neg_context: bool) -> String {
    if n > 0 {
        format!("+{n}")
    } else if n < 0 {
        n.to_string()
    } else if neg_context {
        "-0".into()
    } else {
        "+0".into()
    }
}

pub(crate) fn get_verb(subject: &str) -> &'static str {
    let s = subject.to_ascii_lowercase();
    // Plural subjects: "creatures you control", "Heroes you control", "Other Merfolk…"
    if s.starts_with("creatures ")
        || s.starts_with("heroes ")
        || s.starts_with("other ")
        || s.starts_with("attacking ")
        || s.contains("creatures you control")
        || s.contains("heroes you control")
        || s.contains("merfolk you control")
        || s.contains("tokens ")
    {
        "get"
    } else {
        "gets"
    }
}

pub(crate) fn have_verb(subject: &str) -> &'static str {
    let s = subject.to_ascii_lowercase();
    if s.starts_with("creatures ")
        || s.starts_with("heroes ")
        || s.starts_with("villains ")
        || s.starts_with("attacking ")
        || s.starts_with("those ")
        || s.starts_with("you")
        || s.contains("creatures you control")
        || s.contains("tokens ")
        || s.contains("spells ")
        || s.contains(" and ")
    {
        "have"
    } else {
        "has"
    }
}

pub(crate) fn mid_sentence_clause(s: &str) -> String {
    let t = s.trim();
    let first = t.split_whitespace().next().unwrap_or("");
    match first.to_ascii_lowercase().as_str() {
        "you" | "this" | "it" | "he" | "she" | "they" | "enchanted" | "equipped"
        | "target" | "each" | "all" | "another" | "a" | "an" | "the" | "draw" | "put"
        | "create" | "exile" | "destroy" | "return" | "search" | "look" | "mill"
        | "scry" | "surveil" | "gain" | "untap" | "tap" | "sacrifice" | "discard"
        | "counter" | "fight" | "attach" | "transform" | "add" | "deal" | "deals" => {
            lowercase_first(t)
        }
        _ => t.to_string(),
    }
}

pub(crate) fn source_is_legendary(ctx: &EmitCtx<'_>) -> bool {
    ctx.source_supertypes
        .iter()
        .any(|s| s.eq_ignore_ascii_case("Legendary"))
}

pub(crate) fn short_source_name(ctx: &EmitCtx<'_>) -> Option<String> {
    let name = ctx.source_name?;
    Some(
        name.split("//")
            .next()?
            .split(',')
            .next()?
            .trim()
            .to_string(),
    )
}

/// Nominative source (`He` / `She` / `It` / `this creature` / short name).
pub(crate) fn source_nominative(ctx: &EmitCtx<'_>) -> Option<String> {
    match ctx.grammatical_gender {
        Some(crate::ir::GrammaticalGender::Feminine) => Some("she".into()),
        Some(crate::ir::GrammaticalGender::Masculine) => Some("he".into()),
        Some(crate::ir::GrammaticalGender::Neuter) => Some("it".into()),
        None if source_is_legendary(ctx) => short_source_name(ctx),
        None if !ctx.source_types.is_empty() || !ctx.source_subtypes.is_empty() => {
            Some(format!("this {}", source_noun(ctx)))
        }
        None => Some("it".into()),
    }
}

pub(crate) fn color_phrase(colors: Option<&[String]>) -> Option<String> {
    match colors {
        None | Some([]) => Some("colorless".into()),
        Some([c]) => color_word(c).map(str::to_string),
        Some(_) => None, // multi-color: later oleada
    }
}

pub(crate) fn must_attack_quote() -> &'static str {
    "This token attacks each combat if able."
}

pub(crate) fn counter_phrase(counter: &str) -> String {
    let article = if starts_with_vowel_sound(counter) {
        "an"
    } else {
        "a"
    };
    format!("{article} {counter} counter")
}

pub(crate) fn starts_with_vowel_sound(s: &str) -> bool {
    matches!(
        s.chars().next().map(|c| c.to_ascii_lowercase()),
        Some('a' | 'e' | 'i' | 'o' | 'u')
    )
}

pub(crate) fn color_word(c: &str) -> Option<&'static str> {
    match c {
        "W" => Some("white"),
        "U" => Some("blue"),
        "B" => Some("black"),
        "R" => Some("red"),
        "G" => Some("green"),
        _ => None,
    }
}

pub(crate) fn join_with_list(parts: &[String]) -> String {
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

pub(crate) fn ensure_sentence_period(s: &str) -> String {
    let t = s.trim();
    // Quoted create abilities often end with `."` — do not add a second period.
    if t.ends_with('.') || t.ends_with('"') {
        t.to_string()
    } else {
        format!("{t}.")
    }
}

pub(crate) fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

pub(crate) fn lowercase_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_ascii_lowercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}
