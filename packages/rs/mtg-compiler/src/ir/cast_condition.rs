//! Conditions on how a spell was cast (CR 118 / zone of cast).

use serde::{Deserialize, Serialize};

use crate::ir::Zone;

/// Shared cast-condition for `IfCast`, modal upgrades, and analytics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum CastCondition {
    /// 118.8 — “cast using teamwork” / “kicked” / “bargained”.
    AdditionalPaid { id: String },
    /// 118.9 — conditioned on using an alternative cost.
    AlternativeUsed { id: String },
    /// “If you cast this spell from your graveyard”.
    CastFrom { zone: Zone },
    /// Rare payoffs keyed on a payment method.
    PaymentMethodUsed { id: String },
}

impl CastCondition {
    /// Additional cost paid (`teamwork`, `kicker`, …).
    pub fn additional_paid(id: impl Into<String>) -> Self {
        Self::AdditionalPaid { id: id.into() }
    }
}

#[cfg(test)]
#[path = "../../tests_unit/ir/cast_condition.rs"]
mod tests;
