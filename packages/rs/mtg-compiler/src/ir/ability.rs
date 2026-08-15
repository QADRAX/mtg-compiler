//! Ability nodes on permanents / spells (CR 113).

use serde::{Deserialize, Serialize};

use crate::ir::condition::Condition;
use crate::ir::costs::ActivationCosts;
use crate::ir::effect::Effect;
use crate::ir::filter::ObjectFilter;

/// Modal choose block on a spell ability.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Modal {
    pub choose: String,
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

/// CR 603.2 trigger event (never a 6-word slug).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TriggerEvent {
    pub event: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<ObjectFilter>,
    /// Target of a cast spell (`… that targets …`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_filter: Option<ObjectFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Counter kind for `put_counter` (e.g. `"+1/+1"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counter: Option<String>,
}

impl TriggerEvent {
    /// Named event with no player/filter (`etb`, `landfall`, …).
    pub fn named(event: impl Into<String>) -> Self {
        Self {
            event: event.into(),
            player: None,
            filter: None,
            target_filter: None,
            text: None,
            counter: None,
        }
    }

    /// Parametric board/spell event with typed subject filter.
    pub fn filtered(event: impl Into<String>, filter: ObjectFilter) -> Self {
        Self {
            event: event.into(),
            player: None,
            filter: Some(filter),
            target_filter: None,
            text: None,
            counter: None,
        }
    }

    /// `Whenever you cast [a SPELL] that targets TARGET`.
    pub fn cast_spell_targeting(
        spell: Option<ObjectFilter>,
        target: ObjectFilter,
    ) -> Self {
        Self {
            event: "cast_spell".into(),
            player: None,
            filter: spell,
            target_filter: Some(target),
            text: None,
            counter: None,
        }
    }

    /// `Whenever you put a COUNTER counter on …`.
    pub fn put_counter(counter: impl Into<String>, filter: ObjectFilter) -> Self {
        Self {
            event: "put_counter".into(),
            player: None,
            filter: Some(filter),
            target_filter: None,
            text: None,
            counter: Some(counter.into()),
        }
    }

    /// `At the beginning of combat on your turn`.
    pub fn begin_combat_you() -> Self {
        Self {
            event: "begin_combat".into(),
            player: Some("you".into()),
            filter: None,
            target_filter: None,
            text: None,
            counter: None,
        }
    }

    /// Unrecognized when/whenever/at chunk.
    pub fn raw(text: impl Into<String>) -> Self {
        Self {
            event: "raw".into(),
            player: None,
            filter: None,
            target_filter: None,
            text: Some(text.into()),
            counter: None,
        }
    }
}

/// Typed ability kinds used by harness patterns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Ability {
    KeywordAbility {
        keyword: String,
    },
    /// One printed keyword line with one or more slugs (`Flying` / `Flying, vigilance`).
    KeywordAbilities {
        keywords: Vec<String>,
    },
    /// Exact keyword line from oracle (`Flying`, `Reach, trample`, …) for round-trip.
    KeywordLine {
        text: String,
    },
    SpellAbility {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        effects: Option<Vec<Effect>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        modal: Option<Modal>,
        /// Original oracle paragraph (recoverable text for honest decompile).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        oracle_paragraph: Option<String>,
    },
    ActivatedAbility {
        /// Ability word (`Title — …`), when present.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        costs: Option<ActivationCosts>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        effects: Option<Vec<Effect>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tags: Option<Vec<String>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limits: Option<AbilityLimits>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        oracle_snippet: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        timing: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        oracle_paragraph: Option<String>,
    },
    TriggeredAbility {
        /// Ability word (`Avian Telepathy — …`), when present.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        when: Option<TriggerEvent>,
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        oracle_paragraph: Option<String>,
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        oracle_paragraph: Option<String>,
    },
    ReplacementEffect {
        when: String,
        effects: Vec<Effect>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        oracle_paragraph: Option<String>,
    },
    SagaChapter {
        chapter: i64,
        effects: Vec<Effect>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        oracle_paragraph: Option<String>,
    },
    RawClause {
        text: String,
    },
}

impl Ability {
    /// Keyword ability with normalized underscore slug.
    pub fn keyword(keyword: impl Into<String>) -> Self {
        Self::KeywordAbility {
            keyword: keyword.into(),
        }
    }

    /// Triggered ability with a typed event and no extra slots.
    pub fn triggered(when: TriggerEvent, effects: Vec<Effect>) -> Self {
        Self::TriggeredAbility {
            name: None,
            when: Some(when),
            condition: None,
            restrictions: vec![],
            effects,
            modal: None,
            limits: None,
            oracle_paragraph: None,
        }
    }

    /// Unmatched paragraph escape hatch.
    pub fn raw_clause(text: impl Into<String>) -> Self {
        Self::RawClause { text: text.into() }
    }

    /// Attaches recoverable oracle paragraph text for decompile.
    pub fn with_oracle_paragraph(mut self, paragraph: impl Into<String>) -> Self {
        let p = paragraph.into();
        match &mut self {
            Self::SpellAbility {
                oracle_paragraph, ..
            }
            | Self::ActivatedAbility {
                oracle_paragraph, ..
            }
            | Self::TriggeredAbility {
                oracle_paragraph, ..
            }
            | Self::StaticAbility {
                oracle_paragraph, ..
            }
            | Self::ReplacementEffect {
                oracle_paragraph, ..
            }
            | Self::SagaChapter {
                oracle_paragraph, ..
            } => {
                *oracle_paragraph = Some(p);
            }
            Self::RawClause { text } => {
                *text = p;
            }
            Self::KeywordLine { text } => {
                *text = p;
            }
            Self::KeywordAbility { .. } | Self::KeywordAbilities { .. } => {}
        }
        self
    }

    /// Recoverable paragraph text when present.
    pub fn oracle_paragraph(&self) -> Option<&str> {
        match self {
            Self::SpellAbility {
                oracle_paragraph, ..
            }
            | Self::TriggeredAbility {
                oracle_paragraph, ..
            }
            | Self::StaticAbility {
                oracle_paragraph, ..
            }
            | Self::ReplacementEffect {
                oracle_paragraph, ..
            }
            | Self::SagaChapter {
                oracle_paragraph, ..
            } => oracle_paragraph.as_deref(),
            Self::ActivatedAbility {
                oracle_paragraph,
                oracle_snippet,
                ..
            } => oracle_paragraph
                .as_deref()
                .or(oracle_snippet.as_deref()),
            Self::RawClause { text } | Self::KeywordLine { text } => Some(text.as_str()),
            Self::KeywordAbility { .. } | Self::KeywordAbilities { .. } => None,
        }
    }

    /// Coverage character contribution for this ability.
    pub fn coverage_chars(&self) -> (i64, i64) {
        match self {
            Self::RawClause { text } => (0, text.len() as i64),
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
