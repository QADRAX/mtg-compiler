//! Object match predicates (CR 109 / 110 / 115), quantities, refs, recipients.

use serde::{Deserialize, Serialize};

/// Predicate over game objects or players (CR 109 / “each” / “for each”).
///
/// Layered to mirror CR: kind/zone (109.2), characteristics (109.3),
/// context (non-characteristics), selection (115 targeting / quantities).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ObjectMatch {
    #[serde(default, skip_serializing_if = "ObjectKind::is_permanent")]
    pub kind: ObjectKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<Zone>,
    #[serde(default, skip_serializing_if = "Characteristics::is_empty")]
    pub characteristics: Characteristics,
    #[serde(default, skip_serializing_if = "MatchContext::is_empty")]
    pub context: MatchContext,
    #[serde(default, skip_serializing_if = "Selection::is_empty")]
    pub selection: Selection,
    /// Residual English when a clause cannot be typed yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Alias during migration; prefer [`ObjectMatch`].
pub type ObjectFilter = ObjectMatch;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ObjectKind {
    #[default]
    Permanent,
    Card,
    Spell,
    Source,
    Player,
    AnyTarget,
}

impl ObjectKind {
    pub fn is_permanent(&self) -> bool {
        matches!(self, Self::Permanent)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    Battlefield,
    Graveyard,
    Hand,
    Library,
    Exile,
    Stack,
    Command,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Characteristics {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_types: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtypes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_subtypes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
}

impl Characteristics {
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
            && self.not_types.is_empty()
            && self.subtypes.is_empty()
            && self.not_subtypes.is_empty()
            && self.keywords.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MatchContext {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller: Option<ControllerRef>,
    /// e.g. `"opponent"` / `"opponents"` for “each opponent” damage recipients.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub players: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub another: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nontoken: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub status: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub you_and_other: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bare_plural: bool,
}

impl MatchContext {
    pub fn is_empty(&self) -> bool {
        self.controller.is_none()
            && self.players.is_none()
            && !self.another
            && !self.nontoken
            && self.status.is_empty()
            && !self.you_and_other
            && !self.bare_plural
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControllerRef {
    You,
    Opponent,
    EachOpponent,
    DefendingPlayer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub targeted: bool,
    /// Wave 1: `"one_or_more"` string; typed `QuantitySpec` is wave 2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<String>,
}

impl Selection {
    pub fn is_empty(&self) -> bool {
        !self.targeted && self.quantity.is_none()
    }
}

/// Who an effect applies to (CR 109 `it` / `this` / 115 target).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum ObjectRef {
    It,
    This,
    You,
    Target { filter: ObjectFilter },
    Filter { filter: ObjectFilter },
}

impl ObjectRef {
    /// Anaphoric `it`.
    pub fn it() -> Self {
        Self::It
    }

    /// Source object (`this enchantment` / `this creature`).
    pub fn this() -> Self {
        Self::This
    }

    /// CR 115 `target creature`.
    pub fn target_creature() -> Self {
        Self::Target {
            filter: ObjectMatch {
                characteristics: Characteristics {
                    types: vec!["creature".into()],
                    ..Characteristics::default()
                },
                ..ObjectMatch::default()
            },
        }
    }

    /// CR 115 `target creature you control`.
    pub fn target_creature_you_control() -> Self {
        Self::Target {
            filter: ObjectMatch {
                characteristics: Characteristics {
                    types: vec!["creature".into()],
                    ..Characteristics::default()
                },
                context: MatchContext {
                    controller: Some(ControllerRef::You),
                    ..MatchContext::default()
                },
                ..ObjectMatch::default()
            },
        }
    }

    /// Leftover named/other object as filter text.
    pub fn filter_text(text: impl Into<String>) -> Self {
        Self::Filter {
            filter: ObjectMatch {
                text: Some(text.into()),
                ..ObjectMatch::default()
            },
        }
    }
}

/// What `for each` counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Count {
    Objects { filter: ObjectFilter },
    Counters { counter: String, on: ObjectRef },
    /// Cards the controller has discarded this turn.
    DiscardedThisTurn,
}

/// How many tokens / counters / copies an effect produces.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Quantity {
    Fixed { amount: i64 },
    ForEach { count: Count },
}

/// Non-targeted recipient (CR 115 does not apply).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Recipient {
    Each { filter: ObjectFilter },
    You,
    EachOpponent,
    EachPlayer,
    TargetOpponent,
    TargetPlayer,
}

impl Recipient {
    /// Parse printed who phrases used on discard / sacrifice / lose-life.
    pub fn parse_who(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "you" => Some(Self::You),
            "each opponent" => Some(Self::EachOpponent),
            "each player" => Some(Self::EachPlayer),
            "target opponent" => Some(Self::TargetOpponent),
            "target player" => Some(Self::TargetPlayer),
            _ => None,
        }
    }

    /// English who fragment for emit.
    pub fn emit_who(&self) -> Option<String> {
        Some(match self {
            Self::You => "you".into(),
            Self::EachOpponent => "each opponent".into(),
            Self::EachPlayer => "each player".into(),
            Self::TargetOpponent => "target opponent".into(),
            Self::TargetPlayer => "target player".into(),
            Self::Each { filter } => {
                if let Some(t) = &filter.text {
                    format!("each {t}")
                } else {
                    return None;
                }
            }
        })
    }
}

impl ObjectRef {
    /// Tip from printed subject/dealer English (`it` / `this` / residual name).
    pub fn from_printed(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "it" => Self::It,
            "this" => Self::This,
            "you" => Self::You,
            _ => Self::filter_text(s.trim()),
        }
    }

    /// Short English for dealer / fight subject / cant-be-blocked (anaphora or residual text).
    pub fn emit_short(&self) -> Option<String> {
        match self {
            Self::It => Some("it".into()),
            Self::This => Some("this".into()),
            Self::You => Some("you".into()),
            Self::Filter { filter } | Self::Target { filter } => filter.text.clone(),
        }
    }
}
