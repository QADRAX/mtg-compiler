//! Object filters, quantities, refs, and non-targeted recipients.

use serde::{Deserialize, Serialize};

/// Predicate over game objects or players (CR 109 / “each” / “for each”).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ObjectFilter {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtypes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_subtypes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_types: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub players: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Printed “another …”.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub another: bool,
    /// Printed “nontoken …”.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nontoken: bool,
    /// e.g. `"one_or_more"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<String>,
    /// e.g. `"attacking"`, `"equipped"`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub status: Vec<String>,
    /// Printed `with flying` / `with deathtouch` (keyword ability names).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
}

/// Who an effect applies to (CR 109 `it` / `this` / 115 target).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum ObjectRef {
    It,
    This,
    You,
    Target { filter: ObjectFilter },
    Filter { filter: ObjectFilter },
}

impl ObjectRef {
    /// Anaphoric `it`.
    pub fn it() -> Self {
        Self::It
    }

    /// Source object (`this enchantment` / `this creature`).
    pub fn this() -> Self {
        Self::This
    }

    /// CR 115 `target creature`.
    pub fn target_creature() -> Self {
        Self::Target {
            filter: ObjectFilter {
                types: vec!["creature".into()],
                ..ObjectFilter::default()
            },
        }
    }

    /// CR 115 `target creature you control`.
    pub fn target_creature_you_control() -> Self {
        Self::Target {
            filter: ObjectFilter {
                types: vec!["creature".into()],
                controller: Some("you".into()),
                ..ObjectFilter::default()
            },
        }
    }

    /// Leftover named/other object as filter text.
    pub fn filter_text(text: impl Into<String>) -> Self {
        Self::Filter {
            filter: ObjectFilter {
                text: Some(text.into()),
                ..ObjectFilter::default()
            },
        }
    }
}

/// What `for each` counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Count {
    Objects { filter: ObjectFilter },
    Counters { counter: String, on: ObjectRef },
}

/// How many tokens / counters / copies an effect produces.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Quantity {
    Fixed { amount: i64 },
    ForEach { count: Count },
}

/// Non-targeted recipient (CR 115 does not apply).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Recipient {
    Each { filter: ObjectFilter },
}
