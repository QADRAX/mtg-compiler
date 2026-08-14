//! Stable string-like enums used across the IR.

use serde::{Deserialize, Serialize};

/// Spell speed for cast play lines (CR 117 timing).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Speed {
    Instant,
    Sorcery,
}
