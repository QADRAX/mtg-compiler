use super::*;
use std::fs;
use std::path::{Path, PathBuf};

fn fixtures_root() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("../../../fixtures/cards");
    path
}

fn fixture(card: &str, file: &str) -> String {
    let dir = find_fixture(&fixtures_root(), card).unwrap_or_else(|e| panic!("{card}: {e}"));
    fs::read_to_string(dir.path.join(file)).unwrap_or_else(|e| panic!("read {}: {e}", dir.path.display()))
}

#[test]
fn validate_alien_invasion_fixture() {
    let json = fixture("alien-invasion", "game-line.json");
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
fn round_trip_alien_invasion() {
    let json = fixture("alien-invasion", "oracle.json");
    let card: CardOracle = serde_json::from_str(&json).unwrap();
    assert!(
        round_trip_ok(&card).unwrap(),
        "alien-invasion should round-trip from typed tree only"
    );
}

#[test]
fn golden_harnesses_compile_equal_game_line() {
    let root = fixtures_root();
    let mut checked = 0u32;
    for fx in discover_fixtures(&root).expect("fixtures/cards") {
        let meta_path = fx.path.join("meta.json");
        if !meta_path.exists() {
            continue;
        }
        let meta: HarnessMeta =
            serde_json::from_str(&fs::read_to_string(&meta_path).unwrap()).unwrap();
        if !meta.compile_golden {
            continue;
        }
        checked += 1;
        assert_golden(&fx.path, &meta.id);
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
