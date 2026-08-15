//! One-shot: cargo run -p mtg-compiler-cli --bin honest-hist (dev helper)

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let set = env::args().nth(1).unwrap_or_else(|| "msh".into());
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/corpora/data/sets");
    let cache = root.join(&set).join("cards.jsonl");
    let text = fs::read_to_string(&cache).expect("cache");
    let mut reasons: BTreeMap<String, u32> = BTreeMap::new();
    let mut ok = 0u32;
    let mut n = 0u32;
    let mut emitter_only = 0u32;
    let mut leftover_only = 0u32;
    let mut both = 0u32;
    let mut mismatch = 0u32;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        n += 1;
        let raw: serde_json::Value = serde_json::from_str(line).unwrap();
        let Some(card) = mtg_compiler::scryfall_to_oracle(&raw) else {
            continue;
        };
        let report = mtg_compiler::honest_ok(&card).unwrap();
        if report.ok {
            ok += 1;
            continue;
        }
        let has_rec = report
            .reasons
            .iter()
            .any(|r| r == "recoverable_text_required");
        let has_left = report.reasons.iter().any(|r| r.starts_with("leftover:"));
        let has_mm = report.reasons.iter().any(|r| r == "round_trip_mismatch");
        if has_mm {
            mismatch += 1;
        } else if has_rec && !has_left {
            emitter_only += 1;
        } else if has_left && !has_rec {
            leftover_only += 1;
        } else if has_rec && has_left {
            both += 1;
        }
        let mut keys = std::collections::BTreeSet::new();
        for r in &report.reasons {
            if let Some(rest) = r.strip_prefix("leftover:") {
                keys.insert(format!("leftover:{rest}"));
            } else {
                keys.insert(r.clone());
            }
        }
        if keys.is_empty() {
            keys.insert("unknown".into());
        }
        for k in keys {
            *reasons.entry(k).or_default() += 1;
        }
    }
    println!("set={set} cards={n} honestOk={ok}");
    println!("buckets emitter_only={emitter_only} leftover_only={leftover_only} both={both} mismatch={mismatch}");
    let mut v: Vec<_> = reasons.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (k, c) in v {
        println!("{c}\t{k}");
    }
}
