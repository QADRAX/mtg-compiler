//! Shared English/catalog lexicon for compile + decompile.
//!
//! ```text
//! catalogs/*.json ──► lexicon::* ──┬──► compile (spine, patterns)
//!                                  └──► decompile (wording)
//! ```
//!
//! Cast modifiers (payment methods, additional/alternative costs, cast origin),
//! predefined token names, valued-keyword print forms, and irregular plurals
//! belong in catalogs — not in wording `match` arms.

pub mod cast_modifiers;
pub mod counters;
pub mod keyword_actions;
pub mod keywords;
pub mod payment;
pub mod plurals;
pub mod tokens;

pub use cast_modifiers::{
    additional_valued, display as display_cast_modifier, emit_cast_from, emit_paid, family_of,
    is_additional_cost, is_payment_method, CastModifierFamily,
};
pub use counters::{display_counter, is_counter, normalize_counter};
pub use keyword_actions::{
    actor_of as keyword_action_actor, emit as emit_keyword_action, is_keyword_action,
    KeywordActionActor, KeywordActionArgs,
};
pub use keywords::{emit_keyword_line, emit_keyword_slug, is_keyword, is_mana_cost_suffix};
pub use payment::{display_payment_method, payment_method_slugs};
pub use plurals::pluralize_head;
pub use tokens::{display_token_name, is_predefined};
