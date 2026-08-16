//! Use lines — intrinsic uses that are not the primary cast/play spine.

use serde::{Deserialize, Serialize};

use crate::ir::{CostCombo, Zone};

/// Rules mechanism that grants an intrinsic alternate use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UseMechanism {
    Flashback,
    BasicLandcycling,
    Unknown,
}

/// Flashback, cycling, and similar non-cast play uses (harness convention).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum UseLine {
    CastAlt {
        mechanism: UseMechanism,
        cost: CostCombo,
        from: Zone,
    },
    ActivateInHand {
        mechanism: UseMechanism,
        cost: CostCombo,
        from: Zone,
    },
}

impl UseLine {
    /// Flashback from graveyard (CR 702.34).
    pub fn flashback(cost: CostCombo) -> Self {
        Self::CastAlt {
            mechanism: UseMechanism::Flashback,
            cost,
            from: Zone::Graveyard,
        }
    }

    /// Basic landcycling / typecycling from hand (CR 702.29).
    pub fn basic_landcycling(cost: CostCombo) -> Self {
        Self::ActivateInHand {
            mechanism: UseMechanism::BasicLandcycling,
            cost,
            from: Zone::Hand,
        }
    }
}

#[cfg(test)]
#[path = "../../tests_unit/ir/use_line.rs"]
mod tests;
