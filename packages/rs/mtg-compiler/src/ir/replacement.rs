//! Replacement events and 614.12 choice slots (CR 614).

use serde::{Deserialize, Serialize};

use crate::ir::filter::ObjectFilter;
use crate::ir::trigger_pred::EventSubject;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum ReplacementEvent {
    EntersBattlefield { who: EventSubject },
    /// `If you would put … counters on …` (Doc Samson).
    WouldPutCounters { on: ObjectFilter },
    Unknown,
}

impl ReplacementEvent {
    pub fn enters_source() -> Self {
        Self::EntersBattlefield {
            who: EventSubject::source(),
        }
    }

    pub fn has_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum ReplacementChoice {
    Color,
    CreatureType { type_name: String },
    Unknown,
}

#[cfg(test)]
#[path = "../../tests_unit/ir/replacement.rs"]
mod tests;
