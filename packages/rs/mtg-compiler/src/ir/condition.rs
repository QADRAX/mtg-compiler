//! Conditions on static abilities / replacements.

use serde::{Deserialize, Serialize};

/// Predicate attached to a continuous/static ability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Condition {
    HasCounter {
        counter: String,
        on: String,
    },
    ThisAuraLeavesBattlefield,
    ThisEnchantmentLeavesBattlefield,
    OpponentHasCastSpellThisTurn,
}
