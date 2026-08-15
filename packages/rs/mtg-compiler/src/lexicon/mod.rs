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
pub mod keywords;
pub mod payment;
pub mod plurals;
pub mod tokens;

pub use cast_modifiers::{
    additional_valued, display as display_cast_modifier, emit_cast_from, emit_paid, family_of,
    is_additional_cost, is_payment_method, CastModifierFamily,
};
pub use keywords::{emit_keyword_line, emit_keyword_slug, is_keyword};
pub use payment::{display_payment_method, payment_method_slugs};
pub use plurals::pluralize_head;
pub use tokens::{display_token_name, is_predefined};
