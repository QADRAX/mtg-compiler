//! Typed GameLine IR — enums and structs in dedicated files.

mod ability;
mod activation;
mod cast_condition;
mod condition;
mod copy_spec;
mod costs;
mod coverage;
mod diagnostic;
mod duration;
mod effect;
mod filter;
mod game_line;
mod game_time;
mod kinds;
mod modal_choose;
mod object;
mod play_line;
mod replacement;
mod resolution;
mod serde_util;
mod spend_restriction;
mod target;
mod trigger_pred;
mod type_change;
mod use_line;
mod x_def;

pub use ability::{Ability, AbilityLimits, Mode, Modal, Restriction};
pub use activation::{
    ActivationInstructions, ActivationTiming, FreqWindow, Frequency,
};
pub use cast_condition::CastCondition;
pub use condition::{CondPred, Condition};
pub use copy_spec::{CopyExcept, CopySpec};
pub use costs::{
    ActionAtom, ActionCombo, AdditionalCost, AdditionalValue, CostAtom, CostCombo, CostPatch,
    CostReduction, Costs, Payment, PaymentMethod,
};
pub use coverage::Coverage;
pub use diagnostic::Diagnostic;
pub use duration::Duration;
pub use effect::{ContinuousMod, Effect, PumpAxis, SearchPut};
pub use filter::{
    Characteristics, ControllerRef, Count, CounterMatch, DiscourseRole, MatchContext, NumPred,
    ObjectFilter, ObjectKind, ObjectMatch, ObjectRef, Quantity, QuantitySpec, Recipient, Selection,
    Zone,
};
pub use game_time::{Instant, Span, StepOrPhase, TurnWhich, TurnWhose};
pub use trigger_pred::{
    AbilityOrSpellFilter, Event, EventExpr, EventSubject, PlayerSubject, TapReason, TriggerPred,
    TriggerTiming,
};
pub use type_change::TypeChange;
pub use x_def::{CharacteristicKey, XDef};
pub use game_line::{CompileResult, GameLine, IR_VERSION};
pub use kinds::Speed;
pub use modal_choose::{ChooseCount, ChooseGate, ModalChoose};
pub use object::{AsPermanent, AsPermanentKind, AsSpell, GrammaticalGender, ObjectState};
pub use play_line::PlayLine;
pub use replacement::{ReplacementChoice, ReplacementEvent};
pub use resolution::ResolutionKind;
pub use spend_restriction::SpendRestriction;
pub use target::{EffectTo, Target, TargetFilter};
pub use use_line::{UseLine, UseMechanism};
