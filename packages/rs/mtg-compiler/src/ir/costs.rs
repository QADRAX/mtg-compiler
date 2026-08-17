//! Cost model (CR 118 / 202) — typed subset used by harnesses.

use serde::{Deserialize, Serialize};

use crate::ir::filter::ObjectFilter;
use crate::ir::serde_util::option_null;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum CostAtom {
    Mana { cost: String },
    Tap,
    Sacrifice { filter: ObjectFilter },
    Discard { filter: ObjectFilter },
    PayLife { amount: i64 },
    Exile { filter: ObjectFilter },
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum CostCombo {
    Atom { atom: CostAtom },
    All { parts: Vec<CostCombo> },
    Or { parts: Vec<CostCombo> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionAtom(pub CostAtom);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionCombo(pub CostCombo);

impl CostCombo {
    pub fn atom(atom: CostAtom) -> Self {
        Self::Atom { atom }
    }
    pub fn mana(cost: impl Into<String>) -> Self {
        Self::atom(CostAtom::Mana { cost: cost.into() })
    }
    pub fn tap() -> Self {
        Self::atom(CostAtom::Tap)
    }
    pub fn mana_and_tap(cost: impl Into<String>) -> Self {
        Self::all(vec![Self::mana(cost), Self::tap()])
    }
    pub fn all(parts: Vec<CostCombo>) -> Self {
        match parts.len() {
            0 => Self::atom(CostAtom::Unknown),
            1 => parts.into_iter().next().unwrap(),
            _ => Self::All { parts },
        }
    }
    pub fn or(parts: Vec<CostCombo>) -> Self {
        match parts.len() {
            0 => Self::atom(CostAtom::Unknown),
            1 => parts.into_iter().next().unwrap(),
            _ => Self::Or { parts },
        }
    }

    /// True when any atom in the tree is [`CostAtom::Unknown`].
    pub fn has_unknown(&self) -> bool {
        match self {
            Self::Atom { atom } => matches!(atom, CostAtom::Unknown),
            Self::All { parts } | Self::Or { parts } => parts.iter().any(Self::has_unknown),
        }
    }
}

/// Formal costs on a play line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Costs {
    #[serde(default, serialize_with = "option_null")]
    pub mana_cost: Option<String>,
    #[serde(default)]
    pub mana_value: f64,
    #[serde(default, skip_serializing_if = "payment_is_mana")]
    pub payment: Payment,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub additional: Vec<AdditionalCost>,
    /// Freeform additional cost (118.8), e.g. discard-or-pay. Not catalog `AdditionalCost`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional_combo: Option<CostCombo>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub payment_methods: Vec<PaymentMethod>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reductions: Vec<CostReduction>,
}

fn payment_is_mana(p: &Payment) -> bool {
    matches!(p, Payment::Mana)
}

impl Costs {
    /// Mana cost + MV from the card; optional payment methods (convoke/delve).
    pub fn from_card(
        mana_cost: Option<String>,
        mana_value: f64,
        payment_methods: Vec<PaymentMethod>,
    ) -> Self {
        Self {
            mana_cost,
            mana_value,
            payment: Payment::Mana,
            payment_methods,
            additional: vec![],
            additional_combo: None,
            reductions: vec![],
        }
    }

    /// Land-play payment (CR 305) — null mana cost + land play.
    pub fn land_play(mana_value: f64) -> Self {
        Self {
            mana_cost: None,
            mana_value,
            payment: Payment::LandPlay,
            payment_methods: vec![],
            additional: vec![],
            additional_combo: None,
            reductions: vec![],
        }
    }

    /// Merges an additional-cost patch (e.g. teamwork) into this costs object.
    pub fn with_additional(mut self, additional: AdditionalCost) -> Self {
        self.additional.push(additional);
        self
    }

    /// Merges a freeform additional-cost combo (discard-or-pay, …).
    pub fn with_additional_combo(mut self, additional_combo: CostCombo) -> Self {
        self.additional_combo = Some(additional_combo);
        self
    }

    /// Merges a cost-reduction patch into this costs object.
    pub fn with_cost_reduction(mut self, cost_reduction: CostReduction) -> Self {
        self.reductions.push(cost_reduction);
        self
    }
}

/// How this play line is paid (CR 118 / 305).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Payment {
    #[default]
    Mana,
    LandPlay,
    Free,
}

/// Keyword payment methods (118) — not alternative costs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PaymentMethod {
    Convoke,
    Delve,
    Affinity,
    Improvise,
    Assist,
    Unknown,
}

impl PaymentMethod {
    /// Map a Scryfall / lexicon slug to a typed method.
    pub fn from_slug(slug: &str) -> Self {
        match slug.to_ascii_lowercase().as_str() {
            "convoke" => Self::Convoke,
            "delve" => Self::Delve,
            "affinity" => Self::Affinity,
            "improvise" => Self::Improvise,
            "assist" => Self::Assist,
            _ => Self::Unknown,
        }
    }

    /// Lexicon slug for emit / display.
    pub fn slug(&self) -> &'static str {
        match self {
            Self::Convoke => "convoke",
            Self::Delve => "delve",
            Self::Affinity => "affinity",
            Self::Improvise => "improvise",
            Self::Assist => "assist",
            Self::Unknown => "unknown",
        }
    }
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
    pub condition: Option<crate::ir::Condition>,
}

/// Patch applied by a pattern onto play-line costs (not an ability node).
#[derive(Debug, Clone, PartialEq)]
pub struct CostPatch {
    pub additional: Option<AdditionalCost>,
    pub additional_combo: Option<CostCombo>,
    pub cost_reduction: Option<CostReduction>,
}

impl CostPatch {
    /// Teamwork / similar additional-cost patch.
    pub fn additional(additional: AdditionalCost) -> Self {
        Self {
            additional: Some(additional),
            additional_combo: None,
            cost_reduction: None,
        }
    }

    /// Freeform additional cost (`discard a card or pay {M}`).
    pub fn additional_combo(additional_combo: CostCombo) -> Self {
        Self {
            additional: None,
            additional_combo: Some(additional_combo),
            cost_reduction: None,
        }
    }

    /// `This spell costs {N} less…` reduction patch.
    pub fn reduction(cost_reduction: CostReduction) -> Self {
        Self {
            additional: None,
            additional_combo: None,
            cost_reduction: Some(cost_reduction),
        }
    }
}

#[cfg(test)]
#[path = "../../tests_unit/ir/costs.rs"]
mod tests;
