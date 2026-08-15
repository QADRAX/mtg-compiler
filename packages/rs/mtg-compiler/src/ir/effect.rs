//! One-shot / continuous effect nodes (CR 609–616 subset).

use serde::{Deserialize, Serialize};

use crate::ir::cast_condition::CastCondition;
use crate::ir::copy_spec::CopySpec;
use crate::ir::duration::Duration;
use crate::ir::filter::{ObjectFilter, ObjectRef, Quantity, Recipient, Zone};
use crate::ir::object::AsPermanent;
use crate::ir::target::{EffectTo, Target};
use crate::ir::type_change::TypeChange;
use crate::ir::x_def::XDef;

/// Where a library search puts the found card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum SearchPut {
    Battlefield {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
    },
    Hand,
}

/// One axis of a P/T pump (`+2` or `+X`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum PumpAxis {
    Fixed { n: i64 },
    /// `sign` is `+1` for `+X`, `-1` for `-X`.
    X { sign: i8 },
}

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
        dealer: Option<ObjectRef>,
    },
    AddMana {
        mana: String,
        /// Optional “Spend this mana only to …” remainder (after “to ”).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spend_only: Option<String>,
        /// Optional “This mana can't be spent to …” remainder (after “to ”).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cant_spend_to: Option<String>,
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
    /// One-shot / UEOT pump (fixed or +X / -X with [`XDef`]).
    Pump {
        power: PumpAxis,
        toughness: PumpAxis,
        on: ObjectRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x: Option<XDef>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        until_end_of_turn: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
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
        filter: ObjectFilter,
    },
    Exile {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Duration>,
    },
    /// `return that card to the battlefield [tapped] under its owner's control [at …]`.
    ReturnToBattlefield {
        what: ObjectRef,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        at_next_end_step: bool,
    },
    CounterSpell {
        what: ObjectRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unless_pays: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    Mill {
        amount: i64,
    },
    /// `search your library for …, put it onto the battlefield [tapped], then shuffle`.
    Search {
        zone: Zone,
        filter: ObjectFilter,
        put: SearchPut,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        shuffle: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// `look at the top N cards of …` (absorbs former LookAtTop).
    Look {
        zone: Zone,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count: Option<i64>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        anytime: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// `you may reveal … from among them and put it into your hand`.
    Reveal {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        to_hand: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    Fight {
        /// Printed subject (`He` / `it` / card name). Default emit uses none → `fight …`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subject: Option<ObjectRef>,
        filter: ObjectFilter,
    },
    Copy {
        what: ObjectRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// `You may choose new targets for the copy`.
    ChooseNewTargets {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        for_what: Option<String>,
    },
    /// Continuous: `Artifact spells you cast cost {1} less to cast`.
    SpellsCostLess {
        spells: String,
        amount: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        this_turn: bool,
    },
    OpponentsCantCast {
        during: String,
    },
    TransformPermanent {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    Enchant {
        filter: ObjectFilter,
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quantity: Option<Quantity>,
    },
    /// CR 701 keyword action (`scry`, `surveil`, `connive`, `investigate`, …).
    KeywordAction {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        amount: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subject: Option<ObjectRef>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
    },
    /// `each opponent loses N life and you gain N life`.
    DrainOpponents {
        amount: i64,
    },
    /// `each opponent loses N life` (no gain).
    LoseLife {
        amount: i64,
        who: Recipient,
    },
    /// `Put the rest on the bottom of your library in any/random order.`
    PutRestOnBottom {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        random: bool,
    },
    /// `Until the end of your next turn, you may play that card.`
    MayPlay {
        what: ObjectRef,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        until_end_of_your_next_turn: bool,
    },
    SacrificeSelf,
    /// `discard a card` / `discard N cards` / `discard your hand` / `each opponent discards…`.
    Discard {
        amount: i64,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        your_hand: bool,
        /// Discarder when not the default controller (`each opponent`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        who: Option<Recipient>,
    },
    /// `sacrifice a creature` / `each player sacrifices …` (not self).
    Sacrifice {
        filter: ObjectFilter,
        /// Sacrificer when not the default controller (`each player`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        who: Option<Recipient>,
    },
    /// `Gain control of … until end of turn` / duration.
    GainControl {
        filter: ObjectFilter,
        duration: Duration,
    },
    /// `NAME can't be blocked`.
    CantBeBlocked {
        subject: ObjectRef,
    },
    /// `you may sacrifice an artifact or discard a card`.
    MaySacrificeOrDiscard {
        sacrifice: String,
        discard: String,
    },
    /// `you may pay {1}`.
    MayPay {
        cost: String,
    },
    /// `If you do, …` / `When you do, …` followed by typed payoffs.
    IfYouDo {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        when: bool,
        effects: Vec<Effect>,
    },
    /// `If this spell was cast …, [instead] …`
    IfCast {
        when: CastCondition,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        instead: bool,
        effects: Vec<Effect>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// `… becomes a copy of …` ([`CopySpec`]; residual `text` only on parse failure).
    BecomesCopy {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subject: Option<ObjectRef>,
        spec: CopySpec,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// `NAME becomes a …` / `it becomes a N/M …` ([`TypeChange`]).
    Becomes {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subject: Option<ObjectRef>,
        change: TypeChange,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Duration>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// Continuous static English kept through strip (restrictions / as-long-as).
    Continuous {
        text: String,
    },
    /// `return … from your graveyard to your hand` / `return that card to its owner's hand`.
    ReturnToHand {
        what: ObjectRef,
        from: Zone,
    },
    /// `tap enchanted creature` / short tap filters.
    Tap {
        filter: ObjectFilter,
    },
    /// `untap it` / short untap filters.
    Untap {
        what: ObjectRef,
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

    /// Draw a fixed number of cards (no `for each`).
    pub fn draw_cards(amount: i64) -> Self {
        Self::DrawCards {
            amount,
            quantity: None,
        }
    }

    /// CR 701 action with a numeric amount (`scry N`, `surveil N`, `investigate`).
    pub fn keyword_action_amount(id: impl Into<String>, amount: i64) -> Self {
        Self::KeywordAction {
            id: id.into(),
            amount: Some(amount),
            subject: None,
            optional: false,
        }
    }

    /// CR 701.50 connive.
    pub fn connive(subject: Option<ObjectRef>, optional: bool) -> Self {
        Self::KeywordAction {
            id: "connive".into(),
            amount: None,
            subject,
            optional,
        }
    }

    /// Fixed P/T pump (no X).
    pub fn pump_fixed(
        power: i64,
        toughness: i64,
        on: ObjectRef,
        until_end_of_turn: bool,
    ) -> Self {
        Self::Pump {
            power: PumpAxis::Fixed { n: power },
            toughness: PumpAxis::Fixed { n: toughness },
            on,
            x: None,
            until_end_of_turn,
            text: None,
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
