//! Shared game clock (CR 500 turn structure, 611 durations, 603 “at …” triggers).

use serde::{Deserialize, Serialize};

use crate::ir::condition::Condition;

/// Whose turn a moment is relative to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnWhose {
    You,
    Active,
    Opponent,
    EachPlayer,
}

/// Which turn relative to “now”.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum TurnWhich {
    This,
    Next,
    Last,
    Nth { n: u32 },
}

/// CR 500 step/phase (plus Turn/Combat aggregates).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepOrPhase {
    Untap,
    Upkeep,
    Draw,
    PreCombatMain,
    BeginCombat,
    DeclareAttackers,
    DeclareBlockers,
    CombatDamage,
    EndCombat,
    PostCombatMain,
    EndStep,
    Cleanup,
    /// Whole turn (e.g. “end of turn”).
    Turn,
    /// Combat phase as a unit (e.g. “end of combat”).
    Combat,
    Unknown,
}

/// A point in turn structure (beginning/end of a step/phase).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Instant {
    BeginningOf {
        step: StepOrPhase,
        whose: TurnWhose,
        which: TurnWhich,
    },
    EndOf {
        step: StepOrPhase,
        whose: TurnWhose,
        which: TurnWhich,
    },
    Unknown,
}

impl Instant {
    /// Beginning of combat on your turn (this turn).
    pub fn begin_combat_you() -> Self {
        Self::BeginningOf {
            step: StepOrPhase::BeginCombat,
            whose: TurnWhose::You,
            which: TurnWhich::This,
        }
    }

    /// Beginning of your upkeep.
    pub fn your_upkeep() -> Self {
        Self::BeginningOf {
            step: StepOrPhase::Upkeep,
            whose: TurnWhose::You,
            which: TurnWhich::This,
        }
    }

    /// Beginning of your end step.
    pub fn your_end_step() -> Self {
        Self::BeginningOf {
            step: StepOrPhase::EndStep,
            whose: TurnWhose::You,
            which: TurnWhich::This,
        }
    }

    /// Beginning of your first main phase.
    pub fn your_precombat_main() -> Self {
        Self::BeginningOf {
            step: StepOrPhase::PreCombatMain,
            whose: TurnWhose::You,
            which: TurnWhich::This,
        }
    }

    /// Beginning of the next end step (any active player).
    pub fn next_end_step() -> Self {
        Self::BeginningOf {
            step: StepOrPhase::EndStep,
            whose: TurnWhose::Active,
            which: TurnWhich::Next,
        }
    }

    /// True if this node (or nested) is [`Instant::Unknown`].
    pub fn has_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
            || matches!(
                self,
                Self::BeginningOf {
                    step: StepOrPhase::Unknown,
                    ..
                } | Self::EndOf {
                    step: StepOrPhase::Unknown,
                    ..
                }
            )
    }
}

/// How long a continuous effect lasts (CR 611.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Span {
    Until { at: Instant },
    UntilEndOf {
        step: StepOrPhase,
        whose: TurnWhose,
        which: TurnWhich,
    },
    ForTurns {
        n: u32,
        whose: TurnWhose,
    },
    AsLongAs {
        condition: Condition,
    },
    Unknown,
}

impl Span {
    /// Classic “until end of turn”.
    pub fn until_end_of_turn() -> Self {
        Self::UntilEndOf {
            step: StepOrPhase::Turn,
            whose: TurnWhose::Active,
            which: TurnWhich::This,
        }
    }

    /// “Until your next turn” / “until the end of your next turn” (legacy collapse).
    pub fn until_your_next_turn() -> Self {
        Self::UntilEndOf {
            step: StepOrPhase::Turn,
            whose: TurnWhose::You,
            which: TurnWhich::Next,
        }
    }

    /// “Until end of combat” (your/this combat).
    pub fn until_end_of_combat() -> Self {
        Self::UntilEndOf {
            step: StepOrPhase::Combat,
            whose: TurnWhose::You,
            which: TurnWhich::This,
        }
    }

    /// “For N turns”.
    pub fn for_turns(n: u32) -> Self {
        Self::ForTurns {
            n,
            whose: TurnWhose::Active,
        }
    }

    /// “Until your next upkeep”.
    pub fn until_your_next_upkeep() -> Self {
        Self::Until {
            at: Instant::BeginningOf {
                step: StepOrPhase::Upkeep,
                whose: TurnWhose::You,
                which: TurnWhich::Next,
            },
        }
    }

    /// True if this is classic “until end of turn”.
    pub fn is_until_end_of_turn(&self) -> bool {
        matches!(
            self,
            Self::UntilEndOf {
                step: StepOrPhase::Turn,
                whose: TurnWhose::Active,
                which: TurnWhich::This,
            }
        )
    }

    /// True if this is “until your next turn”.
    pub fn is_until_your_next_turn(&self) -> bool {
        matches!(
            self,
            Self::UntilEndOf {
                step: StepOrPhase::Turn,
                whose: TurnWhose::You,
                which: TurnWhich::Next,
            }
        )
    }

    /// True if this span (or nested instant) is unknown.
    pub fn has_unknown(&self) -> bool {
        match self {
            Self::Unknown => true,
            Self::Until { at } => at.has_unknown(),
            Self::UntilEndOf {
                step: StepOrPhase::Unknown,
                ..
            } => true,
            Self::UntilEndOf { .. } | Self::ForTurns { .. } | Self::AsLongAs { .. } => false,
        }
    }

    /// Parse common UEOT / until-your-next-turn / aura-leaves phrases.
    pub fn parse_english(s: &str) -> Option<Self> {
        let t = s.trim().to_ascii_lowercase();
        match t.as_str() {
            "until end of turn" => Some(Self::until_end_of_turn()),
            "until end of combat" => Some(Self::until_end_of_combat()),
            "until your next turn" | "until the end of your next turn" => {
                Some(Self::until_your_next_turn())
            }
            "until your next upkeep" => Some(Self::until_your_next_upkeep()),
            "until this aura leaves the battlefield" => Some(Self::AsLongAs {
                condition: Condition::leaves_battlefield_this(),
            }),
            "until this enchantment leaves the battlefield" => Some(Self::AsLongAs {
                condition: Condition::leaves_battlefield_this(),
            }),
            _ => {
                if let Some(rest) = t.strip_prefix("for ") {
                    if let Some(n_str) = rest.strip_suffix(" turns") {
                        if let Ok(n) = n_str.trim().parse::<u32>() {
                            return Some(Self::for_turns(n));
                        }
                    }
                }
                None
            }
        }
    }

    /// English duration fragment (no leading space).
    pub fn emit_english(&self) -> Option<String> {
        match self {
            Self::UntilEndOf {
                step: StepOrPhase::Turn,
                whose: TurnWhose::Active,
                which: TurnWhich::This,
            } => Some("until end of turn".into()),
            Self::UntilEndOf {
                step: StepOrPhase::Turn,
                whose: TurnWhose::You,
                which: TurnWhich::Next,
            } => Some("until your next turn".into()),
            Self::UntilEndOf {
                step: StepOrPhase::Combat,
                whose: TurnWhose::You,
                which: TurnWhich::This,
            } => Some("until end of combat".into()),
            Self::Until {
                at:
                    Instant::BeginningOf {
                        step: StepOrPhase::Upkeep,
                        whose: TurnWhose::You,
                        which: TurnWhich::Next,
                    },
            } => Some("until your next upkeep".into()),
            Self::ForTurns {
                n,
                whose: TurnWhose::Active,
            } => Some(format!("for {n} turns")),
            Self::AsLongAs {
                condition:
                    Condition::Atom {
                        pred: crate::ir::CondPred::LeavesBattlefield {
                            who: crate::ir::ObjectRef::This | crate::ir::ObjectRef::Source,
                        },
                    },
            } => None, // needs EmitCtx / source_noun — see wording emit_span
            Self::Until { .. }
            | Self::UntilEndOf { .. }
            | Self::ForTurns { .. }
            | Self::AsLongAs { .. }
            | Self::Unknown => None,
        }
    }
}

/// Back-compat name used across effects; same as [`Span`].
pub type Duration = Span;

#[cfg(test)]
#[path = "../../tests_unit/ir/game_time.rs"]
mod game_time_tests;
