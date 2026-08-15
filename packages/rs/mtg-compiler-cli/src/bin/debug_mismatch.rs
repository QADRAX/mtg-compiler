use std::fs;
use std::path::PathBuf;

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/corpora/data/sets/msh/cards.jsonl");
    let text = fs::read_to_string(&root).unwrap();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let raw: serde_json::Value = serde_json::from_str(line).unwrap();
        let Some(card) = mtg_compiler::scryfall_to_oracle(&raw) else {
            continue;
        };
        let report = mtg_compiler::honest_ok(&card).unwrap();
        if !report.reasons.iter().any(|r| r == "round_trip_mismatch") {
            continue;
        }
        let compiled = mtg_compiler::compile(&card).unwrap();
        let deco = mtg_compiler::decompile(&compiled.graph).unwrap();
        let a = mtg_compiler::normalize_oracle(&card);
        let b = mtg_compiler::normalize_oracle(&deco);
        println!("=== {} ===", card.name);
        println!("IN : {:?}", a.oracle_text);
        println!("OUT: {:?}", b.oracle_text);
        println!();
    }
}
