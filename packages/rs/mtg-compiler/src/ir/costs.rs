//! Cost model (CR 118 / 202) — typed subset used by harnesses.

use serde::{Deserialize, Serialize};

use crate::ir::serde_util::option_null;

/// Formal costs on a play line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Costs {
    #[serde(default, serialize_with = "option_null")]
    pub mana_cost: Option<String>,
    #[serde(default)]
    pub mana_value: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment: Option<Payment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_methods: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional: Option<AdditionalCost>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_reduction: Option<CostReduction>,
}

impl Costs {
    /// Mana cost + MV from the card; optional payment methods (convoke/delve).
    pub fn from_card(
        mana_cost: Option<String>,
        mana_value: f64,
        payment_methods: Vec<String>,
    ) -> Self {
        Self {
            mana_cost,
            mana_value,
            payment: None,
            payment_methods: if payment_methods.is_empty() {
                None
            } else {
                Some(payment_methods)
            },
            additional: None,
            cost_reduction: None,
        }
    }

    /// Land-play payment (CR 305) — null mana cost + `land_play` mode.
    pub fn land_play(mana_value: f64) -> Self {
        Self {
            mana_cost: None,
            mana_value,
            payment: Some(Payment {
                mode: "land_play".into(),
            }),
            payment_methods: None,
            additional: None,
            cost_reduction: None,
        }
    }

    /// Merges an additional-cost patch (e.g. teamwork) into this costs object.
    pub fn with_additional(mut self, additional: AdditionalCost) -> Self {
        self.additional = Some(additional);
        self
    }

    /// Merges a cost-reduction patch into this costs object.
    pub fn with_cost_reduction(mut self, cost_reduction: CostReduction) -> Self {
        self.cost_reduction = Some(cost_reduction);
        self
    }
}

/// Costs on an activated ability (only the fields fixtures emit).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivationCosts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mana_cost: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tap: Option<bool>,
    /// Non-mana/non-tap cost fragments (`Discard a card`, `Sacrifice an artifact`, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Vec<String>>,
}

impl ActivationCosts {
    /// `{T}` activation.
    pub fn tap_only() -> Self {
        Self {
            mana_cost: None,
            tap: Some(true),
            extra: None,
        }
    }

    /// Mana-only activation (equip / power-up).
    pub fn mana(mana_cost: impl Into<String>) -> Self {
        Self {
            mana_cost: Some(mana_cost.into()),
            tap: None,
            extra: None,
        }
    }

    /// `{N}, {T}` activation.
    pub fn mana_and_tap(mana_cost: impl Into<String>) -> Self {
        Self {
            mana_cost: Some(mana_cost.into()),
            tap: Some(true),
            extra: None,
        }
    }
}

/// Payment mode wrapper (`land_play`, …).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    pub mode: String,
}

/// Catalog-backed additional cost (118.8) — id under `cast-modifiers` `additional_cost`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdditionalCost {
    pub id: String,
    #[serde(default = "default_optional_true")]
    pub optional: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<AdditionalValue>,
}

fn default_optional_true() -> bool {
    true
}

/// Valued parameter for an additional cost (teamwork power, kicker mana, …).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum AdditionalValue {
    Power { n: i64 },
    Mana { cost: String },
}

impl AdditionalCost {
    /// Teamwork N (tap creatures with total power N or more).
    pub fn teamwork(power: i64) -> Self {
        Self {
            id: "teamwork".into(),
            optional: true,
            value: Some(AdditionalValue::Power { n: power }),
        }
    }
}

/// Conditional mana-cost reduction on the cast play line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CostReduction {
    pub amount: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
}

/// Patch applied by a pattern onto play-line costs (not an ability node).
#[derive(Debug, Clone, PartialEq)]
pub struct CostPatch {
    pub additional: Option<AdditionalCost>,
    pub cost_reduction: Option<CostReduction>,
}

impl CostPatch {
    /// Teamwork / similar additional-cost patch.
    pub fn additional(additional: AdditionalCost) -> Self {
        Self {
            additional: Some(additional),
            cost_reduction: None,
        }
    }

    /// `This spell costs {N} less…` reduction patch.
    pub fn reduction(cost_reduction: CostReduction) -> Self {
        Self {
            additional: None,
            cost_reduction: Some(cost_reduction),
        }
    }
}
