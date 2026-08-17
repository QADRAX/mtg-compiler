# Wave E3b — IR unlocks Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship IR `0.12.0` via leverage-ordered CPs (ChooseOne / Cost Or → each+Draw who → H3 copy → X/cost leftovers), honest closedOk, promote only at exit.

**Architecture:** Minimal new gameplay nodes. Parse compositionally (split `or`, share `create` onto token NPs). Do not fake printed modal. Measure after each CP; bump `irVersion` and pin only at exit.

**Tech Stack:** Rust `mtg-compiler`, Node corpus `packages/js/mtg-scryfall/scripts/corpus.mjs`, `check-baseline` / `promote-set msh`.

**Spec:** [`docs/superpowers/specs/2026-08-17-wave-e3b-ir-unlocks-design.md`](../specs/2026-08-17-wave-e3b-ir-unlocks-design.md)

## Global Constraints

- Quality gate **unchanged** (honesty, promote, `unknown_keyword`, strict NP `with`)
- Prefer open + diagnostic over dirty closes / English on the graph
- **No** `ModalChoose` / “Choose one —” emit for Food-or-Treasure
- `CostCombo::Or { parts }` **already exists** — do **not** rename to `arms`
- `Effect::ChooseOne { arms: Vec<Vec<Effect>> }` — two arms this wave
- Draw: `who: Option<Recipient>`; omit in serde when You
- Copy: `CopyExcept.abilities: Vec<Ability>` not `Vec<String>`
- `each`: NP/MatchContext first; **no** `QuantitySpec::Each` unless NP cannot
- H4/H6/X1/X2/X4/P3 **only if a CP template requires them**
- Measure after each CP; **promote + IR `0.12.0` only at exit**
- KPI: pin follows honest Actual; 230–260 is a ceiling not a gate
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Cargo: `--manifest-path packages/rs/Cargo.toml`
- Do **not** stage unrelated docs (`source-this-retirement.md`) or rustfmt-only pattern files
- CP0 corpus: reuse `reports/msh-closed-2026-08-16-e3-growth-exit/` (0.11.0 tip); do not wait on a fresh run if that tree exists

---

## File map

| Path | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/effect.rs` | `ChooseOne`; `DrawCards.who` |
| `packages/rs/mtg-compiler/src/ir/costs.rs` | `Costs.additional_combo: Option<CostCombo>` (freeform additional; reuse `Or { parts }`) |
| `packages/rs/mtg-compiler/src/ir/filter.rs` | `MatchContext.each` (or equivalent) for distributive NP |
| `packages/rs/mtg-compiler/src/ir/copy_spec.rs` | `CopyExcept.abilities: Vec<Ability>` |
| `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` | `try_or_compound`; draw `who`; leftover peels |
| `packages/rs/mtg-compiler/src/np/parse.rs` + `emit.rs` | `each creature you control` |
| `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` | ChooseOne elliptical create; draw who |
| `packages/rs/mtg-compiler/src/compile/opaque.rs` + `fixture_status.rs` | Walk nested ChooseOne / copy abilities |
| `packages/js/mtg-scryfall/lib/game-line-md.mjs` | Tree `choose_one` |
| `packages/rs/mtg-compiler/src/ir/game_line.rs` + `schema/game-line.schema.json` | `0.12.0` at **exit only** |
| `docs/superpowers/reports/msh-e3b-cpN-*.md` | Δ notes |

---

## Shared CP protocol (CP1–CP4)

1. TDD one template at a time (failing unit → implement → pass).
2. Lib: `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml`
3. Measure (optional mid-CP if slow; required at CP end):
   ```powershell
   cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
   node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh --out reports/msh-closed-2026-08-17-e3b-cpN
   ```
4. Write `docs/superpowers/reports/msh-e3b-cpN-2026-08-17.md` with live closedOk, Δ vs previous, park notes.
5. Commit peels + tests + report. **No** pin ratchet / IR bump.

WIP on this branch already has ChooseOne parse/emit/tests (Ant-Man). Task 2 lands that as CP1a; Task 3 is Cost Or.

---

### Task 1: CP0 pointer

**Files:**
- Create: `docs/superpowers/reports/msh-e3b-cp0-2026-08-17.md`

**Interfaces:** None.

- [ ] **Step 1:** Confirm `reports/msh-closed-2026-08-16-e3-growth-exit/gaps-topk.md` exists (closedOk 129 / 281). If missing, run corpus to `reports/msh-closed-2026-08-17-e3b-cp0`.

- [ ] **Step 2:** Write pointer: IR 0.11.0, closedOk 129, queue = spec CP1–4 anchors (Ant-Man ChooseOne; discard-or-pay additional; each NP; Draw who; Echo/Shuri copy; XDef / ability-cost).

- [ ] **Step 3: Commit**

```text
git add docs/superpowers/reports/msh-e3b-cp0-2026-08-17.md
git commit -m "docs(report): E3b CP0 pointer on 0.11.0 corpus"
```

---

### Task 2: CP1a — `Effect::ChooseOne` (Food or Treasure)

**Files:**
- `src/ir/effect.rs` — `ChooseOne { arms }`
- `src/compile/effect_text/mod.rs` — `try_or_compound` + create ellipsis
- `src/decompile/wording/effects.rs` — elliptical `create A or B`
- `src/compile/opaque.rs`, `src/fixture_status.rs`, `retype_goldens.rs`, `game-line-md.mjs`
- Tests: `tests_unit/compile/effect_text.rs` (`create_food_or_treasure_is_choose_one`), `tests_unit/compile/patterns/triggered_generic.rs` (`ant_man_army_closes`), `tests_unit/decompile/wording.rs`

**Interfaces:**
- `Effect::ChooseOne { arms: Vec<Vec<Effect>> }`
- Parse `"Create a Food token or a Treasure token"` → two `CreateToken` arms
- Emit `"create a Food token or a Treasure token"` (not “or create”)
- Ant-Man's Army `closed_ok` true (reminder stripped)

WIP may already be uncommitted. If tests pass, **commit only ChooseOne-related files** (not rustfmt-only pattern modules, not `source-this-retirement.md`).

- [ ] **Step 1:** `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml -- create_food_or_treasure_is_choose_one ant_man_army_closes emits_food_or_treasure_elliptical`

Expected: PASS if WIP is complete; if FAIL, TDD from the spec (do not invent ModalChoose).

- [ ] **Step 2:** Exhaustive `Effect` matches (opaque walk, fixture_status, retype_goldens) recurse into `arms`.

- [ ] **Step 3:** Full lib green.

- [ ] **Step 4: Commit**

```text
git commit -m "feat(ir): Effect::ChooseOne for exclusive create-or"
```

---

### Task 3: CP1b — additional cost `CostCombo::Or`

**Files:**
- Modify: `src/ir/costs.rs` — `Costs.additional_combo: Option<CostCombo>` (serde skip none)
- Modify: `CostPatch` to carry `additional_combo`
- Compile: pattern for `As an additional cost to cast this spell, discard a card or pay {N}.`
- Decompile: `As an additional cost to cast this spell, {emit_cost_combo}.`
- Tests: unit parse + emit; one MSH spell oracle if identifiable

**Interfaces:**
- Reuse `CostCombo::Or { parts: vec![Discard{…}, Mana{cost}] }`
- `CostAtom::Discard` already exists
- Do **not** use `AdditionalCost { id: "teamwork" }` for this
- Do **not** emit “Choose one —”

```rust
#[test]
fn additional_discard_or_pay_is_cost_or() {
    // oracle fragment → Costs.additional_combo == CostCombo::or(vec![
    //   CostCombo::atom(CostAtom::Discard { filter: card }),
    //   CostCombo::mana("{2}"),
    // ])
}
```

- [ ] **Step 1:** Failing test with the exact additional-cost sentence (use `{2}` or the printed mana from the MSH card).

- [ ] **Step 2:** Implement `additional_combo` + parse/emit.

- [ ] **Step 3:** Lib green. Commit.

```text
git commit -m "feat(ir): additional_combo CostCombo::Or for discard-or-pay"
```

- [ ] **Step 4:** Measure + `docs/superpowers/reports/msh-e3b-cp1-2026-08-17.md`. Commit report.

---

### Task 4: CP2 — distributive `each` + `DrawCards.who`

**Files:**
- `src/ir/filter.rs` — `MatchContext.each: bool` (skip if false); include in `is_empty`
- `src/np/parse.rs` / `emit.rs` — `each creature you control` (Hero/Villain analogues)
- `src/ir/effect.rs` — `DrawCards { …, who: Option<Recipient> }` omit when You
- `effect_text` draw parse/emit: `target player draws four cards`
- Anchors: Political Triumph / Origin III; target-player draw; Armor Wars I only if still blocked after `who` (then May / for-each **only as needed**)

- [ ] TDD NP `each` then draw `who`.
- [ ] Lib green. Measure. Report `msh-e3b-cp2-*.md`. Commit.

---

### Task 5: CP3 — H3 nested copy

**Files:**
- `src/ir/copy_spec.rs` — `abilities: Vec<Ability>` (replace `Vec<String>`)
- Compile quoted grants to nested `Ability`; else `Ability::Unknown` **without** English
- Echo / Scientist Supreme: copy target activated or triggered ability
- Shuri: existing becomes-copy + except

- [ ] TDD. Lib green. Measure. Report. Commit.
- [ ] Grep remaining `CopyExcept.abilities: Vec<String>` / JSON string abilities — none left.

---

### Task 6: CP4 — X / ability-cost / leftovers

Only templates still blocking after CP1–3:

- `XDef` / greatest mana value among filter
- Ability-activation cost reduction (not cast-only `SpellsCostLess`)
- Put X / remove counter / extra turn — **one node each if a card closes**

Skip with names: quoted-token IR, delayed next-cast copy, modal double P/T, leftover saga chapters.

- [ ] TDD only demanded nodes. Measure. Report. Commit.

---

### Task 7: Exit — `0.12.0` + promote

**Files:** `IR_VERSION`, `schema/game-line.schema.json`, all `fixtures/**/game-line.json`, baseline pin.

- [ ] Set `IR_VERSION = "0.12.0"`; bump schema + fixtures.
- [ ] `promote-set msh`; `check-baseline msh` (pin = live Actual).
- [ ] Full lib green.
- [ ] Spec status Shipped; exit report `docs/superpowers/reports/msh-post-e3b-2026-08-17.md`.
- [ ] Commit.

---

## Spec coverage

| Spec | Task |
|------|------|
| CP0 corpus | 1 |
| ChooseOne + emit `A or B` | 2 |
| Cost Or additional | 3 |
| each NP + Draw who | 4 |
| H3 Vec\<Ability\> | 5 |
| X / cost-reduction leftovers | 6 |
| 0.12.0 promote | 7 |
| No fake modal | 2–3 |
| No English on Unknown copy | 5 |
