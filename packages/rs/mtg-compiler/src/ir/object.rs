//! Permanent / spell object templates after a play line.

use serde::{Deserialize, Serialize};

use crate::ir::ability::Ability;
use crate::ir::serde_util::option_null;

/// Characteristic blob on a permanent or spell object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObjectState {
    pub name: String,
    pub supertypes: Vec<String>,
    pub types: Vec<String>,
    pub subtypes: Vec<String>,
    #[serde(default, serialize_with = "option_null")]
    pub power: Option<String>,
    #[serde(default, serialize_with = "option_null")]
    pub toughness: Option<String>,
    #[serde(default, serialize_with = "option_null")]
    pub loyalty: Option<String>,
    #[serde(default, serialize_with = "option_null")]
    pub defense: Option<String>,
    #[serde(default, serialize_with = "option_null")]
    pub colors: Option<Vec<String>>,
    /// Face-level keywords list (Scryfall face keywords; often empty).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
}

impl ObjectState {
    /// Reconstructs a human type line from state tokens.
    pub fn type_line(&self) -> String {
        let mut parts = Vec::new();
        parts.extend(self.supertypes.iter().cloned());
        for t in &self.types {
            let mut c = t.chars();
            let titled = c
                .next()
                .map(|ch| ch.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default();
            parts.push(titled);
        }
        let mut line = parts.join(" ");
        if !self.subtypes.is_empty() {
            line.push_str(" — ");
            line.push_str(&self.subtypes.join(" "));
        }
        line
    }
}

/// Wire marker for `as_permanent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AsPermanentKind {
    AsPermanent,
}

impl Default for AsPermanentKind {
    fn default() -> Self {
        Self::AsPermanent
    }
}

/// Permanent template after cast/play_land.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AsPermanent {
    pub kind: AsPermanentKind,
    pub state: ObjectState,
    pub abilities: Vec<Ability>,
}

impl AsPermanent {
    /// Builds an `as_permanent` node with abilities.
    pub fn new(state: ObjectState, abilities: Vec<Ability>) -> Self {
        Self {
            kind: AsPermanentKind::AsPermanent,
            state,
            abilities,
        }
    }
}

/// Wire marker for `as_spell`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AsSpellKind {
    AsSpell,
}

impl Default for AsSpellKind {
    fn default() -> Self {
        Self::AsSpell
    }
}

/// Instant/sorcery spell object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AsSpell {
    pub kind: AsSpellKind,
    pub state: ObjectState,
    pub abilities: Vec<Ability>,
}

impl AsSpell {
    /// Builds an `as_spell` node with abilities.
    pub fn new(state: ObjectState, abilities: Vec<Ability>) -> Self {
        Self {
            kind: AsSpellKind::AsSpell,
            state,
            abilities,
        }
    }
}
