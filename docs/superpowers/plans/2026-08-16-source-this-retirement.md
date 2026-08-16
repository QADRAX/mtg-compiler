# Wave A — Retire `ObjectRef::This` / `SourceName` Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Every ability-source reference is `ObjectRef::Source`; delete `ObjectRef::This` and `EventSubject::SourceName`; emit rebuilds `her` / name / `this {noun}` from face; bump IR to `0.5.0`.

**Architecture:** Big-bang: update emit cascade first (so Source can say `this creature`), remap all compile writers from This/SourceName → Source, delete enum arms + bump version, promote MSH. Wording stays outside the graph (Locked decisions).

**Tech Stack:** Rust `mtg-compiler`, serde goldens, MSH `promote-set` / `check-baseline`.

**Specs:**
- [`docs/superpowers/specs/2026-08-16-source-this-retirement-design.md`](../specs/2026-08-16-source-this-retirement-design.md)
- [`docs/superpowers/specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md`](../specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md) — **Locked decisions** (SSOT; do not re-ask)

## Global Constraints

- Graph = gameplay only; no English on `ObjectRef`
- Emit cascade (locked): gender Some → her/him/it; else legendary → short name; else `this {source_noun}`; else `it`
- Oracle / closedOk is style authority — fix emit on regression, never restore `This`
- Temporal `TurnWhich::This` untouched
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Release build before corpus / promote-set
- Pre-wave closedOk baseline **115** — do not drop without documented emit fix
- Do not start Waves B+ in this plan

---

## File map

| File | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/filter.rs` | Delete `ObjectRef::This`; `this()` → `source()` |
| `packages/rs/mtg-compiler/src/ir/trigger_pred.rs` | Delete `EventSubject::SourceName`; `this()` → `Ref { Source }` |
| `packages/rs/mtg-compiler/src/ir/game_line.rs` | `IR_VERSION = "0.5.0"` |
| `schema/game-line.schema.json` | Reject `this` / `source_name` subject kinds |
| `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` | Emit cascade for `Source`; GY “this card”; remove `This` arms |
| `packages/rs/mtg-compiler/src/decompile/wording/trigger.rs` | Emit trigger subjects via `Source` cascade (not SourceName) |
| `packages/rs/mtg-compiler/src/decompile/wording/mod.rs` | EmitCtx already has `source_supertypes` |
| `packages/rs/mtg-compiler/src/decompile/wording/util.rs` | `source_noun` / `short_source_name` |
| `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` | `this` / `this N` → `Source` |
| `packages/rs/mtg-compiler/src/compile/patterns/*.rs` | All `ObjectRef::This` / `EventSubject::SourceName` writers |
| `packages/rs/mtg-compiler/src/compile/activation.rs` | `who: Source` |
| `packages/rs/mtg-compiler/src/ir/condition.rs` | Defaults using This → Source |
| `packages/rs/mtg-compiler/src/lexicon/keyword_actions.rs` | Exhaustive matches |
| `packages/rs/mtg-compiler/src/fixture_status.rs` | Walk arms |
| `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs` | Cascade unit tests |
| `packages/rs/mtg-compiler/tests_unit/ir/object_ref.rs` | Reject old kinds; Source round-trip |
| `fixtures/cards/**/game-line.json` | Rewrite `this` / `source_name` → `source`; `irVersion` 0.5.0 |

---

### Task 1: Emit cascade for `ObjectRef::Source`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` (`emit_object_ref`)
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/util.rs` if legendary helper needed
- Test: `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs`

**Interfaces:**
- Consumes: `EmitCtx.grammatical_gender`, `source_supertypes`, `source_types` / subtypes, `source_name`
- Produces: locked cascade (gender → legendary short name → `this {source_noun}` → `it`)

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn emits_source_as_her_when_feminine() { /* existing may already pass */ }

#[test]
fn emits_source_as_name_when_legendary_no_gender() { /* Tigra-like EmitCtx */ }

#[test]
fn emits_source_as_this_creature_when_nonlegendary_no_gender() { /* HYDRA-like */ }

#[test]
fn emits_source_as_this_enchantment_when_enchantment_types() { /* Alien Invasion-like */ }
```

- [ ] **Step 2: Implement cascade in `emit_object_ref` for `Source`** (replace “gender else short name” only)

- [ ] **Step 3: PASS unit tests**

```powershell
cargo test -p mtg-compiler --lib emits_source_ --manifest-path packages/rs/Cargo.toml
```

- [ ] **Step 4: Commit**

```powershell
git commit -m "feat(decompile): Source emit cascade gender / legendary / this-noun"
```

---

### Task 2: Compile — remap `this` / `this N` / SourceName → `Source`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` (`parse_object_ref_on`, dealers, etc.)
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs` (SourceName → Source; This remaps)
- Modify: other `ObjectRef::This` / `EventSubject::source_name()` / `EventSubject::this()` call sites (grep-driven)
- Modify: `packages/rs/mtg-compiler/src/compile/activation.rs`, `static_grant.rs`, `cast_targets.rs`, `condition` helpers, `ir/condition.rs`, `ir/game_time.rs` as needed
- Test: `packages/rs/mtg-compiler/tests_unit/compile/patterns/triggered_generic.rs`, `tests_unit/compile/effect_text.rs`

**Interfaces:**
- Produces: no new `This` / `SourceName` from compile for ability source
- `EventSubject::this()` returns `Ref { object: Source }` (may land in Task 3 if still using This temporarily — prefer Source now)

- [ ] **Step 1: Grep inventory**

```powershell
rg "ObjectRef::This|EventSubject::SourceName|SourceName|ObjectRef::this\(" packages/rs/mtg-compiler/src --glob "*.rs"
```

- [ ] **Step 2: Failing tests** — Maria Hill / Tigra / HYDRA / Alien Invasion / Bullseye `who` expect `Source` (and trigger subject Source, not source_name)

- [ ] **Step 3: Remap writers**; keep `This` enum until Task 3 if needed for compile, but stop writing it

- [ ] **Step 4: PASS lib**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
```

- [ ] **Step 5: Commit**

```powershell
git commit -m "refactor(compile): map this / SourceName ability source to ObjectRef::Source"
```

---

### Task 3: Delete `This` / `SourceName` + IR `0.5.0`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs`, `trigger_pred.rs`, `game_line.rs`
- Modify: `schema/game-line.schema.json`
- Modify: all remaining match arms / tests
- Modify: goldens `irVersion` + `"kind":"this"` / `"source_name"` → `"source"`
- Test: `packages/rs/mtg-compiler/tests_unit/ir/object_ref.rs`

**Interfaces:**
- Produces: serde rejects old kinds; `ObjectRef::source()`; `EventSubject` without SourceName

- [ ] **Step 1: Tests that old kinds reject; Source still round-trips**

- [ ] **Step 2: Remove enum variants; fix compile errors**

- [ ] **Step 3: Special emit** — `(Source, Graveyard)` / prior `(This, Graveyard)` → `"this card"` where required

- [ ] **Step 4: Bulk golden update** — prefer `write-golden` / promote path over hand-edits where possible

```powershell
rg '"kind": "(this|source_name)"' fixtures/cards --glob game-line.json
# expect no matches after migration
```

- [ ] **Step 5: PASS lib**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
git commit -m "feat(ir): 0.5.0 remove ObjectRef::This and EventSubject::SourceName"
```

---

### Task 4: Corpus + promote + baseline

**Files:** fixtures / `fixtures/corpora/baselines/msh.json` (not `reports/`)

- [ ] **Step 1: Release build + corpus**

```powershell
cargo build -p mtg-compiler-cli --bin mtg-compiler --manifest-path packages/rs/Cargo.toml --release
node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh --out reports/msh-closed-2026-08-16-source-this-a/
```

Expect closedOk ≥ 115. Spot-check: Maria Hill `her`, Tigra name, HYDRA `this creature`, Alien Invasion `this enchantment`, Bullseye `who: source`.

- [ ] **Step 2: If closedOk drops** — fix emit cascade (document oracle evidence); do **not** restore `This`

- [ ] **Step 3: Promote + check**

```powershell
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- promote-set msh
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
```

- [ ] **Step 4: Commit fixtures/baseline only**

```powershell
git commit -m "chore(msh): re-promote goldens after ObjectRef::This retirement (IR 0.5.0)"
```

---

## Spec coverage (Wave A)

| Spec / locked row | Tasks |
|-------------------|--------|
| Source-only ability source | 2–3 |
| Emit cascade gender / legendary / this-noun | 1 |
| Delete This + SourceName + 0.5.0 | 3 |
| closedOk / promote | 4 |
| Temporal This untouched | — (verify no accidental change) |

## Self-review notes

- `emit_object_ref_np(Source)` may still lack EmitCtx — prefer threading ctx or routing dealers through `emit_object_ref` where Source must emit.
- Empty `Filter {}` dealers (Bullseye activated) are Wave E / H5 — only fix here if they block closedOk after Source migration.
- Waves B+ out of scope.
