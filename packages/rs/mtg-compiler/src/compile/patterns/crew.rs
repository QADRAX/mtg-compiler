//! `Crew N` — Vehicle keyword (CR 702.122).

use crate::compile::patterns::{PatternCtx, PatternMatch};
use crate::ir::Ability;

/// Parses `Crew N` (reminder stripped) into a valued keyword ability.
pub fn try_parse(_raw: &str, stripped: &str, _ctx: &PatternCtx<'_>) -> Option<PatternMatch> {
    let lower = stripped.to_ascii_lowercase().trim_end_matches('.').to_string();
    let rest = lower.strip_prefix("crew ")?;
    let n: i64 = rest
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    Some(PatternMatch::abilities(
        "",
        vec![Ability::keyword(format!("crew_{n}"))],
    ))
}

#[cfg(test)]
#[path = "../../../tests_unit/compile/patterns/crew.rs"]
mod tests;

