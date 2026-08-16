//! CR 603 trigger predicate: timing × compositional event expression.

use serde::{Deserialize, Serialize};

use crate::ir::filter::{ObjectFilter, ObjectRef, Zone};
use crate::ir::game_time::Instant;

/// Printed “When” / “Whenever” / “At”.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TriggerTiming {
    When,
    Whenever,
    At,
}

/// Player involved in a trigger event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayerSubject {
    You,
    Opponent,
    EachOpponent,
    AnyPlayer,
    Active,
}

/// Who/what the event is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum EventSubject {
    Ref { object: ObjectRef },
    Filter { filter: ObjectFilter },
    Player { player: PlayerSubject },
}

impl EventSubject {
    /// Ability / effect source as event subject.
    pub fn source() -> Self {
        Self::Ref {
            object: ObjectRef::Source,
        }
    }

    pub fn you() -> Self {
        Self::Player {
            player: PlayerSubject::You,
        }
    }

    pub fn filter(f: ObjectFilter) -> Self {
        Self::Filter { filter: f }
    }

    pub fn object(object: ObjectRef) -> Self {
        Self::Ref { object }
    }
}

/// Optional reason a permanent became tapped (wave-1 subset).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TapReason {
    TeamworkCost,
    Unknown,
}

/// Filter for “becomes the target of …”.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum AbilityOrSpellFilter {
    AbilityYouControl,
    Spell,
    Unknown,
}

/// Atomic game event watched by a triggered ability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Event {
    Enters {
        who: EventSubject,
    },
    Leaves {
        who: EventSubject,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zone_to: Option<Zone>,
    },
    Dies {
        who: EventSubject,
    },
    Attacks {
        who: EventSubject,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        alone: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        defending: Option<EventSubject>,
    },
    Blocks {
        who: EventSubject,
    },
    Casts {
        who: PlayerSubject,
        #[serde(default)]
        spell: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        targets: Option<ObjectFilter>,
    },
    Draws {
        who: PlayerSubject,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ordinal: Option<u32>,
    },
    GainsLife {
        who: PlayerSubject,
    },
    Discards {
        who: PlayerSubject,
    },
    DealsDamage {
        who: EventSubject,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        combat: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<EventSubject>,
    },
    IsDealtDamage {
        who: EventSubject,
    },
    BecomesTapped {
        who: EventSubject,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<TapReason>,
    },
    BecomesTarget {
        who: EventSubject,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        of: Option<AbilityOrSpellFilter>,
    },
    PutCounter {
        counter: String,
        on: EventSubject,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        who: Option<PlayerSubject>,
        /// Nth counter of that kind (plan counters, …).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ordinal: Option<u32>,
    },
    ReturnsToHand {
        who: EventSubject,
    },
    BeginningOf {
        at: Instant,
    },
    EndOf {
        at: Instant,
    },
    YouDidPrecedingMay,
    Unknown,
}

impl Event {
    pub fn has_unknown(&self) -> bool {
        match self {
            Self::Unknown => true,
            Self::BeginningOf { at } | Self::EndOf { at } => at.has_unknown(),
            Self::BecomesTapped {
                reason: Some(TapReason::Unknown),
                ..
            } => true,
            Self::BecomesTarget {
                of: Some(AbilityOrSpellFilter::Unknown),
                ..
            } => true,
            _ => false,
        }
    }
}

/// Compositional trigger event expression.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum EventExpr {
    Atom {
        event: Event,
    },
    Or {
        events: Vec<EventExpr>,
    },
    And {
        events: Vec<EventExpr>,
    },
    Unknown,
}

impl EventExpr {
    pub fn atom(event: Event) -> Self {
        Self::Atom { event }
    }

    pub fn has_unknown(&self) -> bool {
        match self {
            Self::Unknown => true,
            Self::Atom { event } => event.has_unknown(),
            Self::Or { events } | Self::And { events } => events.iter().any(|e| e.has_unknown()),
        }
    }
}

/// Full CR 603.2 trigger “when” clause.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TriggerPred {
    pub timing: TriggerTiming,
    pub event: EventExpr,
}

impl TriggerPred {
    pub fn when(event: Event) -> Self {
        Self {
            timing: TriggerTiming::When,
            event: EventExpr::atom(event),
        }
    }

    pub fn whenever(event: Event) -> Self {
        Self {
            timing: TriggerTiming::Whenever,
            event: EventExpr::atom(event),
        }
    }

    pub fn at(instant: Instant) -> Self {
        Self {
            timing: TriggerTiming::At,
            event: EventExpr::atom(Event::BeginningOf { at: instant }),
        }
    }

    pub fn has_unknown(&self) -> bool {
        self.event.has_unknown()
    }

    pub fn when_you_did_preceding_may() -> TriggerPred {
        TriggerPred {
            timing: TriggerTiming::When,
            event: EventExpr::atom(Event::YouDidPrecedingMay),
        }
    }

    /// Self ETB (`When this … enters`).
    pub fn etb_this() -> Self {
        Self::when(Event::Enters {
            who: EventSubject::source(),
        })
    }

    /// Beginning of combat on your turn.
    pub fn begin_combat_you() -> Self {
        Self::at(Instant::begin_combat_you())
    }

    /// `Whenever you cast [spell filter] that targets TARGET`.
    pub fn cast_spell_targeting(spell: ObjectFilter, target: ObjectFilter) -> Self {
        Self::whenever(Event::Casts {
            who: PlayerSubject::You,
            spell,
            targets: Some(target),
        })
    }

    /// `Whenever you put a COUNTER counter on …`.
    pub fn put_counter(counter: impl Into<String>, on: ObjectFilter) -> Self {
        Self::whenever(Event::PutCounter {
            counter: counter.into(),
            on: EventSubject::filter(on),
            who: Some(PlayerSubject::You),
            ordinal: None,
        })
    }

    /// Parametric board ETB / dies / attacks with a filter subject.
    pub fn filtered_enters(filter: ObjectFilter) -> Self {
        Self::whenever(Event::Enters {
            who: EventSubject::filter(filter),
        })
    }

    pub fn filtered_dies(filter: ObjectFilter) -> Self {
        Self::whenever(Event::Dies {
            who: EventSubject::filter(filter),
        })
    }

    pub fn filtered_attacks(filter: ObjectFilter, alone: bool) -> Self {
        Self::whenever(Event::Attacks {
            who: EventSubject::filter(filter),
            alone,
            defending: None,
        })
    }
}

#[cfg(test)]
#[path = "../../tests_unit/ir/trigger_pred.rs"]
mod trigger_pred_tests;
