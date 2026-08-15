//! Closed-card gate: fully typed graph + structural decompile equals oracle.

use crate::fixture_status::{classify, FixtureClass};
use crate::ir::{Diagnostic, GameLine};
use crate::oracle::{normalize_oracle, CardOracle};
use crate::{compile, decompile, Result};

/// Why a card is not closed (empty when [`ClosedReport::ok`]).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClosedReason {
    CompileFailed,
    Untyped,
    EmitMismatch,
}

impl ClosedReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CompileFailed => "compile_failed",
            Self::Untyped => "untyped",
            Self::EmitMismatch => "emit_mismatch",
        }
    }
}

/// Single product gate for promotion / corpus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedReport {
    pub ok: bool,
    pub reasons: Vec<ClosedReason>,
    /// Useful compile diagnostics (oracle snippets); empty when ok.
    pub diagnostics: Vec<Diagnostic>,
}

/// Alias kept for call-site migration; same as [`ClosedReport`].
pub type HonestReport = ClosedReport;

impl ClosedReport {
    /// Legacy string reasons (`leftover:unknown`, `round_trip_mismatch`, …) for older tools.
    pub fn reason_codes(&self) -> Vec<String> {
        self.reasons
            .iter()
            .map(|r| r.as_str().to_string())
            .collect()
    }
}

/// No-op: recoverable English fields are gone from the IR.
pub fn strip_recoverable_text(graph: &GameLine) -> GameLine {
    graph.clone()
}

/// Closed promotion gate (shared by CLI and corpus).
pub fn closed_ok(card: &CardOracle) -> Result<ClosedReport> {
    let mut reasons = Vec::new();
    let compiled = match compile(card) {
        Ok(c) => c,
        Err(_) => {
            return Ok(ClosedReport {
                ok: false,
                reasons: vec![ClosedReason::CompileFailed],
                diagnostics: vec![],
            });
        }
    };

    let status = classify(&compiled, false);
    let leftovers = status.leftovers.clone();
    let untyped = matches!(status.class, FixtureClass::Skip) || !leftovers.is_empty();
    if untyped {
        reasons.push(ClosedReason::Untyped);
    }

    let back = decompile(&compiled.graph)?;
    let emit_ok = normalize_oracle(&back) == normalize_oracle(card);
    // Emit mismatch only when the graph is fully typed — otherwise untyped already explains the fail.
    if !emit_ok && !untyped {
        reasons.push(ClosedReason::EmitMismatch);
    }

    let ok = !untyped && emit_ok;
    let diagnostics = if ok {
        vec![]
    } else {
        compiled.diagnostics.clone()
    };

    Ok(ClosedReport {
        ok,
        reasons,
        diagnostics,
    })
}

/// Alias of [`closed_ok`].
pub fn honest_ok(card: &CardOracle) -> Result<ClosedReport> {
    closed_ok(card)
}

#[cfg(test)]
#[path = "../tests_unit/honest.rs"]
mod tests;
