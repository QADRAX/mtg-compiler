//! Copy specification for “becomes a copy of …” (CR 706).

use serde::{Deserialize, Serialize};

use crate::ir::ability::Ability;
use crate::ir::duration::Duration;
use crate::ir::filter::ObjectRef;

/// Exceptions layered onto a copy effect (`except …`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CopyExcept {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `Some(true)` = legendary; `Some(false)` = isn't legendary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_legendary: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toughness: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtypes: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_addition_to_other_types: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    /// Nested granted abilities (quoted on copy except).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abilities: Vec<Ability>,
}

impl CopyExcept {
    pub fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.set_legendary.is_none()
            && self.power.is_none()
            && self.toughness.is_none()
            && self.types.is_empty()
            && self.subtypes.is_empty()
            && !self.in_addition_to_other_types
            && self.keywords.is_empty()
            && self.abilities.is_empty()
    }
}

/// Source object, exceptions, and duration for a becomes-copy effect.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopySpec {
    pub source: ObjectRef,
    #[serde(default, skip_serializing_if = "CopyExcept::is_empty")]
    pub except: CopyExcept,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<Duration>,
}
