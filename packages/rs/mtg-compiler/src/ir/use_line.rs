//! Use lines — intrinsic uses that are not the primary cast/play spine.

use serde::{Deserialize, Serialize};

/// Flashback, cycling, and similar non-cast play uses (harness convention).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum UseLine {
    CastAlt {
        mechanism: String,
        cost: String,
        from: String,
    },
    ActivateInHand {
        mechanism: String,
        cost: String,
        from: String,
    },
}

impl UseLine {
    /// Flashback from graveyard (CR 702.34).
    pub fn flashback(cost: impl Into<String>) -> Self {
        Self::CastAlt {
            mechanism: "flashback".into(),
            cost: cost.into(),
            from: "graveyard".into(),
        }
    }

    /// Basic landcycling / typecycling from hand (CR 702.29).
    pub fn basic_landcycling(cost: impl Into<String>) -> Self {
        Self::ActivateInHand {
            mechanism: "basic_landcycling".into(),
            cost: cost.into(),
            from: "hand".into(),
        }
    }
}
