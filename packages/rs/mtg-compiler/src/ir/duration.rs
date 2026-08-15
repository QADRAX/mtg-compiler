//! Continuous-effect duration (CR 611.2).

use serde::{Deserialize, Serialize};

use crate::ir::Condition;

/// How long a continuous effect lasts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Duration {
    UntilEndOfTurn,
    UntilYourNextTurn,
    AsLongAs { condition: Condition },
}

impl Duration {
    /// Parse common UEOT / until-your-next-turn phrases.
    pub fn parse_english(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "until end of turn" => Some(Self::UntilEndOfTurn),
            "until your next turn" | "until the end of your next turn" => {
                Some(Self::UntilYourNextTurn)
            }
            _ => None,
        }
    }

    /// English duration fragment (no leading space).
    pub fn emit_english(&self) -> Option<String> {
        match self {
            Self::UntilEndOfTurn => Some("until end of turn".into()),
            Self::UntilYourNextTurn => Some("until the end of your next turn".into()),
            Self::AsLongAs { .. } => None,
        }
    }
}
