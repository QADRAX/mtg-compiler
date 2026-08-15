//! Card harness meta convention (`fixtures/cards/<slug>/meta.json`).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HarnessMeta {
    pub id: String,
    #[serde(default)]
    pub harness_for: Vec<String>,
    #[serde(default)]
    pub patterns: Vec<String>,
    #[serde(default)]
    pub scryfall_id: Option<String>,
    #[serde(default)]
    pub scryfall_uri: Option<String>,
    #[serde(default)]
    pub cr_refs: Vec<String>,
    #[serde(default)]
    pub notes: Option<String>,
    /// `strict` | `partial` | `pending`
    #[serde(default = "default_round_trip")]
    pub round_trip: String,
    /// When true, CI golden runner asserts compile(oracle) == game-line.json
    #[serde(default)]
    pub compile_golden: bool,
    /// Scryfall set code when under `fixtures/cards/sets/<code>/`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_code: Option<String>,
    #[serde(default)]
    pub expected_coverage: Option<serde_json::Value>,
}

fn default_round_trip() -> String {
    "pending".into()
}
