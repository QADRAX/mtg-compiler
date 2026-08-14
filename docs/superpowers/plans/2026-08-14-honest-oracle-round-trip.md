# Honest Oracle Round-Trip Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make pipeline success mean `normalize_oracle(decompile(compile(card).graph)) == normalize_oracle(card)` for the full `CardOracle`, with corpus reporting real `roundTripOk`.

**Architecture:** Additive IR (`GameLine.colorIdentity`, optional `oracle_paragraph` on abilities). Decompile reconstructs the full card from state/costs/keywords + recoverable paragraphs. No oracle sidecar. Corpus runs `decompile` and compares.

**Tech Stack:** Rust (`mtg-compiler`, `mtg-compiler-cli`), Node corpus (`packages/js/mtg-scryfall/scripts/corpus.mjs`), JSON Schema under `schema/`.

## Global Constraints

- No `CardOracle` sidecar on `GameLine`.
- Recoverable text only at ability/effect granularity (`oracle_paragraph`, `RawClause`, `Clause`, existing `oracle_snippet`).
- `roundTripOk` is the primary corpus metric; `raw_*` / `clause` are depth only.
- Follow `docs/superpowers/specs/2026-08-14-honest-oracle-round-trip-design.md`.
- Do not commit unless the user asks (ignore per-task commit steps unless requested).

## File map

| File | Role |
|---|---|
| `packages/rs/mtg-compiler/src/oracle/normalize.rs` | `normalize_oracle` |
| `packages/rs/mtg-compiler/src/oracle/mod.rs` | export normalize |
| `packages/rs/mtg-compiler/src/ir/game_line.rs` | `colorIdentity` |
| `packages/rs/mtg-compiler/src/ir/ability.rs` | `oracle_paragraph` on non-keyword abilities |
| `packages/rs/mtg-compiler/src/compile/mod.rs` | stamp paragraphs; set `colorIdentity` |
| `packages/rs/mtg-compiler/src/decompile/mod.rs` | full-card reconstruct |
| `packages/rs/mtg-compiler/src/lib.rs` | `normalize_oracle`, `round_trip_ok`, JSON helpers |
| `packages/rs/mtg-compiler-cli/src/main.rs` | `decompile`, `round-trip` commands |
| `schema/game-line.schema.json` | allow `colorIdentity`, ability `oracleParagraph` |
| `packages/js/mtg-scryfall/scripts/corpus.mjs` | real `roundTripOk` |
| `docs/superpowers/reports/msh-baseline.md` | lead with round-trip honesty |

---

### Task 1: `normalize_oracle`

**Files:**
- Create: `packages/rs/mtg-compiler/src/oracle/normalize.rs`
- Modify: `packages/rs/mtg-compiler/src/oracle/mod.rs`
- Modify: `packages/rs/mtg-compiler/src/lib.rs` (re-export)
- Test: unit tests in `normalize.rs`

**Interfaces:**
- Produces: `pub fn normalize_oracle(card: &CardOracle) -> CardOracle`

- [ ] **Step 1: Failing test** — assert reminder strip + color sort + empty-string→None for `oracleText`

- [ ] **Step 2: Implement** — reuse `compile::paragraph::strip_reminders` per line; WUBRG sort for colors/colorIdentity; trim; `""` → `None` for optional strings; recurse faces

- [ ] **Step 3: `cargo test -p mtg-compiler normalize`** — PASS

---

### Task 2: IR — `colorIdentity` + `oracle_paragraph`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/game_line.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/ability.rs`
- Modify: `schema/game-line.schema.json`
- Modify: `packages/rs/mtg-compiler/src/compile/mod.rs` (copy `color_identity`; stamp paragraphs)

**Interfaces:**
- `GameLine.color_identity: Vec<String>` (default empty, serde camelCase)
- On `SpellAbility`, `ActivatedAbility`, `TriggeredAbility`, `StaticAbility`, `ReplacementEffect`, `SagaChapter`: optional `oracle_paragraph: Option<String>`
- Helper `Ability::with_oracle_paragraph(self, text: String) -> Self` (no-op on `KeywordAbility` / overwrite `RawClause` text only if empty)

- [ ] **Step 1: Add fields + compile stamps** after each successful paragraph match: for each produced ability, set `oracle_paragraph` to the **original** paragraph string (pre-reminder-strip)

- [ ] **Step 2: Keyword-only empty matches** — if match is keyword_line with empty abilities, do nothing (keywords reconstructed from `KeywordAbility` / filtered keywords)

- [ ] **Step 3: Multifaces** — set root `color_identity` from root card in `compile_multiface`

- [ ] **Step 4: `cargo test -p mtg-compiler`** — fix compile errors; goldens may fail until Task 4 regenerates

---

### Task 3: Full-card `decompile` + `round_trip_ok`

**Files:**
- Rewrite: `packages/rs/mtg-compiler/src/decompile/mod.rs`
- Modify: `packages/rs/mtg-compiler/src/lib.rs`

**Interfaces:**
- `pub fn decompile(graph: &GameLine) -> Result<CardOracle>`
- `pub fn round_trip_ok(card: &CardOracle) -> bool` = normalize equality after compile→decompile
- `pub fn round_trip(card: &CardOracle) -> Result<(CardOracle, bool)>` returns decompiled + ok flag

**Decompile rules:**
1. Single-face: from `play_lines[0]` — name/type/colors/P/T from `ObjectState`; mana/cmc from `Costs`; `colorIdentity` from graph; `keywords` from `KeywordAbility` (slug→Title Case words) + `payment_methods` + equip/crew/enchant/cycling valued keywords from abilities; `oracleText` = join paragraphs:
   - Emit display lines for `KeywordAbility` first (Title Case), skipping valued keywords that appear later as activated lines if needed for Scryfall parity — prefer: emit **all** non-valued KeywordAbility as lines; valued (`equip_…`, `crew_…`) emit as `Equip {N}` / `Crew N` from ability when present, and include in `keywords` array
   - Then for each non-keyword ability: prefer `oracle_paragraph`, else `oracle_snippet`, else `RawClause.text`, else typed emit / `Clause.text`
2. Multiface: build `faces[]` from each play line; root fields per ingest convention

- [ ] **Step 1: Test** — `round_trip_ok` on fixture `grizzly-bears` and `plains` must be true

- [ ] **Step 2: Implement decompile + round_trip helpers**

- [ ] **Step 3: `cargo test -p mtg-compiler`** — PASS for new tests; iterate on keyword formatting until plains/grizzly/shock pass

---

### Task 4: CLI + goldens

**Files:**
- Modify: `packages/rs/mtg-compiler-cli/src/main.rs`
- Regenerate: `fixtures/cards/*/game-line.json` via `write-golden --all`

- [ ] **Step 1: Add** `decompile <game-line.json>` and `round-trip <oracle.json>` (stdout JSON / exit 0 iff ok)

- [ ] **Step 2:** `cargo run -p mtg-compiler-cli --release -- write-golden --all`

- [ ] **Step 3:** `cargo test -p mtg-compiler` — PASS

---

### Task 5: Corpus honesty + baseline

**Files:**
- Modify: `packages/js/mtg-scryfall/scripts/corpus.mjs`
- Modify: `docs/superpowers/reports/msh-baseline.md`
- Modify: `docs/superpowers/specs/2026-08-14-honest-oracle-round-trip-design.md` — Status → Approved

- [ ] **Step 1:** After compile+validate, write game-line temp, run `decompile`, compare `normalize` via CLI `round-trip` on oracle path (simplest: `round-trip` command returns `{ ok, decompiled }` or exit code)

- [ ] **Step 2:** Summary leads with `roundTripOk`; keep raw/clause as secondary

- [ ] **Step 3:** Run `node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh` and update baseline with real numbers (expect low roundTripOk initially — honest)

---

### Task 6: Raise round-trip (iterative, same milestone)

**Files:** pattern modules / decompile emitters as failures dictate

- [ ] Triage top `fieldDiffs` from corpus (`oracleText`, `keywords`, DFC)
- [ ] Prefer stamping `oracle_paragraph` everywhere over inventing wording
- [ ] Fix keyword list reconstruction gaps (equip/crew/flashback/…)
- [ ] Re-run corpus until baseline is truthful and improving

---

## Spec coverage check

| Spec requirement | Task |
|---|---|
| Full-card equality gate | 3 |
| `normalize_oracle` | 1 |
| No sidecar | 2–3 |
| `colorIdentity` on IR | 2 |
| Recoverable per-ability text | 2–3 |
| Corpus `roundTripOk` | 5 |
| Baseline honesty | 5 |
| Multiface faces | 3 (+6 if broken) |

## Placeholder scan

None intentional; Task 6 is explicitly iterative triage driven by corpus diffs.
