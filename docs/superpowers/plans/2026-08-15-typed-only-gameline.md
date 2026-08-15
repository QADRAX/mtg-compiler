# Typed-only GameLine (no recoverable English) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Purge recoverable English from IR; untyped material becomes empty `Ability::Unknown` / `Effect::Unknown`; decompile and goldens are structure-only.

**Architecture:** Big-bang schema change — add unit `Unknown` variants, delete `Clause`/`RawClause`/`text`/`oracleParagraph`/`ObjectFilter.text` (and sibling English payloads), route compile failures to `Unknown` + diagnostic snippets, fail decompile on `Unknown`, leftover `unknown` for honesty.

**Tech Stack:** Rust `mtg-compiler`, serde goldens, CLI `write-golden` / `promote-golden` / `check-baseline msh`.

**Spec:** `docs/superpowers/specs/2026-08-15-typed-only-gameline-design.md`

## Global Constraints

- Unknown is **empty** (no string fields).
- Debug English **only** in `Diagnostic.snippet` (+ path/code).
- Decompile never echoes graph English (there is none).
- Goldens = structural compile↔decompile only; baseline may drop; honesty > pins.
- Commits only when the user asks; otherwise skip commit steps.
- PowerShell: never `Set-Content` on Rust sources; use ApplyPatch / Write.
- Work from `packages/rs` for cargo/CLI.
- Prefer `KeywordAbilities` over `KeywordLine`; if a keyword line cannot tip → `Ability::Unknown`.

## File map

| Path | Role |
|------|------|
| `ir/ability.rs` | `Unknown`; delete `RawClause`, `KeywordLine` (or tip-only), `oracle_*` |
| `ir/effect.rs` | `Unknown`; delete `Clause` + all effect `text` fields |
| `ir/filter.rs` | delete `ObjectMatch.text` |
| `ir/target.rs` | delete `TargetFilter.text` (untyped target → parent `Unknown`) |
| `ir/condition.rs` | replace `RawCondition { text }` with typed-only or drop → parent Unknown |
| `ir/diagnostic.rs` | `unknown_effect` / `unknown_ability` helpers |
| `compile/**` | Clause/keep-text → Unknown + diagnostics |
| `decompile/**` | remove English arms; Unknown fails emit |
| `honest.rs` / `fixture_status.rs` / `opaque.rs` | leftover `unknown`; retire keep-text |
| Goldens + `fixtures/corpora/baselines/msh.json` | demote/rewrite; pin live |
| Spec success checkboxes | tick when done |

Also purge English on: `CreateToken.text`, `TransformPermanent.text`, `GrantAbility.text`, `Continuous.text`, `MayCastFromAmong.text`, `Look`/`Reveal`/`Search`/`CounterSpell`/`Pump`/`Copy`/`Becomes*` `text`, `IfCast.text`, `Restriction` free-text if any, ability `Mode` free-text if any.

`Condition::RawCondition` and `Duration::AsLongAs { RawCondition }` used today for aura-leaves / Mar-Vell: either introduce a **typed** condition variant this wave **or** accept those cards as `Unknown` until typed. Prefer small typed conditions if already English-stable (e.g. keep `RawCondition` **out**; add `OpponentCastSpellThisTurn` / reuse existing duration helpers without free text). If too large, Mar-Vell Continuous → `Unknown` for this PR.

`Attach { to: String }` / `SpellsCostLess { spells: String, amount: String }` are Bucket B identifiers — **out of this plan** unless they are clearly free English paragraphs (leave as-is; not oracleParagraph).

---

### Task 1: IR — Unknown + delete English fields

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/ability.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/target.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/condition.rs` (and `duration.rs` if needed)
- Modify: `packages/rs/mtg-compiler/src/ir/diagnostic.rs`
- Fix: every construction site that breaks (`cargo check` driven)

**Produces:**

```rust
Ability::Unknown,
Effect::Unknown,

// deleted: Clause, RawClause, KeywordLine (→ KeywordAbilities or Unknown),
// oracle_paragraph, oracle_snippet, ObjectMatch.text, TargetFilter.text,
// Effect::* text fields, CreateToken.text, etc.

Diagnostic::unknown_effect(oracle_key, path, snippet)
Diagnostic::unknown_ability(oracle_key, path, snippet)
// codes: parse.unknown_effect / parse.unknown_ability
```

Temporary migration while fixing sites: replace `Effect::Clause { .. }` with `Effect::Unknown`; drop `text: Some(..)` fields; `Ability::RawClause { .. }` → `Ability::Unknown`.

- [ ] **Step 1:** Apply IR edits; fix compile errors until `cargo check -p mtg-compiler` passes (may still use transitional Unknown everywhere).
- [ ] **Step 2:** Commit only if user asked.

---

### Task 2: Compile — Unknown + diagnostics (no English on graph)

**Files:**
- `compile/effect_text/mod.rs` — `clause()` → `Effect::Unknown`; stop keep-text Continuous/Look/Grant residuals; incomplete → Unknown
- `compile/effect_text/*.rs`, `compile/patterns/*.rs`, `compile/fallback.rs`, `wrap_unmatched.rs`
- `compile/opaque.rs` — retire `keep_text_effect` / bucket-A text matchers; emit unknown diagnostics when graph has Unknown (or at construction time)
- `np/parse.rs` — never set `filter.text`; return incomplete / caller promotes to Unknown

**Produces:**
- `fn unknown_effect(text: &str) -> Effect { Effect::Unknown }` plus caller adds diagnostic when oracle_key/path known
- Patterns that set `oracle_paragraph: Some(..)` → `None` or whole ability `Unknown` if emit would need it

**Tests (failing first then pass):**

```rust
#[test]
fn unrecognized_effect_is_unknown_not_clause() {
    let fx = parse_effect_text("Frobnicate the gleeb until next Thursday");
    assert!(matches!(fx.as_slice(), [Effect::Unknown]));
}

#[test]
fn object_match_has_no_text_field() {
    // compile-time: ObjectMatch { text: ... } must not exist
    let _ = ObjectMatch::default();
}
```

Wire diagnostics in compile orchestration (`compile/mod.rs` / opaque walk): any `Unknown` in graph → push `parse.unknown_*` with snippet from **oracle paragraph being compiled** (available in pattern ctx), not from IR.

- [ ] **Step 1–4:** TDD unknown effect; migrate all Clause/keep-text call sites; `cargo test -p mtg-compiler unrecognized_effect_is_unknown`
- [ ] **Step 5:** Commit only if user asked

---

### Task 3: Decompile — structure only

**Files:**
- `decompile/mod.rs`, `decompile/wording/effects.rs`, `decompile/wording/mod.rs`, ability emitters
- Remove arms that return `oracle_paragraph` / `text` / `Clause`
- `Effect::Unknown` / `Ability::Unknown` → `None` (emit fail)

**Produces:** Typed cards still emit; any Unknown in ability list → that ability fails → card round-trip fails.

```rust
// effects.rs
Effect::Unknown => None,
// no Effect::Clause arm
```

- [ ] **Step 1:** Delete English emit paths; Unknown → None
- [ ] **Step 2:** `cargo test -p mtg-compiler --lib` (expect golden/honest failures until Tasks 4–5)
- [ ] **Step 3:** Commit only if user asked

---

### Task 4: Honesty / leftovers / strip

**Files:**
- `fixture_status.rs` — walk `Unknown` → leftover `"unknown"`; remove `clause`/`swallowed` text paths that scanned English fields
- `honest.rs` — delete or gut `strip_recoverable_text` graph mutations for text fields; honesty = validate + leftovers empty + structural decompile equality (no strip-echo)
- `opaque.rs` — align with Unknown diagnostics; remove `is_bucket_a_keep_text`
- Tests in `tests_unit/honest.rs`, `tests_unit/compile/opaque.rs`

**Produces:**

```rust
// fixture_status walk
Ability::Unknown | Effect::Unknown => push_unique(out, "unknown"),
```

```rust
#[test]
fn unknown_effect_is_not_honest() {
    // build minimal graph with Effect::Unknown → honest_ok false, leftovers contains "unknown"
}
```

- [ ] **Step 1–3:** Implement + unit tests green
- [ ] **Step 4:** Commit only if user asked

---

### Task 5: Goldens demote/rewrite + baseline

**Files:** all `fixtures/cards/**/game-line.json` + `meta.json`; `fixtures/corpora/baselines/msh.json`

**Procedure:**

```bash
cd packages/rs
# 1) Rewrite all current goldens' game-lines from compile (structure may now contain Unknown)
#    Discover golden slugs:
rg -l '"compileGolden": true' ../../fixtures/cards

# For each golden slug: write-golden <slug>
# 2) Re-check honesty; demote any that fail structural RT or have leftover unknown:
#    Set compileGolden false in meta.json (or delete game-line if project convention prefers)
# 3) cargo test -p mtg-compiler
# 4) Fix unit tests that assumed Clause / oracleParagraph / filter.text
# 5) check-baseline msh → update pin to live honestOk/goldenCount
```

If no demote CLI exists, edit `meta.json` `"compileGolden": false` for failing slugs; keep `game-line.json` as compile snapshot optional (or refresh via write-golden for candidates).

Survivors: cards like Shock / Plains / fully typed anchors that still RT.

- [ ] **Step 1:** Batch write-golden for former goldens
- [ ] **Step 2:** Demote failures; leave only structural survivors golden
- [ ] **Step 3:** `cargo test -p mtg-compiler` PASS
- [ ] **Step 4:** Pin `fixtures/corpora/baselines/msh.json` to live
- [ ] **Step 5:** Commit only if user asked

---

### Task 6: Docs tick + KeywordLine policy

**Files:**
- Tick success criteria in `docs/superpowers/specs/2026-08-15-typed-only-gameline-design.md`
- Confirm `KeywordLine` removed; spine uses `KeywordAbilities` / `KeywordAbility` only
- Brief note in Effect semantic CR that residual text strategy is dead (already linked)

- [ ] **Step 1:** Tick checkboxes; `rg "oracle_paragraph|Effect::Clause|ObjectMatch \\{[^}]*text:" packages/rs/mtg-compiler/src/ir` → no hits
- [ ] **Step 2:** Commit only if user asked

---

## Spec coverage (self-review)

| Spec item | Task |
|-----------|------|
| Ability/Effect Unknown units | 1 |
| Delete Clause/RawClause/text/oracle*/filter.text | 1–2 |
| Compile → Unknown + diagnostic snippet | 2 |
| Decompile structure-only; Unknown fails | 3 |
| leftover unknown; no keep_text honesty | 4 |
| Goldens structural; baseline pin | 5 |
| Success criteria tick | 6 |
| KeywordLine → KeywordAbilities/Unknown | 1–2, 6 |
| Condition RawCondition | 1 (type or Unknown) |

No TBD placeholders. Types consistent: `Unknown` unit variants throughout.
