//! Payment methods (CR 702.50 / Improvise / Delve) — not keyword abilities.

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Entry {
    display: String,
}

#[derive(Deserialize)]
struct Catalog {
    methods: HashMap<String, Entry>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../catalogs/payment-methods.json"
        )))
        .expect("payment-methods.json")
    })
}

/// True if `slug` is a payment method (improvise / convoke / delve, …).
pub fn is_payment_method(slug: &str) -> bool {
    let key = slug.to_ascii_lowercase().replace(' ', "_").replace('-', "_");
    catalog().methods.contains_key(&key)
}

/// Oracle display form (`Improvise`), or `None` if unknown.
pub fn display_payment_method(slug: &str) -> Option<&'static str> {
    let key = slug.to_ascii_lowercase().replace(' ', "_").replace('-', "_");
    catalog().methods.get(&key).map(|e| e.display.as_str())
}

/// All payment-method slugs (for spine extraction / tests).
pub fn payment_method_slugs() -> impl Iterator<Item = &'static str> {
    catalog().methods.keys().map(|k| k.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_payment_methods() {
        assert!(is_payment_method("improvise"));
        assert!(is_payment_method("Convoke"));
        assert_eq!(display_payment_method("delve"), Some("Delve"));
        assert!(!is_payment_method("flying"));
    }
}
