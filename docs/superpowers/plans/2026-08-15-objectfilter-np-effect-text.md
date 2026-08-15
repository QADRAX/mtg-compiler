# ObjectFilter NP + effect_text split — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Big-bang migrate all `Effect.filter: String` and `EffectTo::Filter { you_and_other }` to `ObjectFilter`, unify NP parse/emit, and split `effect_text.rs` into a module tree — without dual fields or compat shims.

**Architecture:** New `src/np/` owns `parse` + `emit` for `ObjectFilter`. Compile effects/triggers and decompile wording both call it. IR breaks in one shot; goldens rewritten via `write-golden`. `effect_text/` keeps identical `try_one` order while moving arms into domain files.

**Tech Stack:** Rust (`mtg-compiler`), existing `ObjectFilter` in `ir/filter.rs`, catalogs via `lexicon::pluralize_head`, CLI `write-golden` / `check-baseline msh`.

**Spec:** `docs/superpowers/specs/2026-08-15-objectfilter-np-effect-text-design.md`

## Global Constraints

- No `filter: String` left on `Effect`; no `you_and_other` on `EffectTo`.
- No dual serialization / compat fields.
- `try_one` dispatch **order** must stay identical when splitting files.
- MSH baseline: `honestOk` and `goldenCount` must not drop.
- Work from `packages/rs`; commit only if the user explicitly asks.
- Out of scope: joins intent, TriggerEvent flats, Teamwork/Power-up generics, pronouns.

---

### Task 1: `np` module — emit extracted + round-trip tests

**Files:**
- Create: `packages/rs/mtg-compiler/src/np/mod.rs`
- Create: `packages/rs/mtg-compiler/src/np/emit.rs`
- Create: `packages/rs/mtg-compiler/src/np/parse.rs` (stubs OK; real parse in Task 3)
- Modify: `packages/rs/mtg-compiler/src/lib.rs` — `pub mod np;`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/trigger.rs` — call `crate::np::emit`
- Test: `packages/rs/mtg-compiler/src/np/emit.rs` (`#[cfg(test)]`) or `tests_unit/np.rs`

**Interfaces:**
- Consumes: `crate::ir::ObjectFilter`, `crate::lexicon::pluralize_head`
- Produces: `pub fn emit(filter: &ObjectFilter) -> Option<String>` (same behavior as today’s `emit_object_filter_np`)

- [ ] **Step 1: Write failing/locking tests for emit shapes**

```rust
#[test]
fn emit_creature_you_control() {
    let f = ObjectFilter {
        types: vec!["creature".into()],
        controller: Some("you".into()),
        ..Default::default()
    };
    assert_eq!(np::emit(&f).as_deref(), Some("creature you control"));
}

#[test]
fn emit_another_villain() {
    let f = ObjectFilter {
        types: vec!["creature".into()],
        subtypes: vec!["Villain".into()],
        another: true,
        ..Default::default()
    };
    assert_eq!(np::emit(&f).as_deref(), Some("another Villain"));
}
```

- [ ] **Step 2: Move `emit_object_filter_np` body into `np::emit`; re-export from trigger as thin wrapper if needed**

- [ ] **Step 3: Run** `cargo test -p mtg-compiler --lib np::` and wording trigger tests  
  Expected: PASS

- [ ] **Step 4: Commit only if user asked**

---

### Task 2: IR big-bang — `ObjectFilter` on Effect + EffectTo

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs` — every `filter: String` → `filter: ObjectFilter`
- Modify: `packages/rs/mtg-compiler/src/ir/target.rs`:

```rust
pub enum EffectTo {
    Filter { filter: ObjectFilter },
    EnchantedCreature,
    EquippedCreature,
}
```

- Touch every construct site (compiler will list errors): `effect_text.rs`, `static_grant.rs`, `static_generic.rs`, wording `effects.rs`, unit tests, fixtures later

**Interfaces:**
- Produces: new IR shape; code will not compile until Task 3–4

- [ ] **Step 1: Change IR types; do not add serde aliases for old fields**

- [ ] **Step 2: `cargo check -p mtg-compiler 2>&1 | head`** — expect many errors (inventory)

- [ ] **Step 3: Temporarily allow `ObjectFilter { text: Some(old_string), ..Default::default() }` at every former `filter: string` site so the crate compiles with string-in-text escape (bridge for Task 3 typed parse)**

Helper:

```rust
// ir/filter.rs or np/mod.rs
pub fn filter_text(s: impl Into<String>) -> ObjectFilter {
    ObjectFilter {
        text: Some(s.into()),
        ..Default::default()
    }
}
```

- [ ] **Step 4: Update decompile to `np::emit` / print `filter.text` when only text set so round-trips still work**

- [ ] **Step 5: `cargo test -p mtg-compiler --tests`** — may need golden updates if JSON shape changed; if goldens fail, proceed to Task 5 batch rewrite after Task 3–4 preferred, or rewrite now with text-only filters

---

### Task 3: Shared `np::parse` + typed compile paths

**Files:**
- Modify: `packages/rs/mtg-compiler/src/np/parse.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text.rs` (or split modules) — destroy/exile/pump/sacrifice/tap/…
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/static_grant.rs`, `static_generic.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs` — call `np::parse` where overlapping

**Interfaces:**
- Produces: `pub fn parse(np: &str) -> ObjectFilter`  
  - Typed when possible; else `filter_text(np)`
  - Must cover: `target creature`, `creature you control`, `another Villain`, `nontoken artifact you control`, type OR (`instant or sorcery`), `with flying`

- [ ] **Step 1: Failing tests for parse**

```rust
#[test]
fn parse_target_creature_you_control() {
    let f = np::parse("target creature you control");
    assert_eq!(f.types, vec!["creature"]);
    assert_eq!(f.controller.as_deref(), Some("you"));
    assert!(f.text.is_none());
}
```

- [ ] **Step 2: Implement `np::parse` by lifting logic from `triggered_generic::parse_trigger_np` / effect helpers**

- [ ] **Step 3: Replace destroy/exile/pump/etc. compile sites to use `np::parse` instead of raw string / `filter_text` only**

- [ ] **Step 4: Replace `EffectTo::Filter { you_and_other }` builders with structured filters (Heroes → subtype Hero + another + controller)**

- [ ] **Step 5: `cargo test -p mtg-compiler --lib`** Expected: PASS unit; goldens may still fail until Task 5

---

### Task 4: Decompile — delete weak typed filter; one emit path

**Files:**
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/static_grant.rs` if needed
- Modify: `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs`

**Interfaces:**
- Consumes: `np::emit`
- Removes: `emit_typed_filter` body (replace callers)

- [ ] **Step 1: `emit_effect_to`:**

```rust
EffectTo::Filter { filter } => np::emit(filter),
```

- [ ] **Step 2: Destroy/Exile/Pump/Fight/… use `np::emit(&filter)?` with articles/verbs as today**

- [ ] **Step 3: Wording unit tests construct `ObjectFilter` not strings**

- [ ] **Step 4: `cargo test -p mtg-compiler --tests`** (goldens next task if still failing)

---

### Task 5: Rewrite goldens + baseline

**Files:**
- All affected `fixtures/cards/**/game-line.json`

- [ ] **Step 1: Batch write-golden for goldens that fail harness**

From `packages/rs`:

```powershell
cargo test -p mtg-compiler --lib tests::golden_harnesses_compile_equal_game_line -- --nocapture 2>&1 |
  Select-String "golden mismatch"
# For each slug: cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden <slug>
```

Or script over all `compileGolden: true` fixtures.

- [ ] **Step 2:** `cargo test -p mtg-compiler --tests` — Expected: PASS

- [ ] **Step 3:** `cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- check-baseline msh` — Expected: `ok`

- [ ] **Step 4:** `cargo run -q -p mtg-compiler-cli --bin honest_hist -- msh` — note `honestOk` ≥ 160

---

### Task 6: Split `effect_text` into module tree

**Files:**
- Create: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` (was `effect_text.rs`)
- Create domain files per spec: `destroy.rs`, `pump.rs`, `create.rs`, `counters.rs`, `life_draw.rs`, `mana.rs`, `control_combat.rs`, `opaque_keep.rs`
- Delete: monolito `effect_text.rs` after move
- Keep: `pub use` of `parse_effect_text` / `split_instructions` from `compile/mod.rs`

**Interfaces:**
- `try_one` stays in `effect_text/mod.rs` with **same arm order**; bodies are `super::destroy::try_*` etc.

- [ ] **Step 1: Move file to `effect_text/mod.rs` without behavior change; tests green**

- [ ] **Step 2: Extract one domain at a time (destroy first); run tests after each extract**

- [ ] **Step 3: Final `cargo test -p mtg-compiler --tests` + `check-baseline msh`**

---

## Spec coverage

| Spec requirement | Task |
|------------------|------|
| `np` parse + emit shared | 1, 3, 4 |
| Effect `filter: ObjectFilter` | 2, 3 |
| EffectTo without `you_and_other` | 2, 3, 4 |
| effect_text module tree | 6 |
| Big-bang goldens | 5 |
| Baseline hold | 5, 6 |
| No join/TriggerEvent work | (deferred) |

## Execution handoff

Plan saved to `docs/superpowers/plans/2026-08-15-objectfilter-np-effect-text.md`.

**Two execution options:**

1. **Subagent-Driven (recommended)** — fresh subagent per task, review between tasks  
2. **Inline Execution** — this session, executing-plans with checkpoints  

Which approach?
