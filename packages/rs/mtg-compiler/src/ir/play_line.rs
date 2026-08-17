//! Play-line spine: how the card enters play / resolves.

use serde::{Deserialize, Serialize};

use crate::ir::ability::Ability;
use crate::ir::costs::Costs;
use crate::ir::kinds::Speed;
use crate::ir::object::{AsPermanent, AsSpell, ObjectState};
use crate::ir::resolution::ResolutionKind;
use crate::ir::serde_util::option_null;

fn resolution_uses_stack(resolution: &ResolutionKind) -> bool {
    matches!(resolution, ResolutionKind::UsesStack)
}

fn special_action() -> ResolutionKind {
    ResolutionKind::SpecialAction
}

fn resolution_special_action(resolution: &ResolutionKind) -> bool {
    matches!(resolution, ResolutionKind::SpecialAction)
}

/// One legal way to put this card into the game (CR 601 / 305).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum PlayLine {
    Cast {
        #[serde(default, serialize_with = "option_null")]
        cost: Option<String>,
        costs: Costs,
        speed: Speed,
        from: String,
        #[serde(default, skip_serializing_if = "resolution_uses_stack")]
        resolution: ResolutionKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        face_index: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        as_permanent: Option<AsPermanent>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        as_spell: Option<AsSpell>,
    },
    PlayLand {
        from: String,
        costs: Costs,
        #[serde(
            default = "special_action",
            skip_serializing_if = "resolution_special_action"
        )]
        resolution: ResolutionKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        face_index: Option<usize>,
        as_permanent: AsPermanent,
    },
}

impl PlayLine {
    /// Cast as permanent (creature, artifact, enchantment, …).
    pub fn cast_permanent(
        cost: Option<String>,
        costs: Costs,
        speed: Speed,
        as_permanent: AsPermanent,
        face_index: Option<usize>,
    ) -> Self {
        Self::Cast {
            cost,
            costs,
            speed,
            from: "hand".into(),
            resolution: ResolutionKind::UsesStack,
            face_index,
            as_permanent: Some(as_permanent),
            as_spell: None,
        }
    }

    /// Cast as instant/sorcery.
    pub fn cast_spell(
        cost: Option<String>,
        costs: Costs,
        speed: Speed,
        as_spell: AsSpell,
        face_index: Option<usize>,
    ) -> Self {
        Self::Cast {
            cost,
            costs,
            speed,
            from: "hand".into(),
            resolution: ResolutionKind::UsesStack,
            face_index,
            as_permanent: None,
            as_spell: Some(as_spell),
        }
    }

    /// Play as land (including artifact lands — CR 305.9).
    pub fn play_land(costs: Costs, as_permanent: AsPermanent, face_index: Option<usize>) -> Self {
        Self::PlayLand {
            from: "hand".into(),
            costs,
            resolution: ResolutionKind::SpecialAction,
            face_index,
            as_permanent,
        }
    }

    /// Sets face index for multiface compile.
    pub fn set_face_index(&mut self, idx: usize) {
        match self {
            Self::Cast { face_index, .. } | Self::PlayLand { face_index, .. } => {
                *face_index = Some(idx);
            }
        }
    }

    /// Borrow abilities from the permanent or spell child.
    pub fn ability_slice(&self) -> &[Ability] {
        match self {
            Self::Cast {
                as_permanent: Some(p),
                ..
            } => &p.abilities,
            Self::Cast {
                as_spell: Some(s), ..
            } => &s.abilities,
            Self::PlayLand { as_permanent, .. } => &as_permanent.abilities,
            Self::Cast { .. } => &[],
        }
    }

    /// Formal costs on this play line.
    pub fn costs(&self) -> &Costs {
        match self {
            Self::Cast { costs, .. } | Self::PlayLand { costs, .. } => costs,
        }
    }

    /// Mana cost shorthand for decompile.
    pub fn mana_cost_shorthand(&self) -> Option<&str> {
        match self {
            Self::Cast { cost, costs, .. } => cost.as_deref().or(costs.mana_cost.as_deref()),
            Self::PlayLand { .. } => None,
        }
    }

    /// Object state for decompile.
    pub fn object_state(&self) -> Option<&ObjectState> {
        match self {
            Self::Cast {
                as_permanent: Some(p),
                ..
            } => p.state.as_ref(),
            Self::Cast {
                as_spell: Some(s), ..
            } => Some(&s.state),
            Self::PlayLand { as_permanent, .. } => as_permanent.state.as_ref(),
            Self::Cast { .. } => None,
        }
    }
}

#[cfg(test)]
#[path = "../../tests_unit/ir/resolution.rs"]
mod tests;
