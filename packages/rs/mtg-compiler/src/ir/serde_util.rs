//! Serde helpers for golden-compatible null fields.

use serde::Serializer;

/// Serialize `Option<T>` as JSON `null` when `None` (do not omit the key).
pub fn option_null<S, T>(value: &Option<T>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: serde::Serialize,
{
    match value {
        Some(v) => v.serialize(serializer),
        None => serializer.serialize_none(),
    }
}
