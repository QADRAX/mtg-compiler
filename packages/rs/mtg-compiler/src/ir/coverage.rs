//! Typed vs raw coverage metrics.

use serde::{Deserialize, Serialize};

/// Paragraph-level typed/raw coverage estimate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Coverage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typed_chars: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_chars: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typed_ratio: Option<f64>,
}

impl Coverage {
    /// Computes a simple heuristic from ability kinds (typed += 8, raw = text len).
    pub fn from_abilities(abilities: &[crate::ir::Ability]) -> Self {
        let (typed, raw) = crate::ir::ability::coverage_chars(abilities);
        Self {
            typed_chars: Some(typed),
            raw_chars: Some(raw),
            typed_ratio: Some(if typed + raw == 0 {
                1.0
            } else {
                typed as f64 / (typed + raw) as f64
            }),
        }
    }

    /// Placeholder coverage used for multiface aggregates.
    pub fn multiface_placeholder() -> Self {
        Self {
            typed_chars: None,
            raw_chars: None,
            typed_ratio: Some(0.5),
        }
    }
}
