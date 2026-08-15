//! Shared noun-phrase parse + emit for [`ObjectFilter`].
//!
//! Compile and decompile both use this module so effect filters and trigger
//! NPs stay one vocabulary.

mod emit;
mod parse;

pub use emit::{emit, VerbNumber};
pub use parse::parse;

use crate::ir::ObjectFilter;

/// Escape hatch: opaque English NP (emit prints as-is).
pub fn filter_text(s: impl Into<String>) -> ObjectFilter {
    ObjectFilter {
        text: Some(s.into()),
        ..ObjectFilter::default()
    }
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
