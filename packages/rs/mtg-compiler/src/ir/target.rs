//! Targets and filters.

use serde::{Deserialize, Serialize};

use crate::ir::filter::{ObjectFilter, ObjectRef};

/// A spell/ability target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Target {
    Target { filter: TargetFilter },
}

/// Target filter object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub any_target: Option<bool>,
    /// Printed `any other target`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub other: bool,
}

impl TargetFilter {
    /// “any target” filter used by damage one-shots.
    pub fn any_target() -> Self {
        Self {
            any_target: Some(true),
            other: false,
        }
    }

    /// “any other target”.
    pub fn any_other_target() -> Self {
        Self {
            any_target: Some(true),
            other: true,
        }
    }
}

/// Grant / continuous effect recipient.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum EffectTo {
    Filter { filter: ObjectFilter },
    /// Anaphoric / typed object ref (`that creature`, `it`, …).
    Ref { what: ObjectRef },
    EnchantedCreature,
    EquippedCreature,
}
