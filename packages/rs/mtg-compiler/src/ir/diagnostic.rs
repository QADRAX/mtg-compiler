//! Compile diagnostics attached to a GameLine.

use serde::{Deserialize, Serialize};

/// Structured compile gap / warning (schema `diagnostics`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    pub code: String,
    pub severity: String,
    pub oracle_key: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

impl Diagnostic {
    /// Builds a warning for an unmatched oracle paragraph stored as `raw_clause`.
    pub fn unmatched_paragraph(oracle_key: &str, path: &str, paragraph: &str) -> Self {
        Self {
            code: "parse.unmatched_paragraph".into(),
            severity: "warning".into(),
            oracle_key: oracle_key.into(),
            message: "Paragraph stored as raw_clause".into(),
            path: Some(path.into()),
            snippet: Some(paragraph.chars().take(80).collect()),
        }
    }
}
