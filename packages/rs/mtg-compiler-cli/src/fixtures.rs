//! Fixture class commands: status, snapshot candidates, promote golden.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{json, Value};

use mtg_compiler::{classify, CardOracle, FixtureClass, HarnessMeta};

pub struct Flags {
    pub json: bool,
    pub dry_run: bool,
    pub help: bool,
    pub rest: Vec<String>,
    pub unknown: Vec<String>,
}

pub fn parse_flags(args: impl Iterator<Item = String>) -> Flags {
    let mut flags = Flags {
        json: false,
        dry_run: false,
        help: false,
        rest: Vec::new(),
        unknown: Vec::new(),
    };
    for a in args {
        match a.as_str() {
            "--json" => flags.json = true,
            "--dry-run" => flags.dry_run = true,
            "--help" | "-h" => flags.help = true,
            "--all" => flags.rest.push(a),
            s if s.starts_with('-') => flags.unknown.push(a),
            _ => flags.rest.push(a),
        }
    }
    flags
}

pub fn reject_unknown(cmd: &str, flags: &Flags) -> Option<ExitCode> {
    if flags.unknown.is_empty() {
        return None;
    }
    eprintln!(
        "Error: unknown flag {}.\n  mtg-compiler {cmd} --help",
        flags.unknown[0]
    );
    Some(ExitCode::from(2))
}

pub fn help_fixture_status() {
    eprintln!(
        "\
Usage:
  mtg-compiler fixture-status [--json]

Classify every fixtures/cards/* harness:
  golden     compileGolden true (model freeze; may be stale)
  candidate  vocab closed, no swallowed sentences
  skip       leftover: opaque_effect, raw_clause, clause, swallowed, unknown keyword

Does not write files.

Examples:
  mtg-compiler fixture-status
  mtg-compiler fixture-status --json"
    );
}

pub fn help_snapshot_candidates() {
    eprintln!(
        "\
Usage:
  mtg-compiler snapshot-candidates [--dry-run]

Write game-line.json for CANDIDATE fixtures only.
Does not set compileGolden (that is promote-golden).
Skips golden and skip classes.

Examples:
  mtg-compiler snapshot-candidates --dry-run
  mtg-compiler snapshot-candidates"
    );
}

pub fn help_promote_golden() {
    eprintln!(
        "\
Usage:
  mtg-compiler promote-golden <slug> [<slug>...] [--dry-run]

Write game-line.json and set compileGolden true.
Refuses SKIP leftovers. Golden is an explicit list, never --all.

Examples:
  mtg-compiler promote-golden shock --dry-run
  mtg-compiler promote-golden shock plains grizzly-bears
  mtg-compiler fixture-status --json"
    );
}

pub fn help_write_golden() {
    eprintln!(
        "\
Usage:
  mtg-compiler write-golden <slug>

Write game-line.json for one slug. Does not set compileGolden.
write-golden --all is disabled (it froze dishonest trees).

  Examples:
  mtg-compiler write-golden alien-invasion
  mtg-compiler snapshot-candidates
  mtg-compiler promote-golden shock"
    );
}

pub fn help_promote_set() {
    eprintln!(
        "\
Usage:
  mtg-compiler promote-set <setCode> [--dry-run]

Promote every honestOk card from the set cache into
fixtures/cards/sets/<setCode>/<slug>/ with compileGolden true.

Requires fixtures/corpora/data/sets/<setCode>/cards.jsonl
(run: node packages/js/mtg-scryfall/scripts/corpus.mjs --set <setCode>).

Examples:
  mtg-compiler promote-set msh --dry-run
  mtg-compiler promote-set msh"
    );
}

pub fn help_check_baseline() {
    eprintln!(
        "\
Usage:
  mtg-compiler check-baseline <setCode>

Fail if live honestOk or goldenCount is below
fixtures/corpora/baselines/<setCode>.json.

Examples:
  mtg-compiler check-baseline msh"
    );
}

struct Row {
    slug: String,
    compile_golden: bool,
    class: FixtureClass,
    leftovers: Vec<String>,
}

fn load_rows(root: &Path) -> Result<Vec<Row>, String> {
    let fixtures = mtg_compiler::discover_fixtures(root)
        .map_err(|e| format!("discover {}: {e}", root.display()))?;
    let mut rows = Vec::new();
    for fx in fixtures {
        if !fx.path.join("meta.json").exists() {
            continue;
        }
        match classify_dir(&fx.path) {
            Ok(row) => rows.push(row),
            Err(e) => {
                rows.push(Row {
                    slug: fx.slug,
                    compile_golden: false,
                    class: FixtureClass::Skip,
                    leftovers: vec![format!("compile_error:{e}")],
                });
            }
        }
    }
    rows.sort_by(|a, b| a.slug.cmp(&b.slug));
    Ok(rows)
}

fn classify_dir(dir: &Path) -> Result<Row, String> {
    let slug = dir
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let meta_text =
        fs::read_to_string(dir.join("meta.json")).map_err(|e| format!("meta.json: {e}"))?;
    let meta: HarnessMeta =
        serde_json::from_str(&meta_text).map_err(|e| format!("meta.json: {e}"))?;
    let oracle_text =
        fs::read_to_string(dir.join("oracle.json")).map_err(|e| format!("oracle.json: {e}"))?;
    let card: CardOracle =
        serde_json::from_str(&oracle_text).map_err(|e| format!("oracle.json: {e}"))?;
    let compiled = mtg_compiler::compile(&card).map_err(|e| e.to_string())?;
    let st = classify(&compiled, meta.compile_golden);
    Ok(Row {
        slug,
        compile_golden: meta.compile_golden,
        class: st.class,
        leftovers: st.leftovers,
    })
}

pub fn run_status(root: PathBuf, flags: Flags) -> ExitCode {
    if let Some(c) = reject_unknown("fixture-status", &flags) {
        return c;
    }
    if flags.help {
        help_fixture_status();
        return ExitCode::SUCCESS;
    }
    if !flags.rest.is_empty() {
        eprintln!(
            "Error: unexpected argument {}.\n  mtg-compiler fixture-status --help",
            flags.rest[0]
        );
        return ExitCode::from(2);
    }
    let rows = match load_rows(&root) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    if flags.json {
        print_status_json(&rows);
    } else {
        print_status_text(&rows);
    }
    ExitCode::SUCCESS
}

fn print_status_json(rows: &[Row]) {
    let mut golden = 0u32;
    let mut candidate = 0u32;
    let mut skip = 0u32;
    let mut fixtures = Vec::new();
    for r in rows {
        match &r.class {
            FixtureClass::Golden { .. } => golden += 1,
            FixtureClass::Candidate => candidate += 1,
            FixtureClass::Skip => skip += 1,
        }
        let stale = match r.class {
            FixtureClass::Golden { stale } => Some(stale),
            _ => None,
        };
        fixtures.push(json!({
            "slug": r.slug,
            "class": r.class.label(),
            "stale": stale,
            "leftovers": r.leftovers,
            "compileGolden": r.compile_golden,
        }));
    }
    let out = json!({
        "counts": { "golden": golden, "candidate": candidate, "skip": skip },
        "fixtures": fixtures,
    });
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}

fn print_status_text(rows: &[Row]) {
    let mut golden: Vec<&Row> = Vec::new();
    let mut candidate: Vec<&Row> = Vec::new();
    let mut skip: Vec<&Row> = Vec::new();
    for r in rows {
        match r.class {
            FixtureClass::Golden { .. } => golden.push(r),
            FixtureClass::Candidate => candidate.push(r),
            FixtureClass::Skip => skip.push(r),
        }
    }
    eprintln!(
        "golden     {}\ncandidate  {}\nskip       {}",
        golden.len(),
        candidate.len(),
        skip.len()
    );
    print_group("golden", &golden);
    print_group("candidate", &candidate);
    print_group("skip", &skip);
}

fn print_group(label: &str, rows: &[&Row]) {
    if rows.is_empty() {
        return;
    }
    println!("{label}");
    for r in rows {
        let stale = matches!(r.class, FixtureClass::Golden { stale: true });
        if r.leftovers.is_empty() && !stale {
            println!("  {}", r.slug);
        } else {
            let mut bits = Vec::new();
            if stale {
                bits.push("stale".to_string());
            }
            bits.extend(r.leftovers.iter().cloned());
            println!("  {}  {}", r.slug, bits.join(", "));
        }
    }
}

pub fn run_snapshot_candidates(root: PathBuf, flags: Flags) -> ExitCode {
    if let Some(c) = reject_unknown("snapshot-candidates", &flags) {
        return c;
    }
    if flags.help {
        help_snapshot_candidates();
        return ExitCode::SUCCESS;
    }
    if !flags.rest.is_empty() {
        eprintln!(
            "Error: unexpected argument {}.\n  mtg-compiler snapshot-candidates --help",
            flags.rest[0]
        );
        return ExitCode::from(2);
    }
    let rows = match load_rows(&root) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut would = Vec::new();
    let mut skip_n = 0u32;
    let mut golden_n = 0u32;
    for r in &rows {
        match r.class {
            FixtureClass::Candidate => would.push(r.slug.clone()),
            FixtureClass::Skip => skip_n += 1,
            FixtureClass::Golden { .. } => golden_n += 1,
        }
    }
    if flags.dry_run {
        for s in &would {
            println!("would write  {s}");
        }
        eprintln!(
            "would write {}  skipped skip={skip_n} golden={golden_n}",
            would.len()
        );
        return ExitCode::SUCCESS;
    }
    for s in &would {
        let fx = match mtg_compiler::find_fixture(&root, s) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("{s}: {e}");
                return ExitCode::FAILURE;
            }
        };
        if let Err(e) = write_game_line(&fx.path) {
            eprintln!("{s}: {e}");
            return ExitCode::FAILURE;
        }
        println!("wrote  {s}");
    }
    eprintln!(
        "wrote {}  skipped skip={skip_n} golden={golden_n}",
        would.len()
    );
    ExitCode::SUCCESS
}

pub fn run_promote_golden(root: PathBuf, flags: Flags) -> ExitCode {
    if let Some(c) = reject_unknown("promote-golden", &flags) {
        return c;
    }
    if flags.help {
        help_promote_golden();
        return ExitCode::SUCCESS;
    }
    if flags.rest.is_empty() {
        eprintln!(
            "Error: No slug specified.\n  mtg-compiler promote-golden <slug> [<slug>...]\n  List classes: mtg-compiler fixture-status --json"
        );
        return ExitCode::from(2);
    }
    let mut rows = Vec::new();
    for slug in &flags.rest {
        let fx = match mtg_compiler::find_fixture(&root, slug) {
            Ok(f) => f,
            Err(_) => {
                eprintln!(
                    "Error: missing fixture {slug}.\n  List classes: mtg-compiler fixture-status --json"
                );
                return ExitCode::from(2);
            }
        };
        match classify_dir(&fx.path) {
            Ok(row) => rows.push((fx.path.clone(), row)),
            Err(e) => {
                eprintln!("Error: {slug}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    let mut blocked = false;
    for (_, r) in &rows {
        if matches!(r.class, FixtureClass::Skip) {
            eprintln!(
                "Error: {} is skip (leftovers: {}).\n  Review the tree, then retry.\n  mtg-compiler fixture-status --json",
                r.slug,
                r.leftovers.join(", ")
            );
            blocked = true;
        }
    }
    if blocked {
        return ExitCode::from(2);
    }
    if flags.dry_run {
        for (_, r) in &rows {
            println!("would promote  {}", r.slug);
        }
        return ExitCode::SUCCESS;
    }
    for (dir, r) in &rows {
        if let Err(e) = write_game_line(dir) {
            eprintln!("{}: {e}", r.slug);
            return ExitCode::FAILURE;
        }
        if let Err(e) = set_compile_golden(&dir.join("meta.json")) {
            eprintln!("{}: {e}", r.slug);
            return ExitCode::FAILURE;
        }
        println!("promoted  {}", r.slug);
    }
    ExitCode::SUCCESS
}

pub fn run_write_golden(root: PathBuf, flags: Flags) -> ExitCode {
    if let Some(c) = reject_unknown("write-golden", &flags) {
        return c;
    }
    if flags.help {
        help_write_golden();
        return ExitCode::SUCCESS;
    }
    let Some(slug) = flags.rest.first() else {
        eprintln!(
            "Error: No slug specified.\n  mtg-compiler write-golden <slug>\n  Bulk candidates: mtg-compiler snapshot-candidates"
        );
        return ExitCode::from(2);
    };
    if slug == "--all" || flags.rest.iter().any(|s| s == "--all") {
        eprintln!(
            "Error: write-golden --all is disabled.\n  Preview classes:   mtg-compiler fixture-status\n  Snapshot only:     mtg-compiler snapshot-candidates\n  Freeze as golden:  mtg-compiler promote-golden <slug> [<slug>...]"
        );
        return ExitCode::from(2);
    }
    if flags.rest.len() > 1 {
        eprintln!(
            "Error: write-golden takes one slug.\n  mtg-compiler write-golden <slug>"
        );
        return ExitCode::from(2);
    }
    let dir = match mtg_compiler::find_fixture(&root, slug) {
        Ok(f) => f.path,
        Err(_) => {
            eprintln!(
                "Error: missing fixture {slug}.\n  List classes: mtg-compiler fixture-status --json"
            );
            return ExitCode::from(2);
        }
    };
    if flags.dry_run {
        println!("would write  {slug}");
        return ExitCode::SUCCESS;
    }
    if let Err(e) = write_game_line(&dir) {
        eprintln!("{slug}: {e}");
        return ExitCode::FAILURE;
    }
    eprintln!("wrote {}", dir.join("game-line.json").display());
    ExitCode::SUCCESS
}

fn write_game_line(dir: &Path) -> Result<(), String> {
    let oracle_path = dir.join("oracle.json");
    let json = fs::read_to_string(&oracle_path).map_err(|e| e.to_string())?;
    let card: CardOracle = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let result = mtg_compiler::compile(&card).map_err(|e| e.to_string())?;
    let out = serde_json::to_string_pretty(&result.graph).map_err(|e| e.to_string())? + "\n";
    let path = dir.join("game-line.json");
    fs::write(&path, out).map_err(|e| e.to_string())?;
    Ok(())
}

fn set_compile_golden(meta_path: &Path) -> Result<(), String> {
    let text = fs::read_to_string(meta_path).map_err(|e| e.to_string())?;
    let mut value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let obj = value
        .as_object_mut()
        .ok_or_else(|| "meta.json must be an object".to_string())?;
    obj.insert("compileGolden".into(), json!(true));
    fs::write(
        meta_path,
        serde_json::to_string_pretty(&value).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn corpora_sets_dir(cards_root: &Path) -> PathBuf {
    cards_root
        .parent()
        .unwrap_or(cards_root)
        .join("corpora")
        .join("data")
        .join("sets")
}

fn baselines_dir(cards_root: &Path) -> PathBuf {
    cards_root
        .parent()
        .unwrap_or(cards_root)
        .join("corpora")
        .join("baselines")
}

fn rebuild_harness_index(cards_root: &Path) -> Result<(), String> {
    let fixtures =
        mtg_compiler::discover_fixtures(cards_root).map_err(|e| e.to_string())?;
    let mut by_harness: serde_json::Map<String, Value> = serde_json::Map::new();
    for fx in fixtures {
        let meta_path = fx.path.join("meta.json");
        let Ok(text) = fs::read_to_string(&meta_path) else {
            continue;
        };
        let Ok(meta) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let id = meta
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or(fx.slug.as_str())
            .to_string();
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
    let out_path = cards_root
        .parent()
        .unwrap_or(cards_root)
        .join("harness-index.json");
    fs::write(
        &out_path,
        serde_json::to_string_pretty(&out).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| e.to_string())?;
    eprintln!("wrote {}", out_path.display());
    Ok(())
}

fn write_set_baseline(
    cards_root: &Path,
    set_code: &str,
    cards: u32,
    honest_ok: u32,
    golden_count: u32,
) -> Result<(), String> {
    let dir = baselines_dir(cards_root);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{set_code}.json"));
    let body = json!({
        "setCode": set_code,
        "cards": cards,
        "closedOk": honest_ok,
        "honestOk": honest_ok,
        "goldenCount": golden_count,
        "pinnedAt": iso8601_now(),
    });
    fs::write(
        &path,
        serde_json::to_string_pretty(&body).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| e.to_string())?;
    eprintln!("wrote {}", path.display());
    Ok(())
}

fn iso8601_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

pub fn run_promote_set(root: PathBuf, flags: Flags) -> ExitCode {
    if let Some(c) = reject_unknown("promote-set", &flags) {
        return c;
    }
    if flags.help {
        help_promote_set();
        return ExitCode::SUCCESS;
    }
    let Some(set_code) = flags.rest.first().map(|s| s.to_ascii_lowercase()) else {
        eprintln!(
            "Error: No set code.\n  mtg-compiler promote-set <setCode> [--dry-run]"
        );
        return ExitCode::from(2);
    };
    if flags.rest.len() > 1 {
        eprintln!(
            "Error: unexpected argument {}.\n  mtg-compiler promote-set --help",
            flags.rest[1]
        );
        return ExitCode::from(2);
    }
    let cache = corpora_sets_dir(&root).join(&set_code).join("cards.jsonl");
    if !cache.is_file() {
        eprintln!(
            "Error: missing set cache {}.\n  Run: node packages/js/mtg-scryfall/scripts/corpus.mjs --set {set_code}",
            cache.display()
        );
        return ExitCode::from(2);
    }
    let text = match fs::read_to_string(&cache) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut honest_cards: Vec<(String, CardOracle)> = Vec::new();
    let mut cards_n = 0u32;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        cards_n += 1;
        let raw: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("bad jsonl: {e}");
                continue;
            }
        };
        let Some(card) = mtg_compiler::scryfall_to_oracle(&raw) else {
            continue;
        };
        match mtg_compiler::honest_ok(&card) {
            Ok(r) if r.ok => {
                let slug = mtg_compiler::slugify(&card.name);
                honest_cards.push((slug, card));
            }
            Ok(_) => {}
            Err(e) => eprintln!("{}: {e}", card.name),
        }
    }
    eprintln!(
        "set={set_code} cards={cards_n} honestOk={}",
        honest_cards.len()
    );
    if flags.dry_run {
        for (slug, _) in &honest_cards {
            println!("would promote  sets/{set_code}/{slug}");
        }
        return ExitCode::SUCCESS;
    }
    let set_root = root.join("sets").join(&set_code);
    if let Err(e) = fs::create_dir_all(&set_root) {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    let mut promoted = 0u32;
    let core_slugs: std::collections::HashSet<String> = mtg_compiler::discover_fixtures(&root)
        .unwrap_or_default()
        .into_iter()
        .filter(|f| f.set_code.is_none())
        .map(|f| f.slug)
        .collect();
    for (slug, card) in &honest_cards {
        if core_slugs.contains(slug) {
            println!("skip (core harness)  {slug}");
            continue;
        }
        let dir = set_root.join(slug);
        if let Err(e) = fs::create_dir_all(&dir) {
            eprintln!("{slug}: {e}");
            return ExitCode::FAILURE;
        }
        let oracle_path = dir.join("oracle.json");
        let oracle_json = match serde_json::to_string_pretty(card) {
            Ok(s) => s + "\n",
            Err(e) => {
                eprintln!("{slug}: {e}");
                return ExitCode::FAILURE;
            }
        };
        if let Err(e) = fs::write(&oracle_path, oracle_json) {
            eprintln!("{slug}: {e}");
            return ExitCode::FAILURE;
        }
        if let Err(e) = write_game_line(&dir) {
            eprintln!("{slug}: {e}");
            return ExitCode::FAILURE;
        }
        let meta_path = dir.join("meta.json");
        let mut meta = if meta_path.is_file() {
            serde_json::from_str(&fs::read_to_string(&meta_path).unwrap_or_default())
                .unwrap_or(json!({}))
        } else {
            json!({})
        };
        let obj = meta.as_object_mut().unwrap();
        obj.entry("id").or_insert(json!(slug));
        obj.entry("harnessFor").or_insert(json!([]));
        obj.entry("patterns").or_insert(json!([]));
        obj.insert("setCode".into(), json!(set_code));
        obj.insert("roundTrip".into(), json!("strict"));
        obj.insert("compileGolden".into(), json!(true));
        if let Err(e) = fs::write(
            &meta_path,
            serde_json::to_string_pretty(&meta).unwrap() + "\n",
        ) {
            eprintln!("{slug}: {e}");
            return ExitCode::FAILURE;
        }
        println!("promoted  sets/{set_code}/{slug}");
        promoted += 1;
    }
    if let Err(e) = rebuild_harness_index(&root) {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    let golden_count = mtg_compiler::discover_fixtures(&root)
        .unwrap_or_default()
        .into_iter()
        .filter(|f| f.set_code.as_deref() == Some(set_code.as_str()))
        .filter(|f| {
            fs::read_to_string(f.path.join("meta.json"))
                .ok()
                .and_then(|t| serde_json::from_str::<HarnessMeta>(&t).ok())
                .map(|m| m.compile_golden)
                .unwrap_or(false)
        })
        .count() as u32;
    if let Err(e) = write_set_baseline(
        &root,
        &set_code,
        cards_n,
        honest_cards.len() as u32,
        golden_count,
    ) {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    eprintln!("promoted={promoted} goldenCount={golden_count}");
    ExitCode::SUCCESS
}

pub fn run_check_baseline(root: PathBuf, flags: Flags) -> ExitCode {
    if let Some(c) = reject_unknown("check-baseline", &flags) {
        return c;
    }
    if flags.help {
        help_check_baseline();
        return ExitCode::SUCCESS;
    }
    let Some(set_code) = flags.rest.first().map(|s| s.to_ascii_lowercase()) else {
        eprintln!("Error: No set code.\n  mtg-compiler check-baseline <setCode>");
        return ExitCode::from(2);
    };
    let pin_path = baselines_dir(&root).join(format!("{set_code}.json"));
    if !pin_path.is_file() {
        eprintln!("Error: missing baseline {}", pin_path.display());
        return ExitCode::from(2);
    }
    let pin: Value = match serde_json::from_str(&fs::read_to_string(&pin_path).unwrap()) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let pin_closed = pin
        .get("closedOk")
        .or_else(|| pin.get("honestOk"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let pin_golden = pin.get("goldenCount").and_then(|v| v.as_u64()).unwrap_or(0);

    let cache = corpora_sets_dir(&root).join(&set_code).join("cards.jsonl");
    if !cache.is_file() {
        eprintln!("Error: missing set cache {}", cache.display());
        return ExitCode::from(2);
    }
    let text = fs::read_to_string(&cache).unwrap();
    let mut live_closed = 0u64;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(raw) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(card) = mtg_compiler::scryfall_to_oracle(&raw) else {
            continue;
        };
        if mtg_compiler::closed_ok(&card).map(|r| r.ok).unwrap_or(false) {
            live_closed += 1;
        }
    }
    let live_golden = mtg_compiler::discover_fixtures(&root)
        .unwrap_or_default()
        .into_iter()
        .filter(|f| f.set_code.as_deref() == Some(set_code.as_str()))
        .filter(|f| {
            fs::read_to_string(f.path.join("meta.json"))
                .ok()
                .and_then(|t| serde_json::from_str::<HarnessMeta>(&t).ok())
                .map(|m| m.compile_golden)
                .unwrap_or(false)
        })
        .count() as u64;

    eprintln!(
        "baseline {set_code}: pin closedOk={pin_closed} goldenCount={pin_golden}; live closedOk={live_closed} goldenCount={live_golden}"
    );
    if live_closed < pin_closed || live_golden < pin_golden {
        eprintln!("FAIL: live counts below pin");
        return ExitCode::FAILURE;
    }
    eprintln!("ok");
    ExitCode::SUCCESS
}
