//! Shared English/catalog lexicon for compile + decompile.
//!
//! ```text
//! catalogs/*.json ──► lexicon::* ──┬──► compile (spine, patterns)
//!                                  └──► decompile (wording)
//! ```
//!
//! New payment methods, predefined token names, valued-keyword print forms,
//! and irregular plurals belong in catalogs — not in wording `match` arms.

pub mod keywords;
pub mod payment;
pub mod plurals;
pub mod tokens;

pub use keywords::{emit_keyword_line, emit_keyword_slug, is_keyword};
pub use payment::{display_payment_method, is_payment_method, payment_method_slugs};
pub use plurals::pluralize_head;
pub use tokens::{display_token_name, is_predefined};
