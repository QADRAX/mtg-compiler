//! Variable `X` definitions (CR 107).

use serde::{Deserialize, Serialize};

use crate::ir::{Count, ObjectFilter, ObjectRef};

/// Which characteristic `X` is defined from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacteristicKey {
    Power,
    Toughness,
    ManaValue,
}

/// How `X` is defined for pumps / costs / quantities.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum XDef {
    Characteristic {
        of: ObjectRef,
        which: CharacteristicKey,
    },
    Count {
        count: Count,
    },
    /// `the greatest mana value among artifacts you control`.
    GreatestAmong {
        among: ObjectFilter,
        which: CharacteristicKey,
    },
}
