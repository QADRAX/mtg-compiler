//! Stable JSON comparison for golden harnesses.

use serde_json::{Map, Value};

/// Drop volatile fields, then sort object keys recursively for stable equality.
pub fn canonicalize_game_line(mut v: Value) -> Value {
    if let Value::Object(ref mut map) = v {
        map.remove("diagnostics");
        map.remove("coverage");
    }
    sort_keys(v)
}

pub fn sort_keys(v: Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut keys: Vec<_> = map.keys().cloned().collect();
            keys.sort();
            let mut out = Map::new();
            for k in keys {
                if let Some(val) = map.get(&k) {
                    out.insert(k, sort_keys(val.clone()));
                }
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.into_iter().map(sort_keys).collect()),
        other => other,
    }
}

pub fn graphs_equal(a: &Value, b: &Value) -> bool {
    canonicalize_game_line(a.clone()) == canonicalize_game_line(b.clone())
}
