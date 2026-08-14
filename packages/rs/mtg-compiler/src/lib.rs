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
pub mod harness;
pub mod ir;
pub mod oracle;
pub mod types;

pub use error::{Error, Result};
pub use harness::HarnessMeta;
pub use ir::{Ability, CompileResult, Coverage, Diagnostic, GameLine, PlayLine, IR_VERSION};
pub use oracle::{normalize_oracle, CardFace, CardOracle};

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
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};

    fn fixtures_root() -> PathBuf {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("../../../fixtures/cards");
        path
    }

    fn fixture(card: &str, file: &str) -> String {
        let path = fixtures_root().join(card).join(file);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
    }

    #[test]
    fn validate_captain_america_fixture() {
        let json = fixture("captain-america-super-soldier", "game-line.json");
        validate_json(&json).expect("fixture should validate structurally");
    }

    #[test]
    fn compile_plains_has_play_land() {
        let json = fixture("plains", "oracle.json");
        let card: CardOracle = serde_json::from_str(&json).unwrap();
        let result = compile(&card).unwrap();
        assert_eq!(result.graph.oracle_key, "Plains");
        assert!(!result.graph.play_lines.is_empty());
        assert!(matches!(
            result.graph.play_lines[0],
            PlayLine::PlayLand { .. }
        ));
    }

    #[test]
    fn compile_is_deterministic() {
        let json = fixture("shock", "oracle.json");
        let card: CardOracle = serde_json::from_str(&json).unwrap();
        let a = serde_json::to_value(compile(&card).unwrap().graph).unwrap();
        let b = serde_json::to_value(compile(&card).unwrap().graph).unwrap();
        assert_eq!(
            canonicalize::canonicalize_game_line(a),
            canonicalize::canonicalize_game_line(b)
        );
    }

    #[test]
    fn round_trip_grizzly_bears() {
        let json = fixture("grizzly-bears", "oracle.json");
        let card: CardOracle = serde_json::from_str(&json).unwrap();
        assert!(
            round_trip_ok(&card).unwrap(),
            "grizzly-bears should round-trip"
        );
    }

    #[test]
    fn round_trip_plains() {
        let json = fixture("plains", "oracle.json");
        let card: CardOracle = serde_json::from_str(&json).unwrap();
        assert!(round_trip_ok(&card).unwrap(), "plains should round-trip");
    }

    #[test]
    fn round_trip_shock() {
        let json = fixture("shock", "oracle.json");
        let card: CardOracle = serde_json::from_str(&json).unwrap();
        assert!(round_trip_ok(&card).unwrap(), "shock should round-trip");
    }

    #[test]
    fn golden_harnesses_compile_equal_game_line() {
        let root = fixtures_root();
        let mut checked = 0u32;
        for entry in fs::read_dir(&root).expect("fixtures/cards") {
            let entry = entry.unwrap();
            if !entry.file_type().unwrap().is_dir() {
                continue;
            }
            let meta_path = entry.path().join("meta.json");
            if !meta_path.exists() {
                continue;
            }
            let meta: HarnessMeta =
                serde_json::from_str(&fs::read_to_string(&meta_path).unwrap()).unwrap();
            if !meta.compile_golden {
                continue;
            }
            checked += 1;
            assert_golden(&entry.path(), &meta.id);
        }
        assert!(checked > 0, "expected at least one compileGolden harness");
    }

    fn assert_golden(dir: &Path, id: &str) {
        let oracle: CardOracle =
            serde_json::from_str(&fs::read_to_string(dir.join("oracle.json")).unwrap())
                .unwrap_or_else(|e| panic!("{id} oracle: {e}"));
        let expected: Value =
            serde_json::from_str(&fs::read_to_string(dir.join("game-line.json")).unwrap())
                .unwrap_or_else(|e| panic!("{id} game-line: {e}"));
        let got = serde_json::to_value(compile(&oracle).unwrap().graph).unwrap();
        let exp_c = canonicalize::canonicalize_game_line(expected);
        let got_c = canonicalize::canonicalize_game_line(got);
        assert_eq!(
            got_c,
            exp_c,
            "golden mismatch for harness `{id}`\ngot:\n{}\nexpected:\n{}",
            serde_json::to_string_pretty(&got_c).unwrap(),
            serde_json::to_string_pretty(&exp_c).unwrap()
        );
    }
}
