//! One-shot Task 5 helper: rewrite goldens, demote if Unknown or not honest.
//!
//! ```text
//! cargo run -q -p mtg-compiler-cli --bin retype-goldens
//! ```

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use mtg_compiler::ir::Effect;
use mtg_compiler::{
    discover_fixtures, honest_ok, leftovers, Ability, CardOracle, GameLine, HarnessMeta,
};
use serde_json::{json, Value};

fn main() -> ExitCode {
    let cards_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/cards");
    let fixtures = match discover_fixtures(&cards_root) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("discover {}: {e}", cards_root.display());
            return ExitCode::FAILURE;
        }
    };

    let mut goldens = Vec::new();
    for fx in &fixtures {
        let meta_path = fx.path.join("meta.json");
        let Ok(text) = fs::read_to_string(&meta_path) else {
            continue;
        };
        let Ok(meta) = serde_json::from_str::<HarnessMeta>(&text) else {
            continue;
        };
        if meta.compile_golden {
            goldens.push((fx.slug.clone(), fx.path.clone(), meta_path));
        }
    }

    eprintln!("goldens found: {}", goldens.len());
    let mut kept = 0u32;
    let mut demoted = 0u32;
    let mut write_fail = 0u32;

    for (slug, dir, meta_path) in &goldens {
        if let Err(e) = write_game_line(dir) {
            eprintln!("WRITE_FAIL  {slug}: {e}");
            write_fail += 1;
            // Still demote — stale English golden is worse than skip.
            if let Err(e) = set_compile_golden(meta_path, false) {
                eprintln!("DEMOTE_FAIL {slug}: {e}");
            } else {
                demoted += 1;
                eprintln!("demoted    {slug} (write failed)");
            }
            continue;
        }

        let oracle_path = dir.join("oracle.json");
        let card: CardOracle = match fs::read_to_string(&oracle_path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
        {
            Some(c) => c,
            None => {
                eprintln!("READ_FAIL  {slug}");
                let _ = set_compile_golden(meta_path, false);
                demoted += 1;
                continue;
            }
        };

        let compiled = match mtg_compiler::compile(&card) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("COMPILE_FAIL {slug}: {e}");
                let _ = set_compile_golden(meta_path, false);
                demoted += 1;
                continue;
            }
        };

        let has_unknown = graph_has_unknown(&compiled.graph)
            || leftovers(&compiled).iter().any(|s| s == "unknown");
        let honest = honest_ok(&card).map(|r| r.ok).unwrap_or(false);

        if has_unknown || !honest {
            if let Err(e) = set_compile_golden(meta_path, false) {
                eprintln!("DEMOTE_FAIL {slug}: {e}");
                write_fail += 1;
                continue;
            }
            demoted += 1;
            let why = match (has_unknown, honest) {
                (true, false) => "unknown+dishonest",
                (true, true) => "unknown",
                (false, false) => "dishonest",
                (false, true) => unreachable!(),
            };
            eprintln!("demoted    {slug} ({why})");
        } else {
            kept += 1;
            eprintln!("kept       {slug}");
        }
    }

    eprintln!(
        "done kept={kept} demoted={demoted} write_fail={write_fail} total={}",
        goldens.len()
    );
    ExitCode::SUCCESS
}

fn write_game_line(dir: &Path) -> Result<(), String> {
    let oracle_path = dir.join("oracle.json");
    let json = fs::read_to_string(&oracle_path).map_err(|e| e.to_string())?;
    let card: CardOracle = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let result = mtg_compiler::compile(&card).map_err(|e| e.to_string())?;
    let out = serde_json::to_string_pretty(&result.graph).map_err(|e| e.to_string())? + "\n";
    fs::write(dir.join("game-line.json"), out).map_err(|e| e.to_string())?;
    Ok(())
}

fn set_compile_golden(meta_path: &Path, value: bool) -> Result<(), String> {
    let text = fs::read_to_string(meta_path).map_err(|e| e.to_string())?;
    let mut v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let obj = v
        .as_object_mut()
        .ok_or_else(|| "meta.json must be an object".to_string())?;
    obj.insert("compileGolden".into(), json!(value));
    fs::write(
        meta_path,
        serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn graph_has_unknown(graph: &GameLine) -> bool {
    for pl in &graph.play_lines {
        for ab in pl.ability_slice() {
            if ability_has_unknown(ab) {
                return true;
            }
        }
    }
    false
}

fn ability_has_unknown(ab: &Ability) -> bool {
    match ab {
        Ability::Unknown => true,
        Ability::SpellAbility { effects, modal, .. } => {
            effects_have_unknown(effects.as_deref().unwrap_or(&[]))
                || modal
                    .as_ref()
                    .is_some_and(|m| m.modes.iter().any(|mo| effects_have_unknown(&mo.effects)))
        }
        Ability::ActivatedAbility { effects, .. } => {
            effects_have_unknown(effects.as_deref().unwrap_or(&[]))
        }
        Ability::TriggeredAbility { effects, modal, .. } => {
            effects_have_unknown(effects)
                || modal
                    .as_ref()
                    .is_some_and(|m| m.modes.iter().any(|mo| effects_have_unknown(&mo.effects)))
        }
        Ability::StaticAbility { effects, .. }
        | Ability::ReplacementEffect { effects, .. }
        | Ability::SagaChapter { effects, .. } => effects_have_unknown(effects),
        Ability::KeywordAbility { .. } | Ability::KeywordAbilities { .. } => false,
    }
}

fn effects_have_unknown(effects: &[Effect]) -> bool {
    for e in effects {
        match e {
            Effect::Unknown => return true,
            Effect::Conditional { effects, .. }
            | Effect::DelayedTrigger { effects, .. }
            | Effect::IfCast { effects, .. } => {
                if effects_have_unknown(effects) {
                    return true;
                }
            }
            Effect::ChooseOne { arms } => {
                if arms.iter().any(|arm| effects_have_unknown(arm)) {
                    return true;
                }
            }
            Effect::GrantAbility { abilities, .. } => {
                if abilities.iter().any(ability_has_unknown) {
                    return true;
                }
            }
            Effect::CreateToken {
                token_blueprint: Some(bp),
                ..
            } => {
                if bp.abilities.iter().any(ability_has_unknown) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}
