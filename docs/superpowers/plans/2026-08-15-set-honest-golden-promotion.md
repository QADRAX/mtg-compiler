# Set-by-set honest golden promotion — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Relocate fixtures under `core/` + `sets/<code>/`, define shared `honestOk`, report it from corpus, auto-promote set goldens via `promote-set`, and pin per-set baselines so progress can ratchet set-by-set starting with MSH.

**Architecture:** Core library owns discovery + honesty predicate. CLI owns `promote-set` / `check-baseline` / harness-index rebuild. Corpus adds `honestOk` to per-card and summary metrics (report-only). Fixtures migrate once; CI golden walk uses recursive discovery.

**Tech Stack:** Rust (`mtg-compiler`, `mtg-compiler-cli`), Node corpus (`packages/js/mtg-scryfall/scripts/corpus.mjs`), JSON fixtures under `fixtures/`.

## Global Constraints

- Follow [docs/superpowers/specs/2026-08-15-set-honest-golden-promotion-design.md](../specs/2026-08-15-set-honest-golden-promotion-design.md).
- Never promote on `roundTripOk` alone; never re-enable `write-golden --all`.
- Do not commit unless the user explicitly asks (ignore per-task commit steps otherwise).
- First set code: `msh`. Baseline may start at `honestOk: 1` / `goldenCount: 1` (Alien Invasion).

## File map

| Path | Role |
|---|---|
| `packages/rs/mtg-compiler/src/fixture_paths.rs` | Discover `core/*` + `sets/*/*` harness dirs |
| `packages/rs/mtg-compiler/src/honest.rs` | `strip_recoverable_text`, `honest_ok` |
| `packages/rs/mtg-compiler/src/harness.rs` | Add optional `setCode` |
| `packages/rs/mtg-compiler-cli/src/fixtures.rs` | Use discovery; `promote-set`; `check-baseline` |
| `packages/rs/mtg-compiler-cli/src/main.rs` | Wire new commands; include honesty on compile JSON |
| `packages/js/mtg-scryfall/scripts/corpus.mjs` | Aggregate `honestOk` / eligible |
| `packages/js/mtg-scryfall/scripts/fetch-card.mjs` | Default write path under set or core |
| `fixtures/cards/core/…`, `fixtures/cards/sets/msh/…` | Migrated harnesses |
| `fixtures/corpora/baselines/msh.json` | Pinned progress |
| `tests_unit/lib.rs`, `tests_unit/fixture_status.rs`, `tests_unit/honest.rs` | Path + honesty tests |

### Migration classification (lock)

**→ `fixtures/cards/core/`:**  
`shock`, `plains`, `grizzly-bears`, `opt`, `bonesplitter`, `pacifism`, `think-twice`, `chord-of-calling`, `darksteel-citadel`, `radiant-fountain`, `evolving-wilds`, `raw-gap-example`

**→ `fixtures/cards/sets/msh/`:** every other current `fixtures/cards/<slug>/` (including `alien-invasion`). Set `meta.setCode: "msh"`.

---

### Task 1: Fixture discovery helper

**Files:**
- Create: `packages/rs/mtg-compiler/src/fixture_paths.rs`
- Modify: `packages/rs/mtg-compiler/src/lib.rs` (mod + re-export)
- Test: `packages/rs/mtg-compiler/tests_unit/fixture_paths.rs` (wire via `#[path]` from a tiny `src` stub or test from `fixture_paths` with `#[cfg(test)] #[path=…]`)

**Interfaces:**
- Produces: `pub struct FixtureDir { pub slug: String, pub path: PathBuf, pub set_code: Option<String> }`
- Produces: `pub fn discover_fixtures(cards_root: &Path) -> io::Result<Vec<FixtureDir>>`
  - Scans `cards_root/core/*/oracle.json` → `set_code: None`
  - Scans `cards_root/sets/<code>/*/oracle.json` → `set_code: Some(code)`
  - Errors if duplicate slug across trees
  - Ignores unknown top-level entries (no flat slug dirs after migration)

- [ ] **Step 1: Failing test** — empty temp dir with `core/shock/oracle.json` and `sets/msh/alien-invasion/oracle.json` → two fixtures, correct `set_code`.

- [ ] **Step 2: Implement `discover_fixtures`**

```rust
pub fn discover_fixtures(cards_root: &Path) -> std::io::Result<Vec<FixtureDir>> {
    // read core + sets/<code> ; assert unique slugs
}
```

- [ ] **Step 3: `cargo test -p mtg-compiler fixture_paths`** — PASS

---

### Task 2: `honest_ok` predicate

**Files:**
- Create: `packages/rs/mtg-compiler/src/honest.rs`
- Modify: `packages/rs/mtg-compiler/src/lib.rs` (export `honest_ok`, `HonestReport`)
- Modify: ability/effect clear helpers as needed in `honest.rs` only (clone graph, mutate)
- Test: `packages/rs/mtg-compiler/tests_unit/honest.rs`

**Interfaces:**
- Produces:

```rust
pub struct HonestReport {
    pub ok: bool,
    pub round_trip_ok: bool,
    pub validate_ok: bool,
    pub leftovers: Vec<String>,
    pub reasons: Vec<String>, // e.g. "recoverable_text_required", "leftover:clause"
}

pub fn strip_recoverable_text(graph: &GameLine) -> GameLine;
pub fn honest_ok(card: &CardOracle) -> Result<HonestReport>;
```

- Strip: clear `oracle_paragraph` / activated `oracle_snippet` on abilities; remove `KeywordLine`; set `CreateToken.text` and other effect `text: Option` / `String` opaque fields to empty/`None` where present; recurse into `token_blueprint.abilities`.
- Algorithm: compile → validate → `round_trip_ok` → `classify` leftovers → decompile stripped graph and compare normalize.

- [ ] **Step 1: Failing tests**
  - Alien Invasion fixture → `honest_ok.ok == true`
  - A card that round-trips only via paragraph (e.g. compile Shock if still paragraph-stamped for damage) → if still recoverable-dependent, `ok == false` with reason `recoverable_text_required`; if Shock already emits typed, pick any MSH card that fails strip (assert `reasons` non-empty)

- [ ] **Step 2: Implement strip + `honest_ok`**

- [ ] **Step 3: `cargo test -p mtg-compiler honest`** — PASS

---

### Task 3: Migrate fixture directories + `setCode` on meta

**Files:**
- Move dirs per classification above (`git mv` preferred)
- Modify: each moved MSH `meta.json` → add `"setCode": "msh"`
- Modify: `packages/rs/mtg-compiler/src/harness.rs` — `pub set_code: Option<String>`
- Modify: `tests_unit/lib.rs` — `fixtures_root` still `fixtures/cards`; golden walk uses `discover_fixtures`
- Modify: `tests_unit/fixture_status.rs` — same discovery / path join by slug via discover
- Modify: CLI `fixtures_cards_dir` consumers to resolve slug via discover or `find_fixture(root, slug)`

**Interfaces:**
- Produces: `pub fn find_fixture(cards_root: &Path, slug: &str) -> io::Result<FixtureDir>`

- [ ] **Step 1: Create `core/` and `sets/msh/`; move directories; patch MSH metas with `setCode`**

- [ ] **Step 2: Update discovery call sites** (`golden_harnesses_compile_equal_game_line`, fixture-status, write-golden, promote-golden, harness-index)

- [ ] **Step 3: `cargo test -p mtg-compiler`** — PASS (Alien golden still found)

- [ ] **Step 4: Rebuild harness-index** — `cargo run -p mtg-compiler-cli -- harness-index`

---

### Task 4: CLI `promote-set` + compile JSON honesty fields

**Files:**
- Modify: `packages/rs/mtg-compiler-cli/src/fixtures.rs` — `run_promote_set`
- Modify: `packages/rs/mtg-compiler-cli/src/main.rs` — command + help; on `compile`, add `honestOk` / `honestFailReasons` to stdout JSON
- Modify: fetch-card default path (optional): `sets/<code>/` when `--set` passed

**Interfaces:**
- `mtg-compiler promote-set <setCode> [--dry-run]`
- Load `fixtures/corpora/data/sets/<setCode>/cards.jsonl` (Scryfall lines → `scryfallToOracle` equivalent in Rust: reuse existing oracle conversion if present, or read pre-normalized CardOracle JSONL if corpus cache is raw Scryfall — **check cache shape**; if Scryfall raw, convert with same field mapping as JS `scryfallToOracle` or shell to a small helper). Prefer: Node corpus writes optional `oracles.jsonl` later; for v1, CLI reads Scryfall cache and maps name/mana/oracle_text/type_line/… like JS.
- For each honest card: write `sets/<code>/<slug>/{oracle,meta,game-line}.json`, `compileGolden: true`, `roundTrip: strict`, `setCode`
- Rebuild harness-index
- Print summary counts

- [ ] **Step 1: Help text + dry-run path with empty/missing cache → exit 2 and hint `corpus.mjs --set msh`**

- [ ] **Step 2: Implement promote + compile honesty fields**

- [ ] **Step 3: Manual check**

```bash
cargo run -p mtg-compiler-cli -- promote-set msh --dry-run
```

Expected: lists at least `alien-invasion` (and only honest cards); no writes.

- [ ] **Step 4: `cargo run -p mtg-compiler-cli -- promote-set msh`** then `cargo test -p mtg-compiler golden` — PASS

---

### Task 5: Corpus `honestOk` metrics

**Files:**
- Modify: `packages/js/mtg-scryfall/scripts/corpus.mjs`
- Modify: tree index / summary.md templates in same file

**Interfaces:**
- Consumes: compile stdout `honestOk` / `honestFailReasons` (Task 4)
- Produces: per-card fields; summary `honestOk`, `%`, `eligible` (honest && not already golden under `sets/<code>/` or always list honest slugs)

- [ ] **Step 1: Parse honesty from compile JSON; increment counters**

- [ ] **Step 2: Baseline console line includes `honestOk=N`**

- [ ] **Step 3: Run `node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh`** — expect `honestOk` ≪ `roundTripOk` today (except after emitters grow)

---

### Task 6: Baseline ratchet

**Files:**
- Create: `fixtures/corpora/baselines/msh.json` (pin after first real counts from Task 4/5)
- Create: CLI `check-baseline <setCode>`
- Optionally: `promote-set` updates pin when counts rise

**Interfaces:**

```json
{
  "setCode": "msh",
  "cards": 281,
  "honestOk": 1,
  "goldenCount": 1,
  "pinnedAt": "<ISO8601>"
}
```

- `check-baseline`: recompute live honestOk (from set cache) + goldenCount (`discover_fixtures` filtered by set); fail if either live &lt; pin.

- [ ] **Step 1: Write initial `msh.json` from measured numbers**

- [ ] **Step 2: Implement `check-baseline msh`** — exit 0 when live ≥ pin

- [ ] **Step 3: Temporarily lower pin in a dry test or unit-test the compare function** — assert failure path

---

### Task 7: Docs touch-up

**Files:**
- Modify: `fixtures/corpora/README.md` — layout + promote-set + baseline
- Modify: `packages/js/mtg-scryfall/README.md` — fixture paths
- Modify: `packages/rs/README.md` — example paths under `core/` / `sets/msh/`

- [ ] **Step 1: Update READMEs with commands from the spec**

- [ ] **Step 2: Final `cargo test -p mtg-compiler` + `promote-set msh --dry-run` + `check-baseline msh`**

---

## Spec coverage checklist

| Spec section | Task |
|---|---|
| Layout core + sets | 1, 3 |
| Discovery | 1, 3 |
| honestOk gate | 2 |
| Corpus metrics | 5 |
| promote-set | 4 |
| Baseline ratchet | 6 |
| Migration | 3 |
| Scale beyond MSH | same commands (no extra task) |
| Out of scope (no roundTrip-only promote, no --all) | Global constraints |

## Placeholder scan

None intentional; Scryfall→CardOracle mapping in CLI must mirror JS (implement concretely in Task 4, do not leave “similar to JS”).
