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
    /// Builds a warning for an unmatched oracle paragraph stored as `Unknown`.
    pub fn unmatched_paragraph(oracle_key: &str, path: &str, paragraph: &str) -> Self {
        Self {
            code: "parse.unmatched_paragraph".into(),
            severity: "warning".into(),
            oracle_key: oracle_key.into(),
            message: "Paragraph stored as unknown ability".into(),
            path: Some(path.into()),
            snippet: Some(paragraph.chars().take(80).collect()),
        }
    }

    /// Kind tagged but payload not typed (`create_token` without blueprint, etc.).
    pub fn opaque_effect(oracle_key: &str, path: &str, snippet: &str) -> Self {
        Self {
            code: "parse.opaque_effect".into(),
            severity: "warning".into(),
            oracle_key: oracle_key.into(),
            message: "Effect kind tagged but payload not typed".into(),
            path: Some(path.into()),
            snippet: Some(snippet.chars().take(80).collect()),
        }
    }

    /// Untyped effect — English only in the diagnostic snippet.
    pub fn unknown_effect(oracle_key: &str, path: &str, snippet: &str) -> Self {
        Self {
            code: "parse.unknown_effect".into(),
            severity: "warning".into(),
            oracle_key: oracle_key.into(),
            message: "Effect stored as unknown".into(),
            path: Some(path.into()),
            snippet: Some(snippet.chars().take(80).collect()),
        }
    }

    /// Untyped ability — English only in the diagnostic snippet.
    pub fn unknown_ability(oracle_key: &str, path: &str, snippet: &str) -> Self {
        Self {
            code: "parse.unknown_ability".into(),
            severity: "warning".into(),
            oracle_key: oracle_key.into(),
            message: "Ability stored as unknown".into(),
            path: Some(path.into()),
            snippet: Some(snippet.chars().take(80).collect()),
        }
    }

    /// `GrantKeyword` id not present in `keywords-702` catalog.
    pub fn unknown_keyword(oracle_key: &str, path: &str, keyword: &str) -> Self {
        Self {
            code: "lexicon.unknown_keyword".into(),
            severity: "warning".into(),
            oracle_key: oracle_key.into(),
            message: "GrantKeyword id not in keywords-702 catalog".into(),
            path: Some(path.into()),
            snippet: Some(keyword.chars().take(80).collect()),
        }
    }

    /// Masculine and feminine source pronouns on the same face.
    pub fn gender_conflict(oracle_key: &str, path: &str, snippet: &str) -> Self {
        Self {
            code: "parse.gender_conflict".into(),
            severity: "warning".into(),
            oracle_key: oracle_key.into(),
            message: "Conflicting source gender pronouns".into(),
            path: Some(path.into()),
            snippet: Some(snippet.chars().take(80).collect()),
        }
    }
}
