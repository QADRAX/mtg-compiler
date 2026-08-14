//! One-shot / continuous effect nodes (CR 609–616 subset).

use serde::{Deserialize, Serialize};

use crate::ir::target::{EffectTo, Target};

/// Typed effect kinds produced by the pattern registry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Effect {
    Damage {
        amount: i64,
        targets: Vec<Target>,
    },
    AddMana {
        mana: String,
        /// Optional “Spend this mana only to …” text (without leading verb).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spend_only: Option<String>,
    },
    PutCounters {
        counter: String,
        amount: i64,
        on: String,
    },
    GrantKeyword {
        keyword: String,
        to: EffectTo,
    },
    /// Continuous power/toughness modification (Aura/Equipment grants).
    ModifyPt {
        power: i64,
        toughness: i64,
        to: EffectTo,
    },
    /// One-shot / UEOT pump on a filter string.
    Pump {
        power: i64,
        toughness: i64,
        filter: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        until_end_of_turn: bool,
    },
    CantAttackOrBlock {
        to: EffectTo,
    },
    CreateToken {
        text: String,
    },
    Destroy {
        filter: String,
    },
    Exile {
        filter: String,
    },
    CounterSpell {
        text: String,
    },
    Mill {
        amount: i64,
    },
    SearchLibrary {
        text: String,
    },
    Return {
        text: String,
    },
    LookOrReveal {
        text: String,
    },
    Fight {
        text: String,
    },
    Copy {
        text: String,
    },
    OpponentsCantCast {
        during: String,
    },
    TransformPermanent {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    Enchant {
        filter: String,
    },
    Attach {
        to: String,
    },
    /// Permanent enters the battlefield tapped (replacement / enters ability).
    EntersTapped,
    GainLife {
        amount: i64,
    },
    DrawCards {
        amount: i64,
    },
    Scry {
        amount: i64,
    },
    Surveil {
        amount: i64,
    },
    Connive,
    LookAtTop {
        zone: String,
        anytime: bool,
    },
    SacrificeSelf,
    /// Compiled opaque clause (oracle text retained; primary verb tagged).
    Clause {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        verb: Option<String>,
        text: String,
    },
}
