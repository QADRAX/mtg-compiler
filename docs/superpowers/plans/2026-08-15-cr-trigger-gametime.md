# CR-aligned GameTime + TriggerPred Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace stringly `TriggerEvent` and thin `Duration` with shared CR-aligned `Instant`/`Span` and compositional `TriggerPred`.

**Architecture:** New `game_time` module owns the shared clock. `TriggerPred`/`EventExpr`/`Event` live beside abilities. Compile patterns and decompile emitters migrate to structured constructors; leftovers walk any `Unknown` in the time/event tree.

**Tech Stack:** Rust (`mtg-compiler`), serde JSON IR `0.3.0`, existing NP/filter types.

## Global Constraints

- IR version floor: `0.3.0`
- No recoverable English on trigger/time nodes (typed-only)
- `Unknown` units only; leftovers from any `Unknown` in Instant/Span/EventExpr
- No `delayed: bool`; delayed uses future `Instant`
- Subjects reuse `ObjectRef` / `ObjectFilter` / player subjects

---

## File map

| File | Role |
|------|------|
| `src/ir/game_time.rs` | `TurnWhose`, `TurnWhich`, `StepOrPhase`, `Instant`, `Span` |
| `src/ir/duration.rs` | Thin re-export / parse-emit helpers over `Span` |
| `src/ir/trigger_pred.rs` | `TriggerTiming`, `TriggerPred`, `EventExpr`, `Event`, subjects |
| `src/ir/ability.rs` | `when: Option<TriggerPred>`; delete `TriggerEvent` |
| `src/ir/effect.rs` | `Duration`→`Span`; drop `until_end_of_turn` bools where replaced |
| `src/ir/game_line.rs` | `IR_VERSION = "0.3.0"` |
| `compile/patterns/*` | Build `TriggerPred` |
| `decompile/wording/trigger.rs` + duration emit | Structured emit |
| `fixture_status.rs` | Walk Unknown in pred/time |

---

### Task 1: GameTime IR + Span

**Files:**
- Create: `packages/rs/mtg-compiler/src/ir/game_time.rs`
- Modify: `duration.rs`, `mod.rs`, `game_line.rs`
- Test: `tests_unit/ir/game_time.rs` (or extend `duration_x_def.rs`)

- [ ] Step 1: Failing serde tests for `Instant::BeginningOf` (combat, you, this) and `Span::UntilEndOf` (turn), `ForTurns`, `Until` next upkeep
- [ ] Step 2: Implement `game_time` types; rewrite `Duration` as type alias or enum that is `Span` with parse/emit helpers mapping old English
- [ ] Step 3: Bump `IR_VERSION` to `0.3.0`
- [ ] Step 4: `cargo test -p mtg-compiler game_time duration -- --nocapture`
- [ ] Step 5: Commit

### Task 2: TriggerPred IR

**Files:**
- Create: `packages/rs/mtg-compiler/src/ir/trigger_pred.rs`
- Modify: `ability.rs`, `mod.rs`
- Test: `tests_unit/ir/trigger_pred.rs`

- [ ] Step 1: Failing tests for ETB this, begin combat, Or(enters,attacks), cast+targets, draw ordinal 2
- [ ] Step 2: Implement types; replace `TriggerEvent` on `TriggeredAbility`; helpers `Ability::triggered`
- [ ] Step 3: Temporary compile breaks expected — next tasks fix call sites
- [ ] Step 4: Commit when ability module + unit tests compile in isolation (or with stubs)

### Task 3: Migrate compile + leftovers

**Files:** all `compile/patterns/*` using `TriggerEvent`; `fixture_status.rs`; effect_text Duration call sites

- [ ] Step 1: Map each old slug → `TriggerPred` constructor
- [ ] Step 2: Unknown chunks → `EventExpr::Unknown`
- [ ] Step 3: Walk leftovers for Unknown in pred/time/span
- [ ] Step 4: `cargo test -p mtg-compiler --lib`

### Task 4: Decompile emitters

**Files:** `decompile/wording/trigger.rs`, `effects.rs`, `joins.rs`

- [ ] Step 1: Emit Instant/Span/EventExpr
- [ ] Step 2: Remove string slug match table
- [ ] Step 3: Tests for emit round-trips of core triggers

### Task 5: Goldens + verify

- [ ] Step 1: Update golden `game-line.json` `when` shapes + `irVersion`
- [ ] Step 2: Demote/pin baseline as needed
- [ ] Step 3: `cargo test -p mtg-compiler` green
- [ ] Step 4: Commit

## Spec

[2026-08-15-cr-trigger-gametime-design.md](../specs/2026-08-15-cr-trigger-gametime-design.md)
