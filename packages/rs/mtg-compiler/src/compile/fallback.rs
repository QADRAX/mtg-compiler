//! Fallback when no pattern matches a paragraph.

use crate::ir::{Ability, Diagnostic};
use crate::oracle::CardOracle;

/// Parks an unmatched paragraph as `raw_clause` and emits a diagnostic.
pub fn raw_clause(paragraph: &str, card: &CardOracle, path: &str) -> (Ability, Diagnostic) {
    (
        Ability::raw_clause(paragraph),
        Diagnostic::unmatched_paragraph(&card.oracle_key, path, paragraph),
    )
}
