//! CR 602.1b activation instructions (not part of the effect).

use serde::{Deserialize, Serialize};

use crate::ir::condition::Condition;
use crate::ir::game_time::{StepOrPhase, TurnWhose};
use crate::ir::kinds::Speed;

/// `[Cost]: [Effect.] [Activation instructions (if any).]` — the trailing instructions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivationInstructions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timing: Option<ActivationTiming>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_if: Option<Condition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frequency: Option<Frequency>,
}

impl ActivationInstructions {
    /// True if any arm is unknown / contains unknown.
    pub fn has_unknown(&self) -> bool {
        matches!(self.timing, Some(ActivationTiming::Unknown))
            || self.only_if.as_ref().is_some_and(|c| c.has_unknown())
            || self.frequency.as_ref().is_some_and(|f| f.has_unknown())
    }
}

/// When the ability may be activated (602.5d–e / “during …”).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum ActivationTiming {
    AsSpeed { speed: Speed },
    During { step: StepOrPhase, whose: TurnWhose },
    Unknown,
}

/// How often the ability may be activated (composable).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Frequency {
    AtMost { n: u32, per: FreqWindow },
    And { parts: Vec<Frequency> },
    Unknown,
}

impl Frequency {
    /// `Activate only once each turn.`
    pub fn once_each_turn() -> Self {
        Self::AtMost {
            n: 1,
            per: FreqWindow::Each {
                step: StepOrPhase::Turn,
                whose: TurnWhose::Active,
            },
        }
    }

    /// True if this frequency tree contains [`Frequency::Unknown`] / unknown window.
    pub fn has_unknown(&self) -> bool {
        match self {
            Self::Unknown => true,
            Self::AtMost { per, .. } => per.has_unknown(),
            Self::And { parts } => parts.iter().any(|p| p.has_unknown()),
        }
    }
}

/// Window that resets an activation count.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum FreqWindow {
    Each { step: StepOrPhase, whose: TurnWhose },
    Game,
    ObjectLifetime,
    Unknown,
}

impl FreqWindow {
    /// True if the window is unknown.
    pub fn has_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
            || matches!(
                self,
                Self::Each {
                    step: StepOrPhase::Unknown,
                    ..
                }
            )
    }
}

#[cfg(test)]
#[path = "../../tests_unit/ir/activation.rs"]
mod tests;
