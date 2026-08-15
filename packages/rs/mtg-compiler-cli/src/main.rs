//! Minimal CLI: local compile / validate / fixture helpers (no network).

mod fixtures;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::{json, Map, Value};

use fixtures::Flags;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(cmd) = args.next() else {
        usage();
        return ExitCode::from(2);
    };

    if cmd == "--help" || cmd == "-h" {
        usage();
        return ExitCode::SUCCESS;
    }

    let flags = fixtures::parse_flags(args);

    match cmd.as_str() {
        "compile" => run_with_path("compile", flags, help_compile, run_compile),
        "validate" => run_with_path("validate", flags, help_validate, run_validate),
        "decompile" => run_with_path("decompile", flags, help_decompile, run_decompile),
        "round-trip" => run_with_path("round-trip", flags, help_round_trip, run_round_trip),
        "write-golden" => fixtures::run_write_golden(fixtures_cards_dir(), flags),
        "fixture-status" => fixtures::run_status(fixtures_cards_dir(), flags),
        "snapshot-candidates" => fixtures::run_snapshot_candidates(fixtures_cards_dir(), flags),
        "promote-golden" => fixtures::run_promote_golden(fixtures_cards_dir(), flags),
        "promote-set" => fixtures::run_promote_set(fixtures_cards_dir(), flags),
        "check-baseline" => fixtures::run_check_baseline(fixtures_cards_dir(), flags),
        "harness-index" => run_harness_index(flags),
        other => {
            eprintln!("unknown command: {other}");
            usage();
            ExitCode::from(2)
        }
    }
}

fn usage() {
    eprintln!(
        "\
Usage:
  mtg-compiler <command> [options]

Commands:
  compile <oracle.json>
  validate <game-line.json>
  decompile <game-line.json>
  round-trip <oracle.json>
  fixture-status [--json]
  snapshot-candidates [--dry-run]
  promote-golden <slug> [<slug>...] [--dry-run]
  promote-set <setCode> [--dry-run]
  check-baseline <setCode>
  write-golden <slug>
  harness-index

Run `mtg-compiler <command> --help` for examples.
Scryfall / corpus: packages/js/mtg-scryfall (Node scripts)."
    );
}

fn help_compile() {
    eprintln!(
        "\
Usage:
  mtg-compiler compile <oracle.json>

Compile Oracle JSON to a GameLine tree (stdout).

  Examples:
  mtg-compiler compile fixtures/cards/core/shock/oracle.json"
    );
}

fn help_validate() {
    eprintln!(
        "\
Usage:
  mtg-compiler validate <game-line.json>

Structural check for irVersion / playLines.

Examples:
  mtg-compiler validate fixtures/cards/alien-invasion/game-line.json"
    );
}

fn help_decompile() {
    eprintln!(
        "\
Usage:
  mtg-compiler decompile <game-line.json>

Decompile a GameLine toward CardOracle fields (stdout).

Examples:
  mtg-compiler decompile fixtures/cards/alien-invasion/game-line.json"
    );
}

fn help_round_trip() {
    eprintln!(
        "\
Usage:
  mtg-compiler round-trip <oracle.json>

Compile then decompile; print ok + decompiled JSON.

Examples:
  mtg-compiler round-trip fixtures/cards/shock/oracle.json"
    );
}

fn help_harness_index() {
    eprintln!(
        "\
Usage:
  mtg-compiler harness-index

Rewrite fixtures/harness-index.json from meta.json harnessFor arrays.

Examples:
  mtg-compiler harness-index"
    );
}

fn run_with_path(
    cmd: &str,
    flags: Flags,
    help: fn(),
    run: fn(&str) -> ExitCode,
) -> ExitCode {
    if let Some(c) = fixtures::reject_unknown(cmd, &flags) {
        return c;
    }
    if flags.help {
        help();
        return ExitCode::SUCCESS;
    }
    let Some(path) = flags.rest.first() else {
        eprintln!("Error: missing path.\n  mtg-compiler {cmd} <file.json>\n  mtg-compiler {cmd} --help");
        return ExitCode::from(2);
    };
    if flags.rest.len() > 1 {
        eprintln!("Error: unexpected argument {}.\n  mtg-compiler {cmd} --help", flags.rest[1]);
        return ExitCode::from(2);
    }
    run(path)
}

fn run_compile(path: &str) -> ExitCode {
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
        Ok(result) => {
            let honest = match mtg_compiler::honest_ok(&card) {
                Ok(h) => h,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            let mut out = match serde_json::to_value(&result) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            if let Some(obj) = out.as_object_mut() {
                obj.insert("closedOk".into(), json!(honest.ok));
                obj.insert("closedReasons".into(), json!(honest.reasons));
                // Compat aliases for older corpus scripts.
                obj.insert("honestOk".into(), json!(honest.ok));
                obj.insert(
                    "honestFailReasons".into(),
                    json!(honest.reason_codes()),
                );
                // Single diagnostics list: clear duplicate on graph.
                if let Some(graph) = obj.get_mut("graph").and_then(|g| g.as_object_mut()) {
                    graph.remove("diagnostics");
                }
            }
            match serde_json::to_string(&out) {
                Ok(s) => {
                    println!("{s}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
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

fn run_harness_index(flags: Flags) -> ExitCode {
    if let Some(c) = fixtures::reject_unknown("harness-index", &flags) {
        return c;
    }
    if flags.help {
        help_harness_index();
        return ExitCode::SUCCESS;
    }
    if !flags.rest.is_empty() {
        eprintln!(
            "Error: unexpected argument {}.\n  mtg-compiler harness-index --help",
            flags.rest[0]
        );
        return ExitCode::from(2);
    }
    let root = fixtures_cards_dir();
    let mut by_harness: Map<String, Value> = Map::new();
    let fixtures = match mtg_compiler::discover_fixtures(&root) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("discover {}: {e}", root.display());
            return ExitCode::FAILURE;
        }
    };
    for fx in fixtures {
        let meta_path = fx.path.join("meta.json");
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
            .unwrap_or_else(|| fx.slug.clone());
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
