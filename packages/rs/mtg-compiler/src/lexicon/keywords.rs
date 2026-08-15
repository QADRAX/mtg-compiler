//! Keyword membership (CR 702) + emit titles / valued templates.

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct KeywordEntry {
    #[serde(default)]
    #[allow(dead_code)]
    #[serde(rename = "crCategory")]
    cr_category: Option<String>,
}

#[derive(Deserialize)]
struct KeywordsCatalog {
    keywords: HashMap<String, KeywordEntry>,
}

#[derive(Deserialize)]
struct ValuedCatalog {
    templates: HashMap<String, String>,
}

fn keywords_catalog() -> &'static KeywordsCatalog {
    static CATALOG: OnceLock<KeywordsCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../catalogs/keywords-702.json"
        )))
        .expect("keywords-702.json")
    })
}

fn valued_catalog() -> &'static ValuedCatalog {
    static CATALOG: OnceLock<ValuedCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../catalogs/valued-keywords.json"
        )))
        .expect("valued-keywords.json")
    })
}

fn normalize_slug(slug: &str) -> String {
    slug.trim()
        .trim_matches('"')
        .to_ascii_lowercase()
        .replace(' ', "_")
        .replace('-', "_")
}

/// True if `slug` (or its valued base) is in the CR 702 catalog.
pub fn is_keyword(slug: &str) -> bool {
    let s = normalize_slug(slug);
    if keywords_catalog().keywords.contains_key(&s) {
        return true;
    }
    if let Some((base, n)) = s.rsplit_once('_') {
        if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
            return keywords_catalog().keywords.contains_key(base)
                || valued_catalog().templates.contains_key(base);
        }
    }
    false
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => format!("{}{}", c.to_ascii_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

fn lowercase_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => format!("{}{}", c.to_ascii_lowercase(), chars.as_str()),
        None => String::new(),
    }
}

fn keyword_title(slug: &str) -> Option<String> {
    let words: Vec<&str> = slug.split('_').filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return None;
    }
    Some(capitalize_first(&words.join(" ")))
}

/// Emit a single keyword slug (`flying` → `Flying`, `ward_2` → `Ward {2}`).
pub fn emit_keyword_slug(slug: &str) -> Option<String> {
    let s = slug.trim().to_ascii_lowercase();
    if let Some((base, n)) = s.rsplit_once('_') {
        if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
            if let Some(tmpl) = valued_catalog().templates.get(base) {
                return Some(tmpl.replace("{n}", n));
            }
            let title = keyword_title(base)?;
            return Some(format!("{title} {n}"));
        }
    }
    keyword_title(&s)
}

/// Comma-joined keyword line (`Flying, vigilance`).
pub fn emit_keyword_line(slugs: &[&str]) -> Option<String> {
    if slugs.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    for (i, slug) in slugs.iter().enumerate() {
        let t = emit_keyword_slug(slug)?;
        if i == 0 {
            parts.push(t);
        } else {
            parts.push(lowercase_first(&t));
        }
    }
    Some(parts.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valued_and_plain() {
        assert!(is_keyword("flying"));
        assert!(is_keyword("ward_2"));
        assert_eq!(emit_keyword_slug("ward_2").as_deref(), Some("Ward {2}"));
        assert_eq!(emit_keyword_slug("crew_3").as_deref(), Some("Crew 3"));
        assert_eq!(
            emit_keyword_line(&["flying", "vigilance"]).as_deref(),
            Some("Flying, vigilance")
        );
    }
}
