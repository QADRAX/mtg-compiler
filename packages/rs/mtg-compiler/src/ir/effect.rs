//! One-shot / continuous effect nodes (CR 609–616 subset).

use serde::{Deserialize, Serialize};

use crate::ir::ability::Ability;
use crate::ir::cast_condition::CastCondition;
use crate::ir::condition::Condition;
use crate::ir::copy_spec::CopySpec;
use crate::ir::costs::ActionCombo;
use crate::ir::duration::{Duration, Span};
use crate::ir::filter::{ObjectFilter, ObjectRef, Quantity, QuantitySpec, Recipient, Zone};
use crate::ir::object::AsPermanent;
use crate::ir::spend_restriction::SpendRestriction;
use crate::ir::target::{EffectTo, Target};
use crate::ir::trigger_pred::TriggerPred;
use crate::ir::type_change::TypeChange;
use crate::ir::x_def::XDef;

fn who_is_default_draw(who: &Option<Recipient>) -> bool {
    matches!(who, None | Some(Recipient::You))
}

/// One continuous restriction / grant inside [`Effect::Continuous`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum ContinuousMod {
    LoseAllAbilities { on: ObjectRef },
    CantBecomeUntapped { on: ObjectRef },
    CantAttackYou { who: ObjectFilter },
    CantBlockCreaturesYouControl { who: ObjectFilter },
    CastAsThoughFlash,
}

/// Where a library search puts the found card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum SearchPut {
    Battlefield {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
    },
    Hand,
}

/// One axis of a P/T pump (`+2` or `+X`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum PumpAxis {
    Fixed {
        n: i64,
    },
    /// `sign` is `+1` for `+X`, `-1` for `-X`.
    X {
        sign: i8,
    },
}

/// Typed effect kinds produced by the pattern registry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum Effect {
    /// Untyped material — empty; English lives only in diagnostics.
    Unknown,
    Damage {
        amount: i64,
        /// When set, amount is ignored on emit (`damage equal to … power`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x: Option<XDef>,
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x: Option<XDef>,
        /// Optional typed “Spend this mana only to …” restriction.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spend_only: Option<SpendRestriction>,
        /// Optional typed “This mana can't be spent to …” restriction.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cant_spend_to: Option<SpendRestriction>,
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
    /// `NAME gains "{T}: …" until end of turn` — nested ability when closed.
    GrantAbility {
        to: EffectTo,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        abilities: Vec<Ability>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Duration>,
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Span>,
    },
    CantAttackOrBlock {
        to: EffectTo,
    },
    CreateToken {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quantity: Option<Quantity>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        token_blueprint: Option<Box<AsPermanent>>,
    },
    /// Exclusive alternatives (`create a Food token or a Treasure token`). Not printed modal.
    ChooseOne {
        arms: Vec<Vec<Effect>>,
    },
    Destroy {
        filter: ObjectFilter,
    },
    Exile {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Duration>,
    },
    ReturnToBattlefield {
        what: ObjectRef,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
    },
    CounterSpell {
        what: ObjectRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unless_pays: Option<String>,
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
    },
    /// `look at the top N cards of …` (absorbs former LookAtTop).
    Look {
        zone: Zone,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count: Option<i64>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        anytime: bool,
    },
    /// `you may reveal … from among them…` / `Reveal the top N cards of your library`.
    Reveal {
        #[serde(default)]
        filter: ObjectFilter,
        /// Dig: top N of library (filter empty).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count: Option<i64>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        to_hand: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
    },
    Fight {
        /// Printed subject (`He` / `it` / card name). Default emit uses none → `fight …`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subject: Option<ObjectRef>,
        filter: ObjectFilter,
    },
    Copy {
        what: ObjectRef,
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
    /// Continuous: `{Tag} abilities of {sources} cost {N} less to activate`.
    AbilitiesCostLess {
        amount: String,
        sources: ObjectFilter,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        ability_tags: Vec<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        other: bool,
    },
    OpponentsCantCast {
        during: String,
    },
    TransformPermanent,
    Enchant {
        filter: ObjectFilter,
    },
    Attach {
        to: String,
    },
    /// Permanent enters the battlefield tapped (replacement / enters ability).
    EntersTapped,
    /// Replacement: put N more of each counter kind (`plus one of each of those kinds`).
    ModifyPutCounters {
        bonus_per_kind: i64,
    },
    GainLife {
        amount: i64,
    },
    DrawCards {
        amount: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quantity: Option<Quantity>,
        /// Omit when You / compiler default.
        #[serde(default, skip_serializing_if = "who_is_default_draw")]
        who: Option<Recipient>,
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
    /// `You may cast a spell from among them …`.
    MayCastFromAmong {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        without_paying_mana_cost: bool,
        #[serde(default)]
        filter: ObjectFilter,
    },
    /// `You may put a … card from among them onto the battlefield`.
    PutFromAmong {
        filter: ObjectFilter,
        zone: Zone,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quantity: Option<QuantitySpec>,
    },
    /// `Put the rest into your graveyard` (not library bottom).
    PutRest {
        zone: Zone,
    },
    /// `you may put a land card from your hand onto the battlefield tapped`.
    PutOntoBattlefield {
        filter: ObjectFilter,
        from: Zone,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
    },
    /// `Until the end of your next turn, you may play that card.`
    MayPlay {
        what: ObjectRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Span>,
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
    May {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        action: Option<ActionCombo>,
        /// Optional effect choice (`You may draw …`) — mutually exclusive with `action`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        effects: Option<Vec<Effect>>,
    },
    Conditional {
        condition: Condition,
        effects: Vec<Effect>,
    },
    DelayedTrigger {
        when: TriggerPred,
        effects: Vec<Effect>,
    },
    /// `If this spell was cast …, [instead] …`
    IfCast {
        when: CastCondition,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        instead: bool,
        effects: Vec<Effect>,
    },
    /// `… becomes a copy of …` ([`CopySpec`]).
    BecomesCopy {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subject: Option<ObjectRef>,
        spec: CopySpec,
    },
    /// `NAME becomes a …` / `it becomes a N/M …` ([`TypeChange`]).
    Becomes {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subject: Option<ObjectRef>,
        change: TypeChange,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Duration>,
    },
    /// Continuous static effects (restrictions / as-long-as).
    Continuous {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        mods: Vec<ContinuousMod>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Duration>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        condition: Option<Condition>,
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
}

impl Effect {
    /// Opaque create → Unknown (no English on the graph).
    pub fn create_token_opaque(_text: impl Into<String>) -> Self {
        Self::Unknown
    }

    /// Draw a fixed number of cards (no `for each`).
    pub fn draw_cards(amount: i64) -> Self {
        Self::DrawCards {
            amount,
            quantity: None,
            who: None,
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
    pub fn pump_fixed(power: i64, toughness: i64, on: ObjectRef, until_end_of_turn: bool) -> Self {
        Self::Pump {
            power: PumpAxis::Fixed { n: power },
            toughness: PumpAxis::Fixed { n: toughness },
            on,
            x: None,
            duration: until_end_of_turn.then(Span::until_end_of_turn),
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

#[cfg(test)]
#[path = "../../tests_unit/ir/effect_may.rs"]
mod tests;
