//! Predefined token catalog (CR 111.10) — membership + display name.

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct TokenEntry {
    name: String,
    #[serde(default)]
    #[allow(dead_code)]
    types: Vec<String>,
    #[serde(default)]
    #[allow(dead_code)]
    subtypes: Vec<String>,
}

#[derive(Deserialize)]
struct Catalog {
    tokens: HashMap<String, TokenEntry>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../catalogs/predefined-tokens.json"
        )))
        .expect("predefined-tokens.json")
    })
}

/// Returns the lowercase catalog slug if `name` is a predefined token.
pub fn is_predefined(name: &str) -> Option<String> {
    let want = name.to_ascii_lowercase();
    catalog()
        .tokens
        .keys()
        .find(|k| k.eq_ignore_ascii_case(&want))
        .map(|k| k.to_ascii_lowercase())
}

/// Printed token name from catalog (`Treasure`), or title-cased slug fallback.
pub fn display_token_name(slug: &str) -> String {
    let want = slug.to_ascii_lowercase();
    if let Some(e) = catalog()
        .tokens
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(&want))
        .map(|(_, e)| e)
    {
        return e.name.clone();
    }
    // Fallback: capitalize first letter of slug.
    let mut chars = slug.chars();
    match chars.next() {
        Some(c) => format!("{}{}", c.to_ascii_uppercase(), chars.as_str()),
        None => slug.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn treasure_and_clue() {
        assert_eq!(is_predefined("Treasure").as_deref(), Some("treasure"));
        assert_eq!(display_token_name("treasure"), "Treasure");
        assert_eq!(display_token_name("clue"), "Clue");
        assert_eq!(display_token_name("junk"), "Junk");
    }
}
