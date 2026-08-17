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

/// `{2}` / `{1}{B}{B}` — one or more braced mana symbols.
pub fn is_mana_cost_suffix(s: &str) -> bool {
    let s = s.trim();
    if !s.starts_with('{') {
        return false;
    }
    let mut rest = s;
    while !rest.is_empty() {
        if !rest.starts_with('{') {
            return false;
        }
        let Some(end) = rest.find('}') else {
            return false;
        };
        rest = rest[end + 1..].trim_start();
    }
    true
}

/// True if `slug` (or its valued base) is in the CR 702 catalog.
pub fn is_keyword(slug: &str) -> bool {
    let s = normalize_slug(slug);
    if keywords_catalog().keywords.contains_key(&s) {
        return true;
    }
    if let Some((base, n)) = s.rsplit_once('_') {
        if n.is_empty() {
            return false;
        }
        let valued = n.chars().all(|c| c.is_ascii_digit()) || is_mana_cost_suffix(n);
        if valued {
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
    let raw = slug.trim();
    if let Some((base_raw, n_raw)) = raw.rsplit_once('_') {
        if is_mana_cost_suffix(n_raw) {
            let base = base_raw.to_ascii_lowercase().replace('-', "_");
            let title = keyword_title(&base)?;
            return Some(format!("{title} {n_raw}"));
        }
        if !n_raw.is_empty() && n_raw.chars().all(|c| c.is_ascii_digit()) {
            let base = base_raw.to_ascii_lowercase();
            if let Some(tmpl) = valued_catalog().templates.get(base.as_str()) {
                return Some(tmpl.replace("{n}", n_raw));
            }
            let title = keyword_title(&base)?;
            return Some(format!("{title} {n_raw}"));
        }
    }
    keyword_title(&normalize_slug(raw))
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

    #[test]
    fn cr702_index_and_sneak_mana() {
        assert!(is_keyword("sneak"));
        assert!(is_keyword("sneak_{1}{B}{B}"));
        assert!(is_keyword("living_weapon"));
        assert!(is_keyword("boast"));
        assert!(!is_keyword("intangibility"));
        assert!(!is_keyword("scry"));
        assert_eq!(
            emit_keyword_slug("sneak_{1}{B}{B}").as_deref(),
            Some("Sneak {1}{B}{B}")
        );
    }
}
