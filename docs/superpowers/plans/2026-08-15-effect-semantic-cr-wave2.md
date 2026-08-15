# Effect semantic CR — Wave 2 (VariablePump → Pump) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Collapse `VariablePump` into typed `Pump` using `PumpAxis` + `XDef`, so +X pumps are queryable without keep-text; keep MSH baselines.

**Architecture:** Approach B from the effect-semantic-CR spec — extend existing `Pump` (do not keep a parallel variable kind). Fixed pumps become `PumpAxis::Fixed`; variable pumps use `PumpAxis::X` plus `x: Option<XDef>`. Residual `text` only when parse cannot close; honest strip clears `text` when emit-complete.

**Tech Stack:** Rust `mtg-compiler`, serde camelCase, CLI `write-golden <slug>` / `check-baseline msh` from `packages/rs`.

**Spec:** `docs/superpowers/specs/2026-08-15-effect-semantic-cr-design.md` (Wave 2 locked IR)

## Global Constraints

- MSH `honestOk` / `goldenCount` must not drop (`check-baseline msh`).
- No `write-golden --all`; rewrite only touched slugs.
- Out of this plan: waves 3–6 (`CopySpec`, `TypeChange`, zone verbs, `GrantAbility`); migrating `Pump.until_end_of_turn` → `Duration`.
- Commit only if the user explicitly asks.
- Locked: delete `VariablePump`; `PumpAxis::{Fixed,X}`; `x` required whenever either axis is `X`.
- Keep-text-only residual → `parse.keep_text_effect` (does not fail honest leftovers).

## File map

| Path | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/effect.rs` | Add `PumpAxis`; reshape `Pump`; delete `VariablePump` |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | Re-export `PumpAxis` if public |
| `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` | `try_variable_pump` → typed `Pump`; fixed `try_pump*` use `Fixed` |
| `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` | Emit axes + `where X is …` |
| `packages/rs/mtg-compiler/src/decompile/wording/joins.rs` | `Pump` pattern matches (field renames) |
| `packages/rs/mtg-compiler/src/honest.rs` / `opaque.rs` / `fixture_status.rs` | Drop `VariablePump`; treat `Pump.text` residual |
| `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs` | Assert typed War Machine / Cap shapes |
| Goldens | `war-machine-legacy-of-iron`, `captain-america-wings-of-freedom`, all fixed-pump fixtures |

---

### Task 1: IR — `PumpAxis` + reshape `Pump`; delete `VariablePump`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs` (re-export `PumpAxis`)

**Interfaces:**
- Produces:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum PumpAxis {
    Fixed { n: i64 },
    X { sign: i8 },
}

// Effect::Pump {
//   power: PumpAxis,
//   toughness: PumpAxis,
//   filter: ObjectFilter,
//   x: Option<XDef>,
//   until_end_of_turn: bool,
//   text: Option<String>,
// }
```

- Helpers on `Effect`:

```rust
pub fn pump_fixed(power: i64, toughness: i64, filter: ObjectFilter, ueot: bool) -> Effect
```

- [ ] **Step 1: Change IR** — replace `power: i64, toughness: i64` with `PumpAxis`; add `x`, `text`; delete `VariablePump` variant; `use crate::ir::x_def::XDef`.

- [ ] **Step 2: `cargo check -p mtg-compiler`** — Expected: many errors at Pump construction sites (Task 2)

- [ ] **Step 3: Commit only if user asked**

---

### Task 2: Compile — fixed pumps + typed variable pump

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs`
- Touch any pattern that builds `Effect::Pump { power: i64, … }` (compiler will list)

**Interfaces:**
- Fixed pump sites become:

```rust
Effect::Pump {
    power: PumpAxis::Fixed { n: power },
    toughness: PumpAxis::Fixed { n: toughness },
    filter: …,
    x: None,
    until_end_of_turn: …,
    text: None,
}
```

- Replace `try_variable_pump`:

```rust
fn try_variable_pump(lower: &str, text: &str) -> Option<Effect> {
    // Match: SUBJECT gets/get (+|-)?X/(+|-)?X|0 … until end of turn, where X is NAME's (power|toughness)
    // Parse power/toughness axes from +x/+x, +x/+0, -x/-x, etc.
    // Parse XDef from "where x is {name}'s {power|toughness}"
    // filter = np::parse(subject)
    // On full close: text: None; else text: Some(full) with whatever closed
}
```

- XDef construction:

```rust
XDef::Characteristic {
    of: ObjectRef::from_printed(name), // "War Machine" / "Captain America"
    which: CharacteristicKey::Power | Toughness,
}
```

- Possessive parse: strip trailing `'s` / `’s` from name segment before `power`/`toughness`.

- [ ] **Step 1: Write failing unit tests** in `tests_unit/compile/effect_text.rs`:

```rust
#[test]
fn war_machine_variable_pump_typed() {
    let fx = parse_effect_text(
        "another target creature you control gets +X/+0 until end of turn, where X is War Machine's power",
    );
    let Effect::Pump { power, toughness, x, text, until_end_of_turn, .. } = &fx[0] else {
        panic!("{:?}", fx);
    };
    assert!(matches!(power, PumpAxis::X { sign: 1 }));
    assert!(matches!(toughness, PumpAxis::Fixed { n: 0 }));
    assert!(*until_end_of_turn);
    assert!(text.is_none());
    assert!(matches!(
        x,
        Some(XDef::Characteristic { which: CharacteristicKey::Power, .. })
    ));
}

#[test]
fn captain_america_variable_pump_typed() {
    let fx = parse_effect_text(
        "each other Hero you control gets +X/+X until end of turn, where X is Captain America's toughness",
    );
    let Effect::Pump { power, toughness, x, text, .. } = &fx[0] else {
        panic!("{:?}", fx);
    };
    assert!(matches!(power, PumpAxis::X { sign: 1 }));
    assert!(matches!(toughness, PumpAxis::X { sign: 1 }));
    assert!(text.is_none());
    assert!(matches!(
        x,
        Some(XDef::Characteristic { which: CharacteristicKey::Toughness, .. })
    ));
}
```

- [ ] **Step 2: Run** `cargo test -p mtg-compiler war_machine_variable_pump` — Expected: FAIL

- [ ] **Step 3: Implement parse + migrate all fixed Pump constructors**

- [ ] **Step 4: Run unit tests** — Expected: PASS (goldens still fail)

- [ ] **Step 5: Commit only if user asked**

---

### Task 3: Decompile / honest / opaque / joins

**Files:**
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/joins.rs` (if `Pump` destructuring breaks)
- Modify: `packages/rs/mtg-compiler/src/honest.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/opaque.rs`
- Modify: `packages/rs/mtg-compiler/src/fixture_status.rs`

**Interfaces:**
- Emit `Pump`:

```text
{filter} {get|gets} {pt} [until end of turn][, where X is {name}'s {power|toughness}]
```

- `pt` formatting:
  - `Fixed{n}` / `Fixed{m}` → existing `format_pt` style (`+2/+2`, `+X` N/A)
  - `X{sign:1}` → `+X`; `X{sign:-1}` → `-X`; combine as `+X/+0`, `+X/+X`, etc.
- `where` clause only if `x.is_some()`; emit name from `ObjectRef::emit_short()` or filter text; characteristic word from `CharacteristicKey`.
- If `text` Some and non-empty → echo residual (trim trailing `.`) like other keep-text kinds.
- Honest strip: for `Pump { text, x, power, toughness, .. }` clear `text` when emit would succeed without residual (both axes typed; if any axis is `X` then `x` must be `Some`).
- Opaque: remove `VariablePump`; if `Pump` has keep-text-only (`text` Some and axes/`x` incomplete) → `keep_text_effect`.
- Joins: `Effect::Pump { until_end_of_turn: true, .. }` still matches (ignore new fields with `..`).

- [ ] **Step 1: Implement emit + strip + opaque**

- [ ] **Step 2: `cargo test -p mtg-compiler --tests`** — Expected: FAIL golden harness

- [ ] **Step 3: Commit only if user asked**

---

### Task 4: Rewrite goldens + baseline + spec tick

**Files:**
- Rewrite via CLI:
  - `war-machine-legacy-of-iron`
  - `captain-america-wings-of-freedom`
  - Every fixture with `"kind": "pump"` (fixed pumps now serialize `power`/`toughness` as objects)

Discover:

```bash
rg '"kind": "pump"' fixtures -l
rg '"kind": "variable_pump"' fixtures
```

**Commands** (from `packages/rs`):

```bash
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden <slug>
```

- [ ] **Step 1: Batch `write-golden` for all pump / former variable_pump slugs**

- [ ] **Step 2: Assert** no `"kind": "variable_pump"` left; variable anchors look like:

```json
{
  "kind": "pump",
  "power": { "kind": "x", "sign": 1 },
  "toughness": { "kind": "fixed", "n": 0 },
  "x": { "kind": "characteristic", "of": { "kind": "filter", "filter": { "text": "War Machine" } }, "which": "power" },
  "untilEndOfTurn": true,
  "filter": { … }
}
```

- [ ] **Step 3: Run**

```bash
cargo test -p mtg-compiler --tests
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- check-baseline msh
```

Expected: PASS; baseline unchanged.

- [ ] **Step 4: Tick** wave 2 success notes in `docs/superpowers/specs/2026-08-15-effect-semantic-cr-design.md` (anchors no longer keep-text for variable pump)

- [ ] **Step 5: Commit only if user asked**

---

## Plan self-review

**Spec coverage:** Wave 2 VariablePump collapse → Tasks 1–4; GainControl Duration already done earlier; waves 3–6 out.

**Placeholders:** None; anchors and JSON shape concrete.

**Type consistency:** `PumpAxis::{Fixed{n}, X{sign}}`; `XDef::Characteristic { of, which }`; `Pump.{power,toughness,filter,x,until_end_of_turn,text}`.
