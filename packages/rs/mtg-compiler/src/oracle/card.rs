//! Oracle-normalized card input (Scryfall → CardOracle).

use serde::{Deserialize, Serialize};

/// One face of a multiface card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardFace {
    pub name: String,
    #[serde(default)]
    pub mana_cost: Option<String>,
    #[serde(default)]
    pub type_line: Option<String>,
    #[serde(default)]
    pub oracle_text: Option<String>,
    #[serde(default)]
    pub colors: Option<Vec<String>>,
    #[serde(default)]
    pub power: Option<String>,
    #[serde(default)]
    pub toughness: Option<String>,
    #[serde(default)]
    pub loyalty: Option<String>,
    #[serde(default)]
    pub defense: Option<String>,
    #[serde(default)]
    pub keywords: Vec<String>,
}

/// Oracle-normalized card input (unknown fields ignored by serde default).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardOracle {
    pub oracle_key: String,
    pub name: String,
    #[serde(default)]
    pub mana_cost: Option<String>,
    #[serde(default)]
    pub cmc: Option<f64>,
    #[serde(default)]
    pub type_line: Option<String>,
    #[serde(default)]
    pub oracle_text: Option<String>,
    #[serde(default)]
    pub colors: Option<Vec<String>>,
    #[serde(default)]
    pub color_identity: Vec<String>,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub power: Option<String>,
    #[serde(default)]
    pub toughness: Option<String>,
    #[serde(default)]
    pub loyalty: Option<String>,
    #[serde(default)]
    pub defense: Option<String>,
    pub layout: String,
    #[serde(default)]
    pub faces: Option<Vec<CardFace>>,
}

impl CardOracle {
    /// Builds a single-face oracle view from a `CardFace` (for DFC compile).
    pub fn from_face(root: &CardOracle, face: &CardFace) -> CardOracle {
        CardOracle {
            oracle_key: face.name.clone(),
            name: face.name.clone(),
            mana_cost: face.mana_cost.clone(),
            cmc: root.cmc,
            type_line: face.type_line.clone(),
            oracle_text: face.oracle_text.clone(),
            colors: face.colors.clone().or_else(|| root.colors.clone()),
            color_identity: root.color_identity.clone(),
            keywords: face.keywords.clone(),
            power: face.power.clone(),
            toughness: face.toughness.clone(),
            loyalty: face.loyalty.clone(),
            defense: face.defense.clone(),
            layout: root.layout.clone(),
            faces: None,
        }
    }
}
