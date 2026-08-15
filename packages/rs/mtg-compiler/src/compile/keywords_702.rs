//! CR 702 keyword catalog lookup.

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Catalog {
    keywords: HashMap<String, serde_json::Value>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../catalogs/keywords-702.json"
        )))
        .expect("keywords-702.json")
    })
}

/// True if `slug` is a 702 keyword (lowercase, spaces/hyphens as underscores).
pub fn is_keyword(slug: &str) -> bool {
    let s = slug
        .trim()
        .trim_matches('"')
        .to_ascii_lowercase()
        .replace(' ', "_")
        .replace('-', "_");
    catalog().keywords.contains_key(&s)
}
