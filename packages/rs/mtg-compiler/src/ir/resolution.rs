//! Resolution mechanics for primary play lines.

use serde::{Deserialize, Serialize};

/// How a card play resolves under the game rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionKind {
    #[default]
    UsesStack,
    ManaAbility,
    SpecialAction,
    StaticContinuous,
}
