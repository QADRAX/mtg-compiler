//! Pluralization for type/subtype heads (Hero → Heroes, …).

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Catalog {
    irregular: HashMap<String, String>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../catalogs/plurals.json"
        )))
        .expect("plurals.json")
    })
}

/// Plural form of a capitalized type/subtype head.
pub fn pluralize_head(head: &str) -> String {
    if let Some(p) = catalog().irregular.get(head) {
        return p.clone();
    }
    // Case-insensitive irregular lookup (hero → Heroes).
    for (k, v) in &catalog().irregular {
        if k.eq_ignore_ascii_case(head) {
            return v.clone();
        }
    }
    format!("{head}s")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn irregular_and_regular() {
        assert_eq!(pluralize_head("Hero"), "Heroes");
        assert_eq!(pluralize_head("Villain"), "Villains");
        assert_eq!(pluralize_head("Merfolk"), "Merfolk");
        assert_eq!(pluralize_head("Goblin"), "Goblins");
    }
}
