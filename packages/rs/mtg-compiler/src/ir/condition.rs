//! Compositional conditions (intervening-if, AsLongAs, Activate only if …).

use serde::{Deserialize, Serialize};

use crate::ir::filter::{ObjectFilter, ObjectMatch, ObjectRef};
use crate::ir::trigger_pred::PlayerSubject;

/// Predicate tree attached to static / activated / duration slots.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Condition {
    Atom { pred: CondPred },
    Or { parts: Vec<Condition> },
    And { parts: Vec<Condition> },
    Unknown,
}

/// Atomic condition predicates (no typographic shortcuts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum CondPred {
    EnteredThisTurn { who: ObjectRef },
    Controls { filter: ObjectFilter },
    HasCounter { counter: String, on: ObjectRef },
    OnBattlefield { who: ObjectRef },
    LeavesBattlefield { who: ObjectRef },
    HasCastThisTurn {
        who: PlayerSubject,
        #[serde(default, skip_serializing_if = "ObjectFilter::is_empty_match")]
        spell: ObjectFilter,
    },
    DidPrecedingMay,
    /// Activation-cost reduction when the chosen target matches (`it targets …`).
    Targets { filter: ObjectMatch },
    Unknown,
}

impl Condition {
    /// Wrap a single predicate.
    pub fn atom(pred: CondPred) -> Self {
        Self::Atom { pred }
    }

    /// Disjunction of conditions.
    pub fn or(parts: Vec<Condition>) -> Self {
        Self::Or { parts }
    }

    /// Conjunction of conditions.
    pub fn and(parts: Vec<Condition>) -> Self {
        Self::And { parts }
    }

    /// `LeavesBattlefield { This }` (Aura vs enchantment noun from characteristics).
    pub fn leaves_battlefield_this() -> Self {
        Self::atom(CondPred::LeavesBattlefield {
            who: ObjectRef::Source,
        })
    }

    /// `HasCastThisTurn { Opponent, any spell }`.
    pub fn opponent_has_cast_spell_this_turn() -> Self {
        Self::atom(CondPred::HasCastThisTurn {
            who: PlayerSubject::Opponent,
            spell: ObjectFilter::default(),
        })
    }

    /// True if this tree contains [`Condition::Unknown`] or [`CondPred::Unknown`].
    pub fn has_unknown(&self) -> bool {
        match self {
            Self::Unknown => true,
            Self::Atom { pred } => matches!(pred, CondPred::Unknown),
            Self::Or { parts } | Self::And { parts } => parts.iter().any(|p| p.has_unknown()),
        }
    }
}

#[cfg(test)]
#[path = "../../tests_unit/ir/condition.rs"]
mod tests;
