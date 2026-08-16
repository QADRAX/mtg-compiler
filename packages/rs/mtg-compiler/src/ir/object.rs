//! Permanent / spell object templates after a play line.

use serde::{Deserialize, Serialize};

use crate::ir::ability::Ability;
use crate::ir::serde_util::option_null;

/// Face-level grammatical gender for source anaphora (`him` / `her` / `it`).
/// Not a CR 109.3 characteristic; wording metadata for emit fidelity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrammaticalGender {
    Masculine,
    Feminine,
    Neuter,
}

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
    /// Oracle-inferred source gender; omitted when there is no cue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grammatical_gender: Option<GrammaticalGender>,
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

/// Wire marker for `as_permanent` / nested token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AsPermanentKind {
    AsPermanent,
    TokenBlueprint,
}

impl Default for AsPermanentKind {
    fn default() -> Self {
        Self::AsPermanent
    }
}

/// Permanent template after cast/play_land, or a nested token (CR 111).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AsPermanent {
    pub kind: AsPermanentKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predefined: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<ObjectState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abilities: Vec<Ability>,
}

impl AsPermanent {
    /// Builds an `as_permanent` node with abilities.
    pub fn new(state: ObjectState, abilities: Vec<Ability>) -> Self {
        Self {
            kind: AsPermanentKind::AsPermanent,
            predefined: None,
            state: Some(state),
            abilities,
        }
    }

    /// Custom creature token (CR 111).
    pub fn token(state: ObjectState, abilities: Vec<Ability>) -> Self {
        Self {
            kind: AsPermanentKind::TokenBlueprint,
            predefined: None,
            state: Some(state),
            abilities,
        }
    }

    /// Predefined token slug only (CR 111.10).
    pub fn predefined_token(slug: impl Into<String>) -> Self {
        Self {
            kind: AsPermanentKind::TokenBlueprint,
            predefined: Some(slug.into()),
            state: None,
            abilities: vec![],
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

#[cfg(test)]
#[path = "../../tests_unit/ir/object_gender.rs"]
mod tests;

