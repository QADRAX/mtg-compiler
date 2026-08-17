# Wave F — domain taxonomy Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Ship IR **0.13.0** by closing Medium smells **M1–M7** with catalog-backed domain IDs; promote only at exit.

**Architecture:** Newtypes/enums in `src/ir/domain/` (or extend existing IR modules); parse/emit in `lexicon/` + compile/decompile; validate against `catalogs/*.json`. TDD one smell per CP.

**Tech Stack:** Rust `mtg-compiler`, `catalogs/`, `retype-goldens`, `promote-set msh`.

**Spec:** [`docs/superpowers/specs/2026-08-18-wave-f-domain-taxonomy-design.md`](../specs/2026-08-18-wave-f-domain-taxonomy-design.md)

## Global Constraints

- Quality gate unchanged (honesty, promote, strict NP)
- **IR `0.13.0` only at exit** — mid-CP stay on 0.12.1 fixtures
- Do not stage unrelated rustfmt noise or `source-this-retirement.md`
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Branch: `wave-f-domain` from `main` @ 0.12.1

---

## File map

| Path | Role |
|------|------|
| `src/ir/domain/counter_id.rs` | **new** — `CounterId` + catalog validate |
| `src/ir/domain/keyword_id.rs` | **new** — `KeywordId` |
| `src/ir/domain/mana_cost.rs` | **new** — `ManaCost` AST |
| `src/ir/domain/card_type.rs` | **new** — `CardType` enum |
| `src/ir/effect.rs`, `filter.rs`, `condition.rs`, `trigger_pred.rs` | Replace `counter: String` |
| `src/ir/costs.rs`, `play_line.rs` | `ManaCost` on combos |
| `src/lexicon/counters.rs`, `keywords.rs` | Parse/emit IDs |
| `schema/game-line.schema.json` | Tighten const enums at exit |
| `src/ir/game_line.rs` | `IR_VERSION = "0.13.0"` at exit |
| `tests_unit/ir/domain/*.rs` | Round-trip + reject unknown |
| `tests_unit/compile/patterns/f_*.rs` | Anchor tests per CP |

---

## Shared CP protocol

1. TDD: failing unit → implement → pass.
2. `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml`
3. Measure at CP end: `check-baseline msh` (must not drop pin)
4. Report: `docs/superpowers/reports/msh-f-cpN-2026-08-18.md`
5. Commit CP-only files. **No** IR bump mid-wave.

---

### Task 1: CP0 — pointer on 0.12.1 tip

- [ ] **Step 1:** Confirm `check-baseline msh` on `main` (137 / 136).
- [ ] **Step 2:** Write `docs/superpowers/reports/msh-f-cp0-2026-08-18.md` with gap queue for F.
- [ ] **Step 3:** Commit spec + plan + CP0 on `wave-f-domain`.

---

### Task 2: CP1 — M3 CounterId

**Files:** `counter_id.rs`, effect/filter/condition/trigger_pred, lexicon, schema partial

- [ ] **Step 1:** Failing test: unknown counter slug rejected or → compile diagnostic.
- [ ] **Step 2:** Replace `counter: String` with `CounterId` in IR; serde string newtype.
- [ ] **Step 3:** Training Regimen / plan counter anchors emit round-trip.
- [ ] **Step 4:** CP1 report + commit.

---

### Task 3: CP2 — M2 KeywordId

- [ ] **Step 1:** Face keywords compile through `KeywordId` only.
- [ ] **Step 2:** Grant-keyword effects use IDs; non-702 rejected at compile.
- [ ] **Step 3:** CP2 report + commit.

---

### Task 4: CP3 — M4 ManaCost AST

- [ ] **Step 1:** Parse `{2}{B/R}` → AST; Shock + hybrid round-trip.
- [ ] **Step 2:** `CostCombo.mana_cost: Option<ManaCost>`; play line cast costs.
- [ ] **Step 3:** CP3 report + commit.

---

### Task 5: CP4 — M1 CardType

- [ ] **Step 1:** `Characteristics.types: Vec<CardType>`.
- [ ] **Step 2:** NP type guard uses enum; no raw `"creature"` in new graphs.
- [ ] **Step 3:** CP4 report + commit.

---

### Task 6: CP5 — M5 + M6

- [ ] **Step 1:** `PaymentMethodId` from `catalogs/payment-methods.json`.
- [ ] **Step 2:** Eliminate string conditions on `CostReduction` / `AdditionalCost`.
- [ ] **Step 3:** CP5 report + commit.

---

### Task 7: CP6 — M7 ability-word policy

- [ ] **Step 1:** Split presentational ability-word from gameplay validation.
- [ ] **Step 2:** Hawkeye / ability-word pollution regression test.
- [ ] **Step 3:** CP6 report + commit.

---

### Task 8: Exit — IR 0.13.0 + promote

- [ ] **Step 1:** `IR_VERSION = "0.13.0"` + schema const.
- [ ] **Step 2:** `retype-goldens`; lib + golden green.
- [ ] **Step 3:** `promote-set msh`; `check-baseline msh`; pin = live.
- [ ] **Step 4:** `docs/superpowers/reports/msh-post-f-2026-08-18.md`
- [ ] **Step 5:** Roadmap F row → Shipped; merge `wave-f-domain` → `main`.

---

## Spec coverage checklist

| Spec requirement | Task |
|------------------|------|
| CP0 corpus pointer | 1 |
| M3 CounterId | 2 |
| M2 KeywordId | 3 |
| M4 ManaCost AST | 4 |
| M1 CardType | 5 |
| M5/M6 payment/conditions | 6 |
| M7 ability-word | 7 |
| 0.13.0 promote exit | 8 |

---

## Expected Δ (planning)

| CP | Likely impact |
|----|----------------|
| CP1–CP2 | Honesty reopen on bad counter/keyword graphs; small closedOk Δ |
| CP3–CP4 | Emit fixes; moderate peel enablement |
| CP5–CP6 | Policy + edge cards |
| Exit | Target band **140–160+** closedOk (not 281) |
