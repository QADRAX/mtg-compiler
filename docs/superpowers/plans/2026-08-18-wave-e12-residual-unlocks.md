# Wave E12 residual — E3b park closure Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship IR **0.12.1** by closing E3b park items (activation cost reduction, draw-for-each, replacement counters, Armor Wars saga) with honest Δ closedOk; promote only at exit.

**Architecture:** Minimal new IR nodes (`AbilitiesCostLess`, `activate_reduction`, `ReplacementEvent::WouldPutCounters`, `ModifyPutCounters`); reuse `DrawCards.quantity`, `XDef::GreatestAmong`, `CostReduction`. TDD one template per step; measure after each CP.

**Tech Stack:** Rust `mtg-compiler`, Node corpus `packages/js/mtg-scryfall/scripts/corpus.mjs`, `check-baseline` / `promote-set msh`.

**Spec:** [`docs/superpowers/specs/2026-08-18-wave-e12-residual-unlocks-design.md`](../specs/2026-08-18-wave-e12-residual-unlocks-design.md)

## Global Constraints

- Quality gate **unchanged** (honesty, promote, `unknown_keyword`, strict NP `with`)
- Prefer open + diagnostic over dirty closes / English on the graph
- **IR `0.12.1` only at exit** — mid-CP stay on 0.12.0 fixtures
- KPI: pin follows honest Actual; no fake closedOk inflation
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Cargo: `--manifest-path packages/rs/Cargo.toml`
- Do **not** stage unrelated docs (`source-this-retirement.md`) or rustfmt-only pattern files
- Branch: `wave-e12-residual` from E3b tip; do not mix rustfmt noise commits

---

## File map

| Path | Role |
|------|------|
| `src/ir/effect.rs` | `AbilitiesCostLess`, `ModifyPutCounters` |
| `src/ir/replacement.rs` | `ReplacementEvent::WouldPutCounters` |
| `src/ir/ability.rs` | `ActivatedAbility.activate_reduction` |
| `src/ir/costs.rs` | Re-export / use `CostReduction` on activated |
| `src/compile/effect_text/mod.rs` | `try_draw_for_each`, `try_abilities_cost_less`, replacement peel |
| `src/compile/patterns/static_grant.rs` or `static_generic.rs` | Static continuous reductions |
| `src/compile/patterns/activated_generic.rs` | Trailing `This ability costs … less` |
| `src/compile/patterns/replacement_counters.rs` | **new** — Doc Samson peel |
| `src/decompile/wording/effects.rs` | Emit new effects + draw ForEach |
| `src/decompile/wording/mod.rs` | Activated suffix reduction emit |
| `src/fixture_status.rs` | Walk new IR fields |
| `tests_unit/compile/patterns/e12_*.rs` | Anchor tests |
| `fixtures/cards/sets/msh/armor-wars/` | CP4 fixture |
| `src/ir/game_line.rs` + `schema/game-line.schema.json` | **0.12.1 at exit** |

---

## Shared CP protocol

1. TDD: failing unit → implement → pass.
2. `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml`
3. Measure at CP end:
   ```powershell
   cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
   node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh --out reports/msh-closed-2026-08-18-e12-cpN
   ```
4. Report: `docs/superpowers/reports/msh-e12-cpN-2026-08-18.md`
5. Commit CP-only files. **No** IR bump / pin ratchet mid-wave.

---

### Task 1: CP0 — pointer on 0.12.0 tip

**Files:**
- Create: `docs/superpowers/reports/msh-e12-cp0-2026-08-18.md`

- [ ] **Step 1:** Confirm `reports/msh-closed-2026-08-18-e3b-verify/summary.md` shows closedOk **134**.
- [ ] **Step 2:** Write pointer: queue CP1–CP4 anchors (Raft, Hulk static, Armor Wars, Doc Samson); note Political Triumph already closed.
- [ ] **Step 3:** Commit spec + plan + CP0 (docs only).

```powershell
git checkout -b wave-e12-residual
git add docs/superpowers/specs/2026-08-18-wave-e12-residual-unlocks-design.md docs/superpowers/plans/2026-08-18-wave-e12-residual-unlocks.md docs/superpowers/reports/msh-e12-cp0-2026-08-18.md
git commit -m "docs(spec): E12 residual wave plan for E3b park closure"
```

---

### Task 2: CP1a — `Effect::AbilitiesCostLess` (Hulk static)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` (or `continuous_effect.rs`)
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/static_grant.rs` or `effects.rs`
- Modify: `packages/rs/mtg-compiler/src/fixture_status.rs`
- Create: `packages/rs/mtg-compiler/tests_unit/compile/patterns/e12_abilities_cost_less.rs`
- Wire: `src/compile/patterns/static_generic.rs` or `mod.rs` test path

**Interfaces:**
- Produces: `Effect::AbilitiesCostLess { amount, sources, ability_tags, other }`
- Parse: `Power-up abilities of other creatures you control cost {3} less to activate.`
- Emit: same sentence (power-up tag from `ability_tags`)

- [ ] **Step 1: Failing test**

```rust
#[test]
fn hulk_static_abilities_cost_less_is_typed() {
    let fx = crate::compile::parse_effect_text(
        "Power-up abilities of other creatures you control cost {3} less to activate.",
    );
    let Effect::AbilitiesCostLess { amount, ability_tags, other, sources } = &fx[0] else {
        panic!("{:?}", fx);
    };
    assert_eq!(amount, "{3}");
    assert_eq!(ability_tags, ["power_up"]);
    assert!(other);
    assert_eq!(sources.characteristics.types, ["creature"]);
    assert_eq!(sources.context.controller, Some(ControllerRef::You));
}
```

- [ ] **Step 2:** Run `cargo test -p mtg-compiler e12_abilities_cost_less --manifest-path packages/rs/Cargo.toml` — expect FAIL.

- [ ] **Step 3:** Add enum variant + `try_abilities_cost_less` + emit.

- [ ] **Step 4:** Test passes; lib green.

- [ ] **Step 5:** Commit.

```text
git commit -m "feat(ir): CP1 AbilitiesCostLess static activation reduction"
```

---

### Task 3: CP1b — `ActivatedAbility.activate_reduction` (Raft)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/ability.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/mod.rs`
- Extend: `tests_unit/compile/patterns/e12_abilities_cost_less.rs`

**Interfaces:**
- Produces: `ActivatedAbility { activate_reduction: Some(CostReduction { amount, condition }), .. }`
- Parse suffix: `This ability costs {1} less to activate if it targets a creature with power 3 or less.`
- Condition: target creature power ≤ 3 (reuse `Condition` / filter peel)

- [ ] **Step 1:** Failing test loading Raft oracle from temp or inline `try_parse` activated line.
- [ ] **Step 2:** Split trailing reduction clause before effect parse in `activated_generic.rs`.
- [ ] **Step 3:** Emit suffix on activated ability in `emit_ability`.
- [ ] **Step 4:** `raft_security_officer_closes` — `closed_ok` on full card (add oracle under `fixtures/.../raft-security-officer/` at promote or in test via load_msh pattern).
- [ ] **Step 5:** CP1 report + commit.

---

### Task 4: CP2 — Draw for each + If you do (Armor Wars I)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` — `try_draw` / new `try_draw_for_each`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` — emit `DrawCards` with `Quantity::ForEach`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/joins.rs` if May+Conditional join needed
- Create: `packages/rs/mtg-compiler/tests_unit/compile/patterns/e12_draw_for_each.rs`

**Interfaces:**
- Parse: `You may draw a card for each artifact you control. If you do, each opponent draws a card.`
- Produces: `[May { draw for each }, Conditional { DidPrecedingMay, DrawCards { who: EachOpponent } }]`

- [ ] **Step 1:** Failing parse test for draw-for-each quantity.
- [ ] **Step 2:** Failing emit test for same sentence.
- [ ] **Step 3:** Failing saga chapter test: `I — …` → `SagaChapter` with typed effects (not ability-level Unknown).
- [ ] **Step 4:** Implement parse + emit; ensure `can_emit_ability` passes for `SagaChapter`.
- [ ] **Step 5:** CP2 report + commit.

---

### Task 5: CP3 — Replacement would put counters (Doc Samson)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/replacement.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs` — `ModifyPutCounters`
- Create: `packages/rs/mtg-compiler/src/compile/patterns/replacement_counters.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/mod.rs` — register pattern
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/` — replacement emit
- Create: `packages/rs/mtg-compiler/tests_unit/compile/patterns/e12_replacement_counters.rs`

**Interfaces:**
- `ReplacementEvent::WouldPutCounters { on: ObjectFilter }`
- `Effect::ModifyPutCounters { bonus_per_kind: 1 }`
- Full card `doc_samson_closes`

- [ ] **Step 1:** Failing test for replacement ability parse (not `Ability::Unknown`).
- [ ] **Step 2:** Implement pattern + emit.
- [ ] **Step 3:** `doc_samson_closes` honest round-trip.
- [ ] **Step 4:** CP3 report + commit.

---

### Task 6: CP4 — Armor Wars saga + opponent X damage

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` — `try_damage` / `try_lose_life` for target opponent + GreatestAmong
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs`
- Create: `fixtures/cards/sets/msh/armor-wars/oracle.json`, `meta.json`, `game-line.json` (after compile)
- Create: `tests_unit/compile/patterns/e12_armor_wars.rs`

- [ ] **Step 1:** Failing test: chapter III parse + emit.
- [ ] **Step 2:** Add fixture from cache oracle; `armor_wars_closes` (or chapter-level tests if full saga blocked on unrelated gap).
- [ ] **Step 3:** CP4 report + commit.

---

### Task 7: Exit — IR 0.12.1 + promote

**Files:**
- `packages/rs/mtg-compiler/src/ir/game_line.rs` → `IR_VERSION = "0.12.1"`
- `schema/game-line.schema.json` → const `0.12.1`
- All goldens via `cargo run -q -p mtg-compiler-cli --bin retype-goldens`

- [ ] **Step 1:** Set IR version + schema.
- [ ] **Step 2:** `retype-goldens`; lib + golden tests green.
- [ ] **Step 3:** `promote-set msh`; `check-baseline msh`; pin = live.
- [ ] **Step 4:** `docs/superpowers/reports/msh-post-e12-2026-08-18.md`
- [ ] **Step 5:** Update roadmap spec status line for E12; commit exit.

---

## Spec coverage checklist

| Spec requirement | Task |
|------------------|------|
| CP0 corpus pointer | 1 |
| AbilitiesCostLess | 2 |
| activate_reduction (Raft) | 3 |
| Draw ForEach + If you do | 4 |
| WouldPutCounters + ModifyPutCounters | 5 |
| Saga opponent X + armor-wars fixture | 6 |
| 0.12.1 promote exit | 7 |
| Hulk power-up body parked | Explicit skip in CP1 report |

---

## Expected Δ (planning, not guaranteed)

| CP | Likely closes |
|----|----------------|
| CP1 | Raft (+1); Hulk partial |
| CP2 | Armor Wars I chapter (saga partial) |
| CP3 | Doc Samson (+1) |
| CP4 | Armor Wars full (+1 if I–III emit) |

**Target band:** +3 to +6 closedOk vs 134 baseline (honest).
