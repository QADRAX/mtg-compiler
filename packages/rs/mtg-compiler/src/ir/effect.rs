//! One-shot / continuous effect nodes (CR 609–616 subset).

use serde::{Deserialize, Serialize};

use crate::ir::filter::{ObjectRef, Quantity, Recipient};
use crate::ir::object::AsPermanent;
use crate::ir::target::{EffectTo, Target};

/// Typed effect kinds produced by the pattern registry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Effect {
    Damage {
        amount: i64,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        targets: Vec<Target>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        recipients: Vec<Recipient>,
        /// Printed dealer (`He` / `it` / card name). Default emit uses `it`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dealer: Option<String>,
    },
    AddMana {
        mana: String,
        /// Optional “Spend this mana only to …” text (without leading verb).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spend_only: Option<String>,
    },
    PutCounters {
        counter: String,
        on: ObjectRef,
        quantity: Quantity,
    },
    GrantKeyword {
        keyword: String,
        to: EffectTo,
    },
    /// `NAME gains "{T}: …" until end of turn` — quoted granted ability text.
    GrantAbility {
        text: String,
        to: EffectTo,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        until_end_of_turn: bool,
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
        /// Opaque create keeps recoverable English; typed blueprint creates omit this.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quantity: Option<Quantity>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        token_blueprint: Option<Box<AsPermanent>>,
    },
    Destroy {
        filter: String,
    },
    Exile {
        filter: String,
    },
    /// `return that card to the battlefield [tapped] under its owner's control [at …]`.
    ReturnToBattlefield {
        what: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        at_next_end_step: bool,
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
        /// Printed subject (`He` / `it` / card name). Default emit uses none → `fight …`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subject: Option<String>,
        filter: String,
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
    Connive {
        /// Printed subject (`it` / `she` / `M.O.D.O.K.` / `Target Villain you control`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subject: Option<String>,
    },
    /// `investigate` / `investigate twice`.
    Investigate {
        amount: i64,
    },
    /// `each opponent loses N life and you gain N life`.
    DrainOpponents {
        amount: i64,
    },
    /// `each opponent loses N life` (no gain).
    LoseLife {
        amount: i64,
        who: String,
    },
    LookAtTop {
        zone: String,
        anytime: bool,
    },
    SacrificeSelf,
    /// `discard a card` / `discard N cards` / `discard your hand`.
    Discard {
        amount: i64,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        your_hand: bool,
    },
    /// `sacrifice a creature` / similar short filters (not self).
    Sacrifice {
        filter: String,
    },
    /// `return … from your graveyard to your hand`.
    ReturnToHand {
        filter: String,
        from: String,
    },
    /// `tap enchanted creature` / short tap filters.
    Tap {
        filter: String,
    },
    /// `untap it` / short untap filters.
    Untap {
        filter: String,
    },
    /// Compiled opaque clause (oracle text retained; primary verb tagged).
    Clause {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        verb: Option<String>,
        text: String,
    },
}

impl Effect {
    /// Opaque create (verb tagged, payload not typed).
    pub fn create_token_opaque(text: impl Into<String>) -> Self {
        Self::CreateToken {
            text: Some(text.into()),
            quantity: None,
            token_blueprint: None,
        }
    }

    /// Put N counters of `counter` on `on`.
    pub fn put_n_counters(counter: impl Into<String>, on: ObjectRef, amount: i64) -> Self {
        Self::PutCounters {
            counter: counter.into(),
            on,
            quantity: Quantity::Fixed { amount },
        }
    }
}
