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
    /// Disjoint / uneven-modifier arms. Selection lives on the parent; children are predicates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub any_of: Option<Vec<ObjectMatch>>,
}

/// Alias during migration; prefer [`ObjectMatch`].
pub type ObjectFilter = ObjectMatch;

impl ObjectMatch {
    /// True when this match is the default “any permanent” bag (no constraints).
    pub fn is_empty_match(&self) -> bool {
        self.kind.is_permanent()
            && self.zone.is_none()
            && self.characteristics.is_empty()
            && self.context.is_empty()
            && self.selection.is_empty()
            && self.any_of.is_none()
    }
}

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
    pub supertypes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mana_value: Option<NumPred>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<NumPred>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toughness: Option<NumPred>,
}

/// Numeric comparison on a characteristic (CR 109.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum NumPred {
    Eq { n: i64 },
    Gte { n: i64 },
    Lte { n: i64 },
}

impl Characteristics {
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
            && self.not_types.is_empty()
            && self.subtypes.is_empty()
            && self.not_subtypes.is_empty()
            && self.supertypes.is_empty()
            && self.keywords.is_empty()
            && self.mana_value.is_none()
            && self.power.is_none()
            && self.toughness.is_none()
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
    /// Printed `other than …`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_than: Option<Box<ObjectRef>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_counter: Option<CounterMatch>,
    /// Distributive `each creature you control` (not `each of up to N`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub each: bool,
    /// Permanent type on ability-copy targets (`from a creature source`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_source_type: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CounterMatch {
    pub counter: String,
    pub at_least: i64,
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
            && self.other_than.is_none()
            && self.has_counter.is_none()
            && !self.each
            && self.from_source_type.is_none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControllerRef {
    You,
    Opponent,
    Opponents,
    EachOpponent,
    DefendingPlayer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub targeted: bool,
    /// Copy wording: `a second target …` (Shuri-style).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub second_target: bool,
    /// How many (CR 115 quantity wording).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<QuantitySpec>,
}

/// Selection quantity (`up to N`, `one or more`, …).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum QuantitySpec {
    OneOrMore,
    Exactly { n: i64 },
    UpTo { n: i64 },
    EachOfUpTo { n: i64 },
}

impl Selection {
    pub fn is_empty(&self) -> bool {
        !self.targeted && !self.second_target && self.quantity.is_none()
    }
}

/// Discourse antecedent for [`ObjectRef::SameAs`] (gameplay deixis, not printed English).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscourseRole {
    /// Permanent/spell that fired the trigger.
    EventSubject,
    /// Antecedent of “that targets …”.
    TargetedBySpell,
    /// “the exiled card” / may-play that card.
    ExiledByEffect,
    /// Token (or other object) created by this effect (`on it` after create).
    CreatedByEffect,
}

/// Who an effect applies to (CR 109 source / you / 115 target / discourse deixis).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum ObjectRef {
    /// Ability / effect source (CR “source of the ability”).
    Source,
    You,
    Target { filter: ObjectFilter },
    Filter { filter: ObjectFilter },
    /// Discourse deixis to a prior typed antecedent.
    SameAs {
        role: DiscourseRole,
        filter: ObjectMatch,
    },
}

impl ObjectRef {
    /// Ability / effect source (CR “source of the ability”).
    pub fn source() -> Self {
        Self::Source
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

    /// Untyped named/other object — callers should prefer parent [`crate::ir::effect::Effect::Unknown`].
    /// Returns empty Filter only when a typed NP is not available.
    pub fn filter_untyped() -> Self {
        Self::Filter {
            filter: ObjectMatch::default(),
        }
    }

    /// Legacy alias: ignores English and returns an empty filter.
    /// Prefer promoting the enclosing effect/ability to [`crate::ir::effect::Effect::Unknown`].
    pub fn filter_text(_text: impl Into<String>) -> Self {
        Self::filter_untyped()
    }

    /// Discourse `that card` (typically the card exiled by this effect).
    pub fn that_card() -> Self {
        Self::SameAs {
            role: DiscourseRole::ExiledByEffect,
            filter: ObjectMatch {
                kind: ObjectKind::Card,
                ..ObjectMatch::default()
            },
        }
    }

    /// Discourse `that spell`.
    pub fn that_spell() -> Self {
        Self::SameAs {
            role: DiscourseRole::EventSubject,
            filter: ObjectMatch {
                kind: ObjectKind::Spell,
                ..ObjectMatch::default()
            },
        }
    }

    /// Discourse `that creature` (trigger event subject).
    pub fn that_creature() -> Self {
        Self::SameAs {
            role: DiscourseRole::EventSubject,
            filter: ObjectMatch {
                characteristics: Characteristics {
                    types: vec!["creature".into()],
                    ..Characteristics::default()
                },
                ..ObjectMatch::default()
            },
        }
    }

    /// Token created by this effect (`on it` after create); creature tip.
    pub fn created_by_effect() -> Self {
        Self::SameAs {
            role: DiscourseRole::CreatedByEffect,
            filter: ObjectMatch {
                characteristics: Characteristics {
                    types: vec!["creature".into()],
                    ..Characteristics::default()
                },
                ..ObjectMatch::default()
            },
        }
    }

    /// Pronoun anaphor (`it`) with a typed discourse role.
    pub fn same_as_pronoun(role: DiscourseRole) -> Self {
        Self::SameAs {
            role,
            filter: ObjectMatch::default(),
        }
    }

    /// True when this ref is a deixis / source / printed-form anaphor (not Target/Filter).
    pub fn is_anaphor_ref(&self) -> bool {
        matches!(
            self,
            Self::Source | Self::SameAs { .. }
        )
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
            Self::Each { .. } => return None,
        })
    }
}

impl ObjectRef {
    /// Tip from printed subject/dealer English (`it` / `this` / `that …` / residual).
    pub fn from_printed(s: &str) -> Self {
        Self::from_printed_deixis(s, None)
    }

    /// Like [`from_printed`], with an optional discourse role for `it` / `that creature`.
    ///
    /// `that card` stays [`DiscourseRole::ExiledByEffect`] unless the caller builds
    /// a different [`ObjectRef::SameAs`] (e.g. dies → return to hand).
    pub fn from_printed_deixis(s: &str, deixis: Option<DiscourseRole>) -> Self {
        let t = s.trim();
        let lower = t.to_ascii_lowercase();
        match lower.as_str() {
            "it" => {
                return if let Some(role) = deixis {
                    Self::same_as_pronoun(role)
                } else {
                    Self::created_by_effect()
                };
            }
            "this" | "this card" | "this creature" | "this permanent" | "this land"
            | "this artifact" | "this enchantment" | "this aura" | "this equipment"
            | "this vehicle" | "this saga" => {
                return Self::Source;
            }
            "you" => return Self::You,
            _ => {}
        }
        if let Some(rest) = lower.strip_prefix("that ") {
            if let Some(filter) = Self::demonstrative_noun_tip(rest) {
                let role = Self::role_for_that(rest, deixis);
                return Self::SameAs { role, filter };
            }
        }
        if let Some(rest) = lower.strip_prefix("those ") {
            if let Some(mut filter) = Self::demonstrative_noun_tip(rest) {
                filter.context.bare_plural = true;
                let role = if matches!(rest, "card" | "cards") {
                    DiscourseRole::ExiledByEffect
                } else {
                    DiscourseRole::TargetedBySpell
                };
                return Self::SameAs { role, filter };
            }
        }
        if let Some(rest) = lower.strip_prefix("the ") {
            if let Some(filter) = Self::demonstrative_noun_tip(rest) {
                let role = if rest == "exiled card" {
                    DiscourseRole::ExiledByEffect
                } else {
                    deixis.unwrap_or(DiscourseRole::EventSubject)
                };
                return Self::SameAs { role, filter };
            }
        }
        let _ = t;
        Self::filter_untyped()
    }

    fn role_for_that(rest: &str, deixis: Option<DiscourseRole>) -> DiscourseRole {
        match rest {
            "card" | "cards" => DiscourseRole::ExiledByEffect,
            _ => deixis.unwrap_or(DiscourseRole::EventSubject),
        }
    }

    fn demonstrative_noun_tip(rest: &str) -> Option<ObjectMatch> {
        match rest {
            "card" | "cards" => Some(ObjectMatch {
                kind: ObjectKind::Card,
                ..ObjectMatch::default()
            }),
            "spell" | "spells" => Some(ObjectMatch {
                kind: ObjectKind::Spell,
                ..ObjectMatch::default()
            }),
            "creature" | "creatures" => Some(ObjectMatch {
                characteristics: Characteristics {
                    types: vec!["creature".into()],
                    ..Characteristics::default()
                },
                ..ObjectMatch::default()
            }),
            "permanent" | "permanents" => Some(ObjectMatch {
                characteristics: Characteristics {
                    types: vec!["permanent".into()],
                    ..Characteristics::default()
                },
                ..ObjectMatch::default()
            }),
            "land" | "lands" => Some(ObjectMatch {
                characteristics: Characteristics {
                    types: vec!["land".into()],
                    ..Characteristics::default()
                },
                ..ObjectMatch::default()
            }),
            "exiled card" => Some(ObjectMatch {
                kind: ObjectKind::Card,
                zone: Some(Zone::Exile),
                ..ObjectMatch::default()
            }),
            _ => None,
        }
    }

    /// Short English for dealer / fight subject / cant-be-blocked (anaphora only).
    pub fn emit_short(&self) -> Option<String> {
        match self {
            Self::You => Some("you".into()),
            Self::Source
            | Self::Filter { .. }
            | Self::Target { .. }
            | Self::SameAs { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_match_any_of_serde() {
        let m = ObjectMatch {
            any_of: Some(vec![
                ObjectMatch {
                    zone: Some(Zone::Battlefield),
                    characteristics: Characteristics {
                        types: vec!["creature".into()],
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ObjectMatch {
                    kind: ObjectKind::Card,
                    zone: Some(Zone::Graveyard),
                    characteristics: Characteristics {
                        types: vec!["creature".into()],
                        ..Default::default()
                    },
                    ..Default::default()
                },
            ]),
            selection: Selection {
                targeted: true,
                quantity: Some(QuantitySpec::UpTo { n: 1 }),
                ..Default::default()
            },
            ..Default::default()
        };
        let v = serde_json::to_value(&m).unwrap();
        assert!(v.get("anyOf").is_some());
        let back: ObjectMatch = serde_json::from_value(v).unwrap();
        assert_eq!(back, m);
    }

    #[test]
    fn object_match_other_than_serde() {
        let m = ObjectMatch {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            context: MatchContext {
                other_than: Some(Box::new(ObjectRef::Filter {
                    filter: ObjectMatch {
                        characteristics: Characteristics {
                            types: vec!["creature".into()],
                            ..Default::default()
                        },
                        context: MatchContext {
                            status: vec!["enchanted".into()],
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                })),
                ..Default::default()
            },
            selection: Selection {
                targeted: true,
                quantity: Some(QuantitySpec::UpTo { n: 1 }),
                ..Default::default()
            },
            ..Default::default()
        };
        let v = serde_json::to_value(&m).unwrap();
        assert!(v["context"]["otherThan"].is_object());
        let back: ObjectMatch = serde_json::from_value(v).unwrap();
        assert_eq!(back, m);
    }
}

#[cfg(test)]
#[path = "../../tests_unit/ir/object_ref.rs"]
mod object_ref_tests;
