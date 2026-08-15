//! Type-line / P/T / keyword change payload for `Becomes` (CR 612 / 613).

use serde::{Deserialize, Serialize};

/// Structured “becomes a …” continuous type change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TypeChange {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtypes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toughness: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abilities: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_addition_to_other_types: bool,
}

impl TypeChange {
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
            && self.subtypes.is_empty()
            && self.power.is_none()
            && self.toughness.is_none()
            && self.colors.is_empty()
            && self.keywords.is_empty()
            && self.abilities.is_empty()
            && !self.in_addition_to_other_types
    }
}
