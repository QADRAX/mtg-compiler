//! MTG compiler core: deterministic `CardOracle` ↔ `GameLine` trees.
//!
//! Facades (WASM, CLI, future napi/FFI) should call these APIs rather than
//! reimplementing templates. IR shapes follow repo `schema/` JSON Schema.

#![deny(warnings)]

use serde_json::Value;

pub mod canonicalize;
pub mod compile;
pub mod decompile;
pub mod error;
pub mod fixture_paths;
pub mod fixture_status;
pub mod harness;
pub mod honest;
pub mod ir;
pub mod lexicon;
pub mod np;
pub mod oracle;
pub mod types;

pub use error::{Error, Result};
pub use fixture_paths::{discover_fixtures, find_fixture, FixtureDir};
pub use fixture_status::{classify, leftovers, FixtureClass, FixtureStatus};
pub use harness::HarnessMeta;
pub use honest::{
    closed_ok, honest_ok, strip_recoverable_text, ClosedReason, ClosedReport, HonestReport,
};
pub use ir::{Ability, CompileResult, Coverage, Diagnostic, GameLine, PlayLine, IR_VERSION};
pub use oracle::{normalize_oracle, scryfall_to_oracle, slugify, CardFace, CardOracle};

/// Compiles Oracle card data into a typed GameLine tree via pattern registry.
pub fn compile(card: &CardOracle) -> Result<CompileResult> {
    compile::compile(card)
}

/// Validates a GameLine document (structural checks for irVersion / playLines).
pub fn validate(graph: &GameLine) -> Result<()> {
    if graph.ir_version != IR_VERSION {
        return Err(Error::UnsupportedIrVersion {
            found: graph.ir_version.clone(),
            expected: IR_VERSION,
        });
    }
    if graph.play_lines.is_empty() {
        return Err(Error::InvalidGraph(
            "playLines must contain at least one entry".into(),
        ));
    }
    Ok(())
}

/// Decompiles a GameLine back toward CardOracle fields.
pub fn decompile(graph: &GameLine) -> Result<CardOracle> {
    decompile::decompile(graph)
}

/// Full-card round-trip: normalize(decompile(compile(card))) == normalize(card).
pub fn round_trip_ok(card: &CardOracle) -> Result<bool> {
    let compiled = compile(card)?;
    let back = decompile(&compiled.graph)?;
    Ok(normalize_oracle(&back) == normalize_oracle(card))
}

/// JSON helpers for polyglot facades (WASM / FFI).
pub fn compile_json(oracle_json: &str) -> Result<String> {
    let card: CardOracle = serde_json::from_str(oracle_json)?;
    let result = compile(&card)?;
    Ok(serde_json::to_string(&result)?)
}

/// Validates a GameLine JSON document structurally.
pub fn validate_json(game_line_json: &str) -> Result<()> {
    let graph: GameLine = serde_json::from_str(game_line_json)?;
    validate(&graph)
}

/// Parses arbitrary JSON (escape hatch while types are still growing).
pub fn parse_value(json: &str) -> Result<Value> {
    Ok(serde_json::from_str(json)?)
}

#[cfg(test)]
#[path = "../tests_unit/lib.rs"]
mod tests;

