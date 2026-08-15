//! Predefined token catalog (CR 111.10).

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Catalog {
    tokens: HashMap<String, serde_json::Value>,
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
