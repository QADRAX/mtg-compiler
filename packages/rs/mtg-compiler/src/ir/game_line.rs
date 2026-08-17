//! Root GameLine document and compile result.

use serde::{Deserialize, Serialize};

use crate::ir::coverage::Coverage;
use crate::ir::diagnostic::Diagnostic;
use crate::ir::play_line::PlayLine;
use crate::ir::use_line::UseLine;

/// Canonical gameplay tree for one card (play-line-centric).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameLine {
    pub ir_version: String,
    pub oracle_key: String,
    /// Printed card name (DFC: `Face A // Face B`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub layout: String,
    /// Root type line (DFC joined with ` // `).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_line: Option<String>,
    /// Scryfall color identity (card-level; required for full oracle round-trip).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub color_identity: Vec<String>,
    /// Scryfall keywords array (card-level; reconstructable metadata, not a full oracle dump).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    pub play_lines: Vec<PlayLine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub use_lines: Option<Vec<UseLine>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagnostics: Option<Vec<Diagnostic>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coverage: Option<Coverage>,
}

/// API wrapper returned by `compile`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompileResult {
    pub graph: GameLine,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagnostics: Vec<Diagnostic>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coverage: Option<Coverage>,
}

/// Current IR version string (must match schema const).
pub const IR_VERSION: &str = "0.12.0";
