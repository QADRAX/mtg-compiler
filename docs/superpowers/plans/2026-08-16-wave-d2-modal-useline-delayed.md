# Wave D2 — Modal / UseLine / Delayed / ResolutionKind Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Type `Modal.choose` and `UseLine`, replace `ReturnToBattlefield.at_next_end_step` with `DelayedTrigger(at(next_end_step))`, add `ResolutionKind` on play lines; bump IR to `0.8.1`.

**Architecture:** Four parallel IR migrations in one bump. Modal choose becomes `{ count, gate }`. UseLine uses `UseMechanism` + `CostCombo` + `Zone`. End-step return becomes a nested delayed trigger (delete the bool). Play lines carry `ResolutionKind` with Cast→UsesStack and PlayLand→SpecialAction defaults.

**Tech Stack:** Rust `mtg-compiler`, serde JSON goldens, MSH `promote-set` / `check-baseline`.

**Specs:**
- [`docs/superpowers/specs/2026-08-16-wave-d2-modal-useline-delayed-design.md`](../specs/2026-08-16-wave-d2-modal-useline-delayed-design.md)
- [`docs/superpowers/specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md`](../specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md) — Wave D2

## Global Constraints

- `ModalChoose` compositional — **not** a flat string enum of oracle phrases
- UseLine: `mechanism: UseMechanism` + `cost: CostCombo` + `from: Zone` — **no** English strings
- Delete `at_next_end_step` / `atNextEndStep` entirely
- `ResolutionKind` on **play lines only** (abilities = Wave E)
- `Unknown` / gap markers — **no** English payload
- Bullseye activated `dealer: Filter {}` untouched (Wave E / H5)
- M.O.D.O.K. opponents-control static untouched (Wave E)
- Do not migrate `AddMana.spend_only` / mana AST
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Release build before promote-set
- After promote: bump **every** fixture `irVersion` to `0.8.1` (D1 lesson)
- Pre-wave closedOk baseline **113** — document if drop
- IR bump **0.8.1** at end (Task 5)

---

## File map

| File | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/modal_choose.rs` | **Create** — `ModalChoose`, `ChooseCount`, `ChooseGate` |
| `packages/rs/mtg-compiler/src/ir/ability.rs` | `Modal.choose: ModalChoose` |
| `packages/rs/mtg-compiler/src/ir/use_line.rs` | Typed `UseMechanism` + `CostCombo` + `Zone` |
| `packages/rs/mtg-compiler/src/ir/resolution.rs` | **Create** — `ResolutionKind` |
| `packages/rs/mtg-compiler/src/ir/play_line.rs` | Add `resolution` field |
| `packages/rs/mtg-compiler/src/ir/effect.rs` | Delete `at_next_end_step` on `ReturnToBattlefield` |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | Re-exports |
| `packages/rs/mtg-compiler/src/compile/patterns/modal_teamwork.rs` | Build `ModalChoose` |
| `packages/rs/mtg-compiler/src/compile/patterns/flashback.rs` | Typed UseLine |
| `packages/rs/mtg-compiler/src/compile/patterns/landcycling.rs` | Typed UseLine |
| `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` | Return peel → DelayedTrigger |
| `packages/rs/mtg-compiler/src/decompile/wording/trigger.rs` | `emit_choose(&ModalChoose)` |
| `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` | Return without bool; DelayedTrigger next-end-step |
| `packages/rs/mtg-compiler/src/decompile/wording/joins.rs` | Exile + DelayedTrigger join |
| `packages/rs/mtg-compiler/src/ir/game_line.rs` | `IR_VERSION = "0.8.1"` (Task 5) |
| `schema/game-line.schema.json` | `irVersion` 0.8.1 |
| Tests under `tests_unit/ir/`, `compile/`, `decompile/` | Per task |
| `fixtures/cards/**/game-line.json` | Promote + full version bump |

---

### Task 1: IR + peels/emit — `ModalChoose`

**Files:**
- Create: `packages/rs/mtg-compiler/src/ir/modal_choose.rs`
- Create: `packages/rs/mtg-compiler/tests_unit/ir/modal_choose.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/ability.rs` — `Modal.choose: ModalChoose`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/modal_teamwork.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/trigger.rs` — `emit_choose`
- Update any constructors / tests that pass `choose: "one".into()` etc.

**Interfaces:**
- Produces:
```rust
pub struct ModalChoose {
    pub count: ChooseCount,
    pub gate: Option<ChooseGate>,
}
pub enum ChooseCount { One, Two, OneOrBoth, UpToThatMany, UpToX, Unknown }
pub enum ChooseGate { IfTeamwork, NotChosenThisTurn, Unknown }
impl ModalChoose {
    pub fn one() -> Self { Self { count: ChooseCount::One, gate: None } }
    pub fn one_or_both_if_teamwork() -> Self {
        Self { count: ChooseCount::OneOrBoth, gate: Some(ChooseGate::IfTeamwork) }
    }
    // … helpers for other corpus rows
}
```
- Serde: `ModalChoose` as struct with `rename_all = "camelCase"`; enums `tag = "kind"`, `snake_case`

- [ ] **Step 1: Failing serde test**

```rust
use crate::ir::*;

#[test]
fn modal_choose_teamwork_roundtrips() {
    let m = Modal {
        choose: ModalChoose::one_or_both_if_teamwork(),
        modes: vec![Mode::with_effects(vec![Effect::GainLife { amount: 1 }])],
    };
    let v = serde_json::to_value(&m).unwrap();
    assert_eq!(v["choose"]["count"]["kind"], "one_or_both");
    assert_eq!(v["choose"]["gate"]["kind"], "if_teamwork");
    let back: Modal = serde_json::from_value(v).unwrap();
    assert_eq!(back, m);
}
```

Wire `#[path]` from `modal_choose.rs`.

- [ ] **Step 2: Run — expect FAIL**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml modal_choose_teamwork_roundtrips -- --nocapture
```

- [ ] **Step 3: Implement types + migrate call sites**

`choose_kind` in `modal_teamwork.rs` becomes:

```rust
fn choose_kind(lower: &str) -> ModalChoose {
    if lower.contains("teamwork") && lower.contains("choose both") {
        ModalChoose::one_or_both_if_teamwork()
    } else if lower.contains("choose one or both") {
        ModalChoose { count: ChooseCount::OneOrBoth, gate: None }
    } else if lower.contains("choose up to that many") {
        ModalChoose { count: ChooseCount::UpToThatMany, gate: None }
    } else if lower.contains("choose up to x") {
        ModalChoose { count: ChooseCount::UpToX, gate: None }
    } else if lower.contains("hasn't been chosen") || lower.contains("not been chosen") {
        ModalChoose {
            count: ChooseCount::One,
            gate: Some(ChooseGate::NotChosenThisTurn),
        }
    } else if lower.contains("choose two") {
        ModalChoose { count: ChooseCount::Two, gate: None }
    } else {
        ModalChoose::one()
    }
}
```

`emit_choose`:

```rust
pub(crate) fn emit_choose(choose: &ModalChoose) -> Option<String> {
    match (&choose.count, &choose.gate) {
        (ChooseCount::One, None) => Some("Choose one \u{2014}".into()),
        (ChooseCount::OneOrBoth, None) => Some("Choose one or both \u{2014}".into()),
        (ChooseCount::OneOrBoth, Some(ChooseGate::IfTeamwork)) => Some(
            "Choose one. If this spell was cast using teamwork, choose both instead.".into(),
        ),
        (ChooseCount::One, Some(ChooseGate::NotChosenThisTurn)) => {
            Some("Choose one that hasn't been chosen this turn \u{2014}".into())
        }
        (ChooseCount::Two, None) => Some("Choose two \u{2014}".into()),
        (ChooseCount::UpToThatMany, None) => Some("Choose up to that many \u{2014}".into()),
        (ChooseCount::UpToX, None) => Some("Choose up to X \u{2014}".into()),
        (ChooseCount::Unknown, _) | (_, Some(ChooseGate::Unknown)) => None,
        _ => None,
    }
}
```

(Adjust UpTo phrasing to match current closedOk emit if goldens already differ — prefer existing English from corpus emit before this change.)

- [ ] **Step 4: PASS focused + lib compile**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml modal_choose -- --nocapture
```

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(ir): ModalChoose count+gate replaces choose string"
```

---

### Task 2: IR + peels/emit — typed `UseLine`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/use_line.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/flashback.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/landcycling.rs`
- Modify: emit sites for use lines (search `use_lines` / `Flashback` in `decompile/`)
- Create/extend: `packages/rs/mtg-compiler/tests_unit/ir/use_line.rs`

**Interfaces:**
```rust
pub enum UseMechanism { Flashback, BasicLandcycling, Unknown }

pub enum UseLine {
    CastAlt { mechanism: UseMechanism, cost: CostCombo, from: Zone },
    ActivateInHand { mechanism: UseMechanism, cost: CostCombo, from: Zone },
}

impl UseLine {
    pub fn flashback(cost: CostCombo) -> Self {
        Self::CastAlt {
            mechanism: UseMechanism::Flashback,
            cost,
            from: Zone::Graveyard,
        }
    }
    pub fn basic_landcycling(cost: CostCombo) -> Self { /* Hand + ActivateInHand */ }
}
```

- [ ] **Step 1: Failing test** — Think Twice–shaped flashback roundtrip:

```rust
#[test]
fn flashback_useline_roundtrips() {
    let u = UseLine::flashback(CostCombo::mana("{2}{U}"));
    let v = serde_json::to_value(&u).unwrap();
    assert_eq!(v["kind"], "cast_alt");
    assert_eq!(v["mechanism"]["kind"], "flashback");
    assert_eq!(v["from"], "graveyard");
    assert_eq!(v["cost"]["kind"], "atom");
    let back: UseLine = serde_json::from_value(v).unwrap();
    assert_eq!(back, u);
}
```

- [ ] **Step 2: Run — FAIL**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml flashback_useline_roundtrips -- --nocapture
```

- [ ] **Step 3: Implement + update peels**

Flashback peel:

```rust
let cost = /* parse mana string from remainder as today */;
Some(PatternMatch {
    pattern_id: "",
    abilities: vec![],
    use_lines: vec![UseLine::flashback(CostCombo::mana(cost))],
    cost_patch: None,
})
```

Same for landcycling. Update any decompile of use lines to read `CostCombo` / `UseMechanism` (mana emit via existing cost helpers if present; else format `CostAtom::Mana`).

- [ ] **Step 4: PASS**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml flashback -- --nocapture
```

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(ir): typed UseLine mechanism+CostCombo+Zone"
```

---

### Task 3: Delete `at_next_end_step` → `DelayedTrigger`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs` — remove bool field from `ReturnToBattlefield`
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` — `try_return_to_battlefield`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/joins.rs`
- Modify: all tests constructing `at_next_end_step: true/false`
- Test: `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs` and/or decompile wording

**Interfaces:**
- When return text contains “at the beginning of the next end step”, peel returns:

```rust
Effect::DelayedTrigger {
    when: TriggerPred::at(Instant::next_end_step()),
    effects: vec![Effect::ReturnToBattlefield {
        what: printed_ref(...),
        tapped,
    }],
}
```

- Emit: `DelayedTrigger` whose `when` is `At` + `BeginningOf(next_end_step)` emits inner return **plus** the end-step clause (or join Exile + DelayedTrigger into one sentence matching oracle).
- `ReturnToBattlefield` alone never appends end-step English.
- Helper optional: `fn is_next_end_step_delayed(when: &TriggerPred) -> bool`

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn return_at_next_end_step_becomes_delayed_trigger() {
    let fx = parse_effect_text(
        "Return that card to the battlefield under its owner's control at the beginning of the next end step.",
    );
    assert!(matches!(
        &fx[0],
        Effect::DelayedTrigger {
            when: TriggerPred { timing: TriggerTiming::At, .. },
            effects,
        } if matches!(effects.as_slice(), [Effect::ReturnToBattlefield { .. }])
    ));
}

#[test]
fn emit_delayed_return_includes_end_step_clause() {
    let e = Effect::DelayedTrigger {
        when: TriggerPred::at(Instant::next_end_step()),
        effects: vec![Effect::ReturnToBattlefield {
            what: ObjectRef::SameAs { /* use existing SameAs / fixture pattern for exiled_by_effect */ },
            tapped: false,
        }],
    };
    let s = emit_effect(&e, &ctx).unwrap(); // use repo helper name
    assert!(s.contains("at the beginning of the next end step"));
}
```

(Adapt `ObjectRef` / parse / emit helpers to in-repo names.)

- [ ] **Step 2: Run — FAIL** (bool field still present or peel wrong)

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml return_at_next_end_step -- --nocapture
```

- [ ] **Step 3: Implement** — delete field; update peel/emit/joins; grep repo for `at_next_end_step` / `atNextEndStep` until zero matches in `packages/` and tests.

- [ ] **Step 4: PASS**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml -- return_at_next_end_step delayed -- --nocapture
```

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(ir): DelayedTrigger replaces at_next_end_step bool"
```

---

### Task 4: `ResolutionKind` on play lines

**Files:**
- Create: `packages/rs/mtg-compiler/src/ir/resolution.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/play_line.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`
- Modify: play-line constructors (`cast_permanent`, `play_land`, …)
- Test: `packages/rs/mtg-compiler/tests_unit/ir/resolution.rs` or play_line tests

**Interfaces:**
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionKind {
    #[default]
    UsesStack,
    ManaAbility,
    SpecialAction,
    StaticContinuous,
}
```

On `PlayLine::Cast` and `PlayLand`, add:

```rust
#[serde(default, skip_serializing_if = "resolution_is_default_for_kind")]
resolution: ResolutionKind,
```

Or simpler: always set explicitly in constructors; skip serialize when Cast+UsesStack or PlayLand+SpecialAction via custom skip fns:

```rust
fn skip_cast_resolution(r: &ResolutionKind) -> bool {
    matches!(r, ResolutionKind::UsesStack)
}
fn skip_land_resolution(r: &ResolutionKind) -> bool {
    matches!(r, ResolutionKind::SpecialAction)
}
```

`play_land(...)` sets `resolution: ResolutionKind::SpecialAction`.  
`cast_*` sets `UsesStack`.

- [ ] **Step 1: Failing test**

```rust
#[test]
fn play_land_defaults_special_action() {
    let pl = PlayLine::play_land(/* minimal args from existing tests */);
    match pl {
        PlayLine::PlayLand { resolution, .. } => {
            assert_eq!(resolution, ResolutionKind::SpecialAction);
        }
        other => panic!("{other:?}"),
    }
}
```

- [ ] **Step 2: Run — FAIL**

- [ ] **Step 3: Implement field + constructors + fix call sites**

- [ ] **Step 4: PASS**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml play_land_defaults_special_action -- --nocapture
```

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(ir): ResolutionKind on PlayLine"
```

---

### Task 5: IR 0.8.1 + promote MSH + full irVersion bump + roadmap

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/game_line.rs` — `IR_VERSION = "0.8.1"`
- Modify: `schema/game-line.schema.json`
- Fixtures via promote + mechanical bump of any leftover `0.8.0`
- Modify: design status → Shipped; roadmap D2 shipped notes

- [ ] **Step 1: Bump version** in Rust + schema

- [ ] **Step 2: Release + promote + baseline**

```powershell
cargo build -p mtg-compiler-cli --release --bin mtg-compiler --manifest-path packages/rs/Cargo.toml
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- promote-set msh
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
```

- [ ] **Step 3: Bump remaining fixtures**

Ensure **zero** files under `fixtures/cards/**/game-line.json` still say `"irVersion": "0.8.0"` (or older). Use the same approach as D1 fix commit `cd334ae` if promote skips non-honest/core.

Spot-check:
- Think Twice `useLines` typed
- A modal card `choose` object
- Wiccan / Flying Car: no `atNextEndStep`; has `delayed_trigger`

- [ ] **Step 4: Full lib tests**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
```

- [ ] **Step 5: Docs + commit**

```powershell
git commit -m "feat(ir): 0.8.1 modal/UseLine/delayed/ResolutionKind; promote MSH"
```

---

## Spec coverage

| Spec item | Task |
|-----------|------|
| `ModalChoose` / ChooseCount / ChooseGate | 1 |
| Typed UseLine | 2 |
| Delete `at_next_end_step` → DelayedTrigger | 3 |
| `ResolutionKind` on PlayLine | 4 |
| IR 0.8.1 + promote + full irVersion | 5 |
| No ability ResolutionKind / AddMana / Bullseye dealer | constraints |

## Out of scope reminders

- Do not change Bullseye activated `dealer: Filter {}`
- Do not put `ResolutionKind` on abilities
- Do not migrate AddMana strings
- Do not invent 614.12 peels
