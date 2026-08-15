//! Honest golden gate: round-trip without recoverable English.

use crate::fixture_status::{classify, FixtureClass};
use crate::ir::GameLine;
use crate::oracle::{normalize_oracle, CardOracle};
use crate::{compile, decompile, validate, Result};

/// Result of evaluating the honest promotion gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HonestReport {
    pub ok: bool,
    pub round_trip_ok: bool,
    pub validate_ok: bool,
    pub leftovers: Vec<String>,
    pub reasons: Vec<String>,
}

/// No-op: recoverable English fields are gone from the IR.
pub fn strip_recoverable_text(graph: &GameLine) -> GameLine {
    graph.clone()
}

/// Honest promotion gate (shared by CLI and corpus).
pub fn honest_ok(card: &CardOracle) -> Result<HonestReport> {
    let mut reasons = Vec::new();
    let compiled = match compile(card) {
        Ok(c) => c,
        Err(e) => {
            return Ok(HonestReport {
                ok: false,
                round_trip_ok: false,
                validate_ok: false,
                leftovers: vec![],
                reasons: vec![format!("compile:{e}")],
            });
        }
    };

    let validate_ok = validate(&compiled.graph).is_ok();
    if !validate_ok {
        reasons.push("validate_failed".into());
    }

    let back = decompile(&compiled.graph)?;
    let round_trip_ok = normalize_oracle(&back) == normalize_oracle(card);
    if !round_trip_ok {
        reasons.push("round_trip_mismatch".into());
    }

    let status = classify(&compiled, false);
    let leftovers = status.leftovers.clone();
    if matches!(status.class, FixtureClass::Skip) {
        for l in &leftovers {
            reasons.push(format!("leftover:{l}"));
        }
    }

    // Structural RT only — no strip-echo path.
    let ok = validate_ok && round_trip_ok && leftovers.is_empty();

    Ok(HonestReport {
        ok,
        round_trip_ok,
        validate_ok,
        leftovers,
        reasons,
    })
}

#[cfg(test)]
#[path = "../tests_unit/honest.rs"]
mod tests;
