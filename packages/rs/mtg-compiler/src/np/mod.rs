//! Shared noun-phrase parse + emit for [`ObjectFilter`].
//!
//! Compile and decompile both use this module so effect filters and trigger
//! NPs stay one vocabulary.

mod emit;
mod parse;

pub use emit::{emit, VerbNumber};
pub use parse::parse;

use crate::ir::ObjectFilter;

/// Escape hatch: opaque English NP — empty filter; callers should promote to Unknown.
pub fn filter_text(_s: impl Into<String>) -> ObjectFilter {
    ObjectFilter::default()
}

impl From<&str> for ObjectFilter {
    fn from(s: &str) -> Self {
        parse(s)
    }
}

impl From<String> for ObjectFilter {
    fn from(s: String) -> Self {
        parse(&s)
    }
}
