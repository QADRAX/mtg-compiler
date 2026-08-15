//! Counter vocabulary catalog (put counters / for-each counts).

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Entry {
    display: String,
    #[serde(default)]
    aliases: Vec<String>,
}

#[derive(Deserialize)]
struct Catalog {
    #[allow(dead_code)]
    version: String,
    counters: HashMap<String, Entry>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../catalogs/counters.json"
        )))
        .expect("counters.json")
    })
}

fn norm(s: &str) -> String {
    s.trim().to_ascii_lowercase()
}

/// Canonical catalog id for a printed or id form (`+1/+1` → `p1p1`).
pub fn normalize_counter(id_or_display: &str) -> Option<&'static str> {
    let key = norm(id_or_display);
    catalog().counters.iter().find_map(|(id, e)| {
        if norm(id) == key || norm(&e.display) == key || e.aliases.iter().any(|a| norm(a) == key) {
            Some(id.as_str())
        } else {
            None
        }
    })
}

/// True if known catalog counter (id, display, or alias).
pub fn is_counter(id_or_display: &str) -> bool {
    normalize_counter(id_or_display).is_some()
}

/// Printed form for emit (`p1p1` → `+1/+1`).
pub fn display_counter(id: &str) -> Option<&'static str> {
    let id = normalize_counter(id)?;
    catalog().counters.get(id).map(|e| e.display.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_p1p1() {
        assert_eq!(display_counter("p1p1"), Some("+1/+1"));
        assert!(is_counter("+1/+1"));
        assert_eq!(normalize_counter("+1/+1"), Some("p1p1"));
    }
}
