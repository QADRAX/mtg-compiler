//! Minimal CLI: local compile / validate / fixture helpers (no network).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::{json, Map, Value};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(cmd) = args.next() else {
        usage();
        return ExitCode::from(2);
    };

    match cmd.as_str() {
        "compile" => {
            let Some(path) = args.next() else {
                eprintln!("missing path");
                return ExitCode::from(2);
            };
            run_compile(&path)
        }
        "validate" => {
            let Some(path) = args.next() else {
                eprintln!("missing path");
                return ExitCode::from(2);
            };
            run_validate(&path)
        }
        "decompile" => {
            let Some(path) = args.next() else {
                eprintln!("missing path");
                return ExitCode::from(2);
            };
            run_decompile(&path)
        }
        "round-trip" => {
            let Some(path) = args.next() else {
                eprintln!("missing path");
                return ExitCode::from(2);
            };
            run_round_trip(&path)
        }
        "write-golden" => {
            let Some(slug) = args.next() else {
                eprintln!("Usage: mtg-compiler write-golden <slug|--all>");
                return ExitCode::from(2);
            };
            run_write_golden(&slug)
        }
        "harness-index" => run_harness_index(),
        other => {
            eprintln!("unknown command: {other}");
            usage();
            ExitCode::from(2)
        }
    }
}

fn usage() {
    eprintln!(
        "Usage:\n  mtg-compiler compile <oracle.json>\n  mtg-compiler validate <game-line.json>\n  mtg-compiler decompile <game-line.json>\n  mtg-compiler round-trip <oracle.json>\n  mtg-compiler write-golden <slug|--all>\n  mtg-compiler harness-index\n\nScryfall / corpus: use packages/js/mtg-scryfall (Node scripts)."
    );
}

fn run_compile(path: &str) -> ExitCode {
    let json = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    match mtg_compiler::compile_json(&json) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run_validate(path: &str) -> ExitCode {
    let json = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    match mtg_compiler::validate_json(&json) {
        Ok(()) => {
            eprintln!("ok");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run_decompile(path: &str) -> ExitCode {
    let json = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let graph: mtg_compiler::GameLine = match serde_json::from_str(&json) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    match mtg_compiler::decompile(&graph) {
        Ok(card) => match serde_json::to_string(&card) {
            Ok(out) => {
                println!("{out}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run_round_trip(path: &str) -> ExitCode {
    let json = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let card: mtg_compiler::CardOracle = match serde_json::from_str(&json) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    match mtg_compiler::compile(&card) {
        Ok(compiled) => match mtg_compiler::decompile(&compiled.graph) {
            Ok(back) => {
                let ok = mtg_compiler::normalize_oracle(&back)
                    == mtg_compiler::normalize_oracle(&card);
                let out = json!({
                    "ok": ok,
                    "decompiled": back,
                });
                println!("{out}");
                if ok {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(1)
                }
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run_write_golden(slug: &str) -> ExitCode {
    let root = fixtures_cards_dir();
    let slugs: Vec<String> = if slug == "--all" {
        match fs::read_dir(&root) {
            Ok(rd) => rd
                .flatten()
                .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
                .filter(|e| e.path().join("oracle.json").exists())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect(),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        vec![slug.to_string()]
    };
    for s in slugs {
        let dir = root.join(&s);
        let oracle_path = dir.join("oracle.json");
        let json = match fs::read_to_string(&oracle_path) {
            Ok(j) => j,
            Err(e) => {
                eprintln!("{s}: {e}");
                return ExitCode::FAILURE;
            }
        };
        let card: mtg_compiler::CardOracle = match serde_json::from_str(&json) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("{s}: {e}");
                return ExitCode::FAILURE;
            }
        };
        let result = match mtg_compiler::compile(&card) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{s}: {e}");
                return ExitCode::FAILURE;
            }
        };
        let out = serde_json::to_string_pretty(&result.graph).unwrap() + "\n";
        let path = dir.join("game-line.json");
        if let Err(e) = fs::write(&path, out) {
            eprintln!("{s}: {e}");
            return ExitCode::FAILURE;
        }
        eprintln!("wrote {}", path.display());
    }
    ExitCode::SUCCESS
}

fn run_harness_index() -> ExitCode {
    let root = fixtures_cards_dir();
    let mut by_harness: Map<String, Value> = Map::new();
    let Ok(entries) = fs::read_dir(&root) else {
        eprintln!("missing {}", root.display());
        return ExitCode::FAILURE;
    };
    for entry in entries.flatten() {
        if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            continue;
        }
        let meta_path = entry.path().join("meta.json");
        let Ok(text) = fs::read_to_string(&meta_path) else {
            continue;
        };
        let Ok(meta) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let id_owned = meta
            .get("id")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| entry.file_name().to_string_lossy().into_owned());
        let id = id_owned.as_str();
        if let Some(arr) = meta.get("harnessFor").and_then(|v| v.as_array()) {
            for h in arr {
                if let Some(key) = h.as_str() {
                    by_harness
                        .entry(key.to_string())
                        .or_insert_with(|| json!([]))
                        .as_array_mut()
                        .unwrap()
                        .push(json!(id));
                }
            }
        }
    }
    let out = json!({ "harnessFor": by_harness });
    let out_path = root
        .parent()
        .unwrap_or(root.as_path())
        .join("harness-index.json");
    if let Err(e) = fs::write(
        &out_path,
        serde_json::to_string_pretty(&out).unwrap() + "\n",
    ) {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    eprintln!("wrote {}", out_path.display());
    ExitCode::SUCCESS
}

fn fixtures_cards_dir() -> PathBuf {
    if let Ok(p) = env::var("MTG_COMPILER_FIXTURES") {
        return PathBuf::from(p);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/cards")
}
