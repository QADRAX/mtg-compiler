# Wave C — May / You do Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace template `MaySacrificeOrDiscard` / `MayPay` / `IfYouDo` with compositional `May { ActionCombo }` + `Conditional(DidPrecedingMay)` / `DelayedTrigger(YouDidPrecedingMay)`; bump IR to `0.7.0`.

**Architecture:** Optional actions reuse Wave B `ActionCombo`. Same-resolution follow-ups use `Effect::Conditional` + `CondPred::DidPrecedingMay`. Reflexive “When you do” (603.12) uses `Effect::DelayedTrigger` + `Event::YouDidPrecedingMay` on existing `TriggerPred`. Big-bang delete of old May* kinds — no dual-read.

**Tech Stack:** Rust `mtg-compiler`, serde JSON goldens, MSH `promote-set` / `check-baseline`.

**Specs:**
- [`docs/superpowers/specs/2026-08-16-may-you-do-wave-c-design.md`](../specs/2026-08-16-may-you-do-wave-c-design.md)
- [`docs/superpowers/specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md`](../specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md) — Wave C sketch

## Global Constraints

- Delete only template May*: `MaySacrificeOrDiscard`, `MayPay`, `IfYouDo` — **not** `MayPlay` / effect `optional` flags
- `ActionCombo` / `CostAtom::Unknown` — **no** English payload
- Bullseye activated `dealer: Filter {}` untouched (Wave E / H5)
- M.O.D.O.K. opponents-control static untouched (Wave E)
- No `YouDoFollowup` facade; no `linkGroup` (adjacency only)
- `DelayedTrigger` in C only needs `YouDidPrecedingMay` (full delayed library = D / X3)
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Release build before promote-set / corpus
- Pre-wave closedOk baseline **113** — document if Unknown forces a drop
- IR bump **0.7.0** at end (Task 5)

---

## File map

| File | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/effect.rs` | Add `May` / `Conditional` / `DelayedTrigger`; delete old May* / `IfYouDo` |
| `packages/rs/mtg-compiler/src/ir/condition.rs` | `CondPred::DidPrecedingMay` |
| `packages/rs/mtg-compiler/src/ir/trigger_pred.rs` | `Event::YouDidPrecedingMay` |
| `packages/rs/mtg-compiler/src/ir/costs.rs` | Helpers if needed (`ActionCombo` already exists) |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | Re-exports if any |
| `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` | Peels → new shapes; `try_may_then_you_do` |
| `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` | Emit `May` / `Conditional` / `DelayedTrigger` |
| `packages/rs/mtg-compiler/src/decompile/wording/joins.rs` | Join May + Conditional / DelayedTrigger |
| `packages/rs/mtg-compiler/src/decompile/wording/costs.rs` | `emit_action_combo` for “you may …” (or shared helper) |
| `packages/rs/mtg-compiler/src/fixture_status.rs` / `opaque.rs` | Match arms |
| `packages/rs/mtg-compiler/src/ir/game_line.rs` | `IR_VERSION = "0.7.0"` (Task 5) |
| `schema/game-line.schema.json` | `irVersion` 0.7.0 |
| `packages/rs/mtg-compiler/tests_unit/ir/effect_may.rs` (or extend effect tests) | Serde roundtrips |
| `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs` | Parse May + follow-up |
| `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs` | Emit joins |
| `fixtures/cards/sets/msh/{bullseye,k-un-lun,vision-of-love,ant-man}-*/game-line.json` | New shapes |

---

### Task 1: IR — `May` / `Conditional` / `DelayedTrigger` + preds (+ serde tests)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/condition.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/trigger_pred.rs`
- Create or extend: `packages/rs/mtg-compiler/tests_unit/ir/effect_may.rs` (wire `#[path]` from `effect.rs` or `condition.rs`)

**Interfaces:**
- Produces (keep old May* compiling until Task 4):
  - `Effect::May { action: ActionCombo }`
  - `Effect::Conditional { condition: Condition, effects: Vec<Effect> }`
  - `Effect::DelayedTrigger { when: TriggerPred, effects: Vec<Effect> }`
  - `CondPred::DidPrecedingMay`
  - `Event::YouDidPrecedingMay`
- Helpers:
  - `TriggerPred::when_you_did_preceding_may() -> TriggerPred` using `TriggerTiming::When` + `EventExpr::atom(YouDidPrecedingMay)`

- [ ] **Step 1: Failing tests**

```rust
use crate::ir::*;

#[test]
fn may_action_combo_roundtrips() {
    let e = Effect::May {
        action: ActionCombo(CostCombo::or(vec![
            CostCombo::atom(CostAtom::Sacrifice {
                filter: ObjectMatch {
                    characteristics: Characteristics {
                        types: vec!["artifact".into()],
                        ..Default::default()
                    },
                    ..Default::default()
                },
            }),
            CostCombo::atom(CostAtom::Discard {
                filter: ObjectMatch {
                    kind: ObjectKind::Card,
                    characteristics: Characteristics {
                        not_types: vec!["land".into()],
                        ..Default::default()
                    },
                    ..Default::default()
                },
            }),
        ])),
    };
    let v = serde_json::to_value(&e).unwrap();
    assert_eq!(v["kind"], "may");
    assert_eq!(v["action"]["kind"], "or");
    let back: Effect = serde_json::from_value(v).unwrap();
    assert_eq!(back, e);
}

#[test]
fn conditional_did_preceding_may_roundtrips() {
    let e = Effect::Conditional {
        condition: Condition::atom(CondPred::DidPrecedingMay),
        effects: vec![Effect::DrawCards {
            amount: 1,
            quantity: None,
        }],
    };
    let v = serde_json::to_value(&e).unwrap();
    assert_eq!(v["kind"], "conditional");
    assert_eq!(v["condition"]["pred"]["kind"], "did_preceding_may");
}

#[test]
fn delayed_trigger_you_did_preceding_may_roundtrips() {
    let e = Effect::DelayedTrigger {
        when: TriggerPred::when_you_did_preceding_may(),
        effects: vec![],
    };
    let v = serde_json::to_value(&e).unwrap();
    assert_eq!(v["kind"], "delayed_trigger");
    assert_eq!(v["when"]["timing"], "when");
    assert_eq!(v["when"]["event"]["event"]["kind"], "you_did_preceding_may");
}
```

(Adjust `DrawCards` / TriggerPred JSON paths to match actual serde field names in-repo.)

- [ ] **Step 2: Run tests — expect FAIL**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml may_action_combo_roundtrips -- --nocapture
```

- [ ] **Step 3: Implement IR additions** (do **not** delete old May* yet)

- [ ] **Step 4: PASS tests**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml did_preceding -- --nocapture
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml delayed_trigger_you_did -- --nocapture
```

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(ir): May, Conditional, DelayedTrigger + DidPrecedingMay"
```

---

### Task 2: Compile peels → new shapes

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` — `try_may_sacrifice_or_discard`, `try_may_pay`, `try_may_then_you_do` (names may vary)
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs` (or new test module)

**Interfaces:**
- Consumes: Task 1 types; `np::parse` for sacrifice/discard NPs; `parse_costs` / CostAtom builders for pay mana
- Produces: effect lists `[May, Conditional|DelayedTrigger]` instead of `[May*, IfYouDo]`

- [ ] **Step 1: Failing tests** — Bullseye-shaped and Ant-Man-shaped strings

```rust
#[test]
fn parses_may_sacrifice_or_discard_when_you_do() {
    let text = "You may sacrifice an artifact or discard a nonland card. When you do, CARDNAME deals 2 damage to any target.";
    // Use parse_effect_text or the may-then-you-do helper as wired in-repo.
    let fx = parse_effect_text(text); // or parse_effect_text_with_deixis
    assert!(matches!(fx[0], Effect::May { .. }));
    assert!(matches!(
        fx[1],
        Effect::DelayedTrigger {
            when: TriggerPred { timing: TriggerTiming::When, .. },
            ..
        }
    ));
}

#[test]
fn parses_may_pay_if_you_do() {
    let text = "You may pay {1}. If you do, put a +1/+1 counter on target creature.";
    let fx = parse_effect_text(text);
    assert!(matches!(fx[0], Effect::May { .. }));
    match &fx[1] {
        Effect::Conditional { condition, .. } => {
            assert!(matches!(
                condition,
                Condition::Atom {
                    pred: CondPred::DidPrecedingMay
                }
            ));
        }
        other => panic!("{other:?}"),
    }
}
```

- [ ] **Step 2: Implement peels**
  - `you may pay {N}` → `May { ActionCombo(CostCombo::mana(N)) }`
  - `you may sacrifice A or discard B` → `May { ActionCombo(Or(Sacrifice{np A}, Discard{np B})) }`
  - Split `When you do` / `If you do` from `try_may_then_you_do` (today’s `when: bool`) into DelayedTrigger vs Conditional
  - Filters: prefer `np::parse`; on failure use `CostAtom::Unknown` (no English)

- [ ] **Step 3: PASS compile unit tests**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml parses_may_ -- --nocapture
```

- [ ] **Step 4: Commit**

```powershell
git commit -m "feat(compile): May + Conditional/DelayedTrigger peels"
```

---

### Task 3: Emit + joins

**Files:**
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/joins.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/costs.rs` — add `emit_action_combo` (prefix without activation commas style as needed)
- Modify: `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs`

**Interfaces:**
- Consumes: Task 1–2 shapes
- Produces: English “you may …”, “If you do, …”, “When you do, …”

- [ ] **Step 1: Failing emit tests**

```rust
#[test]
fn emit_may_or_sacrifice_discard() {
    // Build Effect::May with Or(Sacrifice artifact, Discard nonland card)
    // assert emit contains "you may sacrifice" and "or discard"
}

#[test]
fn join_may_delayed_trigger_when_you_do() {
    // May + DelayedTrigger(YouDidPrecedingMay, damage…)
    // assert "When you do"
}

#[test]
fn join_may_conditional_if_you_do() {
    // May + Conditional(DidPrecedingMay, …)
    // assert "If you do"
}
```

- [ ] **Step 2: Implement**
  - `looks_like_may_then_you_do` → match `[May, Conditional]` | `[May, DelayedTrigger]`
  - Link phrase from kind: Conditional → `If you do`; DelayedTrigger with `YouDidPrecedingMay` → `When you do`
  - Standalone `emit_effect(May)` / Conditional / DelayedTrigger for non-joined paths
  - Do **not** emit English from Unknown atoms

- [ ] **Step 3: PASS**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml join_may_ -- --nocapture
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml emit_may_ -- --nocapture
```

- [ ] **Step 4: Commit**

```powershell
git commit -m "feat(decompile): emit May + If/When you do joins"
```

---

### Task 4: Delete old May* / IfYouDo + fix match arms

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs` — delete three old variants
- Grep-fix all match arms: `fixture_status.rs`, `opaque.rs`, `effect_text/mod.rs`, `joins.rs`, `effects.rs`, `triggered_generic.rs`, tests

**Interfaces:**
- Produces: codebase that no longer names `MaySacrificeOrDiscard` / `MayPay` / `IfYouDo`

- [ ] **Step 1: Grep inventory**

```powershell
rg "MaySacrificeOrDiscard|MayPay|IfYouDo|may_sacrifice_or_discard|may_pay|if_you_do" packages/rs fixtures --glob "*.{rs,json}"
```

- [ ] **Step 2: Delete variants; fix compile errors**

- [ ] **Step 3: Lib green**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
```

Expected: FAIL golden harnesses for Bullseye / Ant-Man / etc. until Task 5 promote — if harnesses assert compile==golden, either demote temporarily or promote in this task after release rebuild.

**Preferred:** release rebuild + `write-golden` for the four cards + any other fixtures still emitting old kinds, then lib green.

```powershell
cargo build -p mtg-compiler-cli --release --bin mtg-compiler --manifest-path packages/rs/Cargo.toml
foreach ($s in @('bullseye-death-dealer','k-un-lun-warrior','vision-of-love','ant-man-colony-commander')) {
  cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- write-golden $s
}
rg "may_sacrifice_or_discard|\"may_pay\"|if_you_do" fixtures/cards --glob game-line.json
```

Expected: no matches.

- [ ] **Step 4: Commit**

```powershell
git commit -m "feat(ir): remove MaySacrificeOrDiscard, MayPay, IfYouDo"
```

---

### Task 5: IR 0.7.0 + promote MSH + baseline

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/game_line.rs` — `IR_VERSION = "0.7.0"`
- Modify: `schema/game-line.schema.json` — `"const": "0.7.0"`
- Modify: fixtures + `fixtures/corpora/baselines/msh.json`
- Modify: roadmap Wave C sketch status if still “draft”

- [ ] **Step 1: Bump version**

- [ ] **Step 2: Release + promote + baseline**

```powershell
cargo build -p mtg-compiler-cli --release --bin mtg-compiler --manifest-path packages/rs/Cargo.toml
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- promote-set msh
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
```

- [ ] **Step 3: Full lib tests**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
```

- [ ] **Step 4: If closedOk &lt; 113, document in commit message**

- [ ] **Step 5: Mark design Approved/Shipped; commit**

```powershell
git commit -m "feat(ir): 0.7.0 May/You-do compositional wave; promote MSH"
```

---

## Spec coverage

| Spec item | Task |
|-----------|------|
| `Effect::May { ActionCombo }` | 1–2 |
| `Conditional` + `DidPrecedingMay` | 1–3 |
| `DelayedTrigger` + `YouDidPrecedingMay` | 1–3 |
| Delete old May* / IfYouDo | 4 |
| Bullseye / Ant-Man / K'un-Lun / Vision goldens | 4–5 |
| IR 0.7.0 + baseline | 5 |
| No YouDoFollowup / no H5 / no MayPlay migrate | constraints |

## Out of scope reminders

- Do not change Bullseye activated `dealer: Filter {}`
- Do not migrate `MayPlay` / optional keyword actions into `May`
- Do not add `linkGroup`
- Do not implement generic end-step DelayedTrigger beyond `YouDidPrecedingMay`
