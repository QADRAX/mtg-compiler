//! Ability nodes on permanents / spells (CR 113).

use serde::{Deserialize, Serialize};

use crate::ir::activation::ActivationInstructions;
use crate::ir::condition::Condition;
use crate::ir::costs::{CostCombo, CostReduction};
use crate::ir::effect::Effect;
use crate::ir::filter::{ObjectFilter, ObjectRef};
use crate::ir::modal_choose::ModalChoose;
use crate::ir::replacement::{ReplacementChoice, ReplacementEvent};
use crate::ir::resolution::ResolutionKind;
use crate::ir::trigger_pred::TriggerPred;

fn resolution_uses_stack(resolution: &ResolutionKind) -> bool {
    matches!(resolution, ResolutionKind::UsesStack)
}

fn static_continuous() -> ResolutionKind {
    ResolutionKind::StaticContinuous
}

fn resolution_static_continuous(resolution: &ResolutionKind) -> bool {
    matches!(resolution, ResolutionKind::StaticContinuous)
}

/// Modal choose block on a spell ability.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Modal {
    pub choose: ModalChoose,
    pub modes: Vec<Mode>,
}

/// One modal bullet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mode {
    pub kind: ModeKind,
    /// Ability word on the bullet (`Technopathy — …`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub effects: Vec<Effect>,
}

/// Wire `kind: "mode"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModeKind {
    Mode,
}

impl Default for ModeKind {
    fn default() -> Self {
        Self::Mode
    }
}

impl Mode {
    /// Wraps effects under a `mode` object.
    pub fn with_effects(effects: Vec<Effect>) -> Self {
        Self {
            kind: ModeKind::Mode,
            name: None,
            effects,
        }
    }

    /// Mode with an ability-word name prefix.
    pub fn named(name: impl Into<String>, effects: Vec<Effect>) -> Self {
        Self {
            kind: ModeKind::Mode,
            name: Some(name.into()),
            effects,
        }
    }
}

/// Activation limits (power-up once, …).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AbilityLimits {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub once: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_up: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub once_per_turn: Option<bool>,
}

/// Ability-level restriction (508 attack requirement, 603 once-per-turn, …).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Restriction {
    MustAttack,
    OncePerTurn,
    /// Printed as `Do this only once each turn.` (not the triggered-ability template).
    DoThisOnlyOncePerTurn,
}

/// Typed ability kinds used by harness patterns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Ability {
    /// Untyped material — empty; English lives only in diagnostics.
    Unknown,
    KeywordAbility {
        keyword: String,
    },
    /// One printed keyword line with one or more slugs (`Flying` / `Flying, vigilance`).
    KeywordAbilities {
        keywords: Vec<String>,
    },
    SpellAbility {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        effects: Option<Vec<Effect>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        modal: Option<Modal>,
        #[serde(default, skip_serializing_if = "resolution_uses_stack")]
        resolution: ResolutionKind,
    },
    ActivatedAbility {
        /// Ability word (`Title — …`), when present.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        costs: Option<CostCombo>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        effects: Option<Vec<Effect>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tags: Option<Vec<String>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limits: Option<AbilityLimits>,
        /// CR 602.1b activation instructions (`Activate only…`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        activation: Option<ActivationInstructions>,
        /// `This ability costs {N} less to activate if …` (Raft Security Officer).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        activate_reduction: Option<CostReduction>,
        #[serde(default, skip_serializing_if = "resolution_uses_stack")]
        resolution: ResolutionKind,
    },
    TriggeredAbility {
        /// Ability word (`Avian Telepathy — …`), when present.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        when: Option<TriggerPred>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        condition: Option<Condition>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        restrictions: Vec<Restriction>,
        effects: Vec<Effect>,
        /// Modal choose attached to a triggered ability (`When …, choose one —`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        modal: Option<Modal>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limits: Option<AbilityLimits>,
        #[serde(default, skip_serializing_if = "resolution_uses_stack")]
        resolution: ResolutionKind,
    },
    StaticAbility {
        /// Ability word (`Title — …`), when present.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layer: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        condition: Option<Condition>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        restrictions: Vec<Restriction>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        effects: Vec<Effect>,
        #[serde(
            default = "static_continuous",
            skip_serializing_if = "resolution_static_continuous"
        )]
        resolution: ResolutionKind,
    },
    ReplacementEffect {
        when: ReplacementEvent,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        choices: Vec<ReplacementChoice>,
        effects: Vec<Effect>,
        #[serde(
            default = "static_continuous",
            skip_serializing_if = "resolution_static_continuous"
        )]
        resolution: ResolutionKind,
    },
    SagaChapter {
        chapter: i64,
        effects: Vec<Effect>,
    },
}

impl Ability {
    /// Keyword ability with normalized underscore slug.
    pub fn keyword(keyword: impl Into<String>) -> Self {
        Self::KeywordAbility {
            keyword: keyword.into(),
        }
    }

    /// Triggered ability with a typed predicate and no extra slots.
    pub fn triggered(when: TriggerPred, effects: Vec<Effect>) -> Self {
        Self::TriggeredAbility {
            name: None,
            when: Some(when),
            condition: None,
            restrictions: vec![],
            effects,
            modal: None,
            limits: None,
            resolution: ResolutionKind::UsesStack,
        }
    }

    pub fn enters_tapped_replacement() -> Self {
        Self::ReplacementEffect {
            when: ReplacementEvent::enters_source(),
            choices: vec![],
            effects: vec![Effect::EntersTapped],
            resolution: ResolutionKind::StaticContinuous,
        }
    }

    pub fn enters_with_counters_replacement(
        counter: impl Into<String>,
        on: ObjectRef,
        n: i64,
    ) -> Self {
        Self::ReplacementEffect {
            when: ReplacementEvent::enters_source(),
            choices: vec![],
            effects: vec![Effect::put_n_counters(counter, on, n)],
            resolution: ResolutionKind::StaticContinuous,
        }
    }

    pub fn would_put_counters_replacement(on: ObjectFilter, bonus_per_kind: i64) -> Self {
        Self::ReplacementEffect {
            when: ReplacementEvent::WouldPutCounters { on },
            choices: vec![],
            effects: vec![Effect::ModifyPutCounters { bonus_per_kind }],
            resolution: ResolutionKind::StaticContinuous,
        }
    }

    /// Untyped paragraph escape hatch (no English on the graph).
    pub fn raw_clause(_text: impl Into<String>) -> Self {
        Self::Unknown
    }

    /// Coverage character contribution for this ability.
    pub fn coverage_chars(&self) -> (i64, i64) {
        match self {
            Self::Unknown => (0, 8),
            _ => (8, 0),
        }
    }
}

/// Sums typed/raw coverage across abilities.
pub fn coverage_chars(abilities: &[Ability]) -> (i64, i64) {
    let mut typed = 0i64;
    let mut raw = 0i64;
    for a in abilities {
        let (t, r) = a.coverage_chars();
        typed += t;
        raw += r;
    }
    (typed, raw)
}

#[cfg(test)]
#[path = "../../tests_unit/ir/ability_name.rs"]
mod ability_name_tests;

#[cfg(test)]
#[path = "../../tests_unit/ir/ability_resolution.rs"]
mod ability_resolution_tests;
