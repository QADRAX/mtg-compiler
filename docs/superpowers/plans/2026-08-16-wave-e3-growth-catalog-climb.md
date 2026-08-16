# Wave E3 growth — Catalog Climb Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Climb MSH closedOk via catalog peels under existing IR, with visible checkpoints (CP0–CP4), then ship IR `0.11.0` — without changing the honesty quality gate.

**Architecture:** Fresh corpus (CP0) feeds a template queue. Each checkpoint peels a handful of high-leverage templates with TDD, then measures Δ closedOk / gaps. No new smell IR. Full promote + version bump only at exit.

**Tech Stack:** Rust `mtg-compiler`, Node corpus (`packages/js/mtg-scryfall`), MSH `promote-set` / `check-baseline`.

**Specs:**
- [`docs/superpowers/specs/2026-08-16-wave-e3-growth-catalog-climb-design.md`](../specs/2026-08-16-wave-e3-growth-catalog-climb-design.md)
- [`docs/superpowers/specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md`](../specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md) — E3 growth

## Global Constraints

- Quality gate **unchanged** (honesty, promote, unknown_keyword, strict NP `with`)
- Prefer open + diagnostic over dirty closes / smuggles
- **No new H3/H4/H6/X*/P3 IR** — park IR-blocked templates for 0.12
- `gap.other` is a **queue of templates**, not one feature
- After each CP: corpus and/or `check-baseline` + short report with Δ — **no** full promote / IR bump mid-wave
- Full promote + IR **`0.11.0`** only at Task 6 (exit)
- Aspirational closedOk band **180–230**; ship honest Actual if lower
- Pre-wave pin: closedOk **113**, goldenCount **114**
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Release build before `promote-set`
- Do not stage unrelated untracked docs (objectref / gender / trigger-shell)

---

## File map

| Path | Role |
|------|------|
| `packages/js/mtg-scryfall/scripts/corpus.mjs` | CP corpus runs (read-only usage) |
| `reports/msh-closed-2026-08-16-e3-growth-cpN/` | Gitignored corpus artifacts |
| `docs/superpowers/reports/msh-e3-growth-*.md` | Pointer + Δ notes (committed) |
| `.superpowers/sdd/e3-growth-queue.md` | Scratch queue of templates (gitignored OK) |
| `packages/rs/mtg-compiler/src/compile/effect_text/**` | Most CP1/CP4 peels |
| `packages/rs/mtg-compiler/src/compile/patterns/power_up.rs` | CP2 frame / compound |
| `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs` | CP3 |
| `packages/rs/mtg-compiler/src/compile/patterns/saga_chapter.rs` | CP4 chapters |
| `packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs` | CP4 triggers |
| `packages/rs/mtg-compiler/src/compile/patterns/modal_teamwork.rs` | CP4 modal mode effects |
| `packages/rs/mtg-compiler/src/ir/game_line.rs` | `IR_VERSION` (Task 6) |
| `schema/game-line.schema.json` | `0.11.0` (Task 6) |
| `fixtures/cards/**/game-line.json` | Promote + bump (Task 6) |

---

## Shared peel protocol (every CP1–CP4)

Use this loop inside each CP task. Do **not** skip measurement.

1. **Select** 3–8 templates from the current `gaps-topk.md` matching the CP focus. Prefer shapes that hit ≥2 cards. Skip any template that needs new IR (note in CP report → 0.12 park list).
2. **For each template (TDD):**
   - Write a failing unit test with the exact oracle fragment.
   - Run focused `cargo test` — expect FAIL.
   - Implement the minimal peel in `effect_text` or the owning pattern.
   - Run focused test — PASS.
   - Spot-check: compile one sample card; confirm no pseudo-keyword / Unknown smuggle.
3. **Stop the CP when** either (a) selected templates are done, or (b) next templates are IR-blocked / diminishing returns (<2 likely closes). Document which.
4. **Measure:**
   ```powershell
   cargo build -p mtg-compiler-cli --release --bin mtg-compiler --manifest-path packages/rs/Cargo.toml
   cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
   node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh --out reports/msh-closed-2026-08-16-e3-growth-cpN
   ```
   (`check-baseline` may FAIL if live < pin — that only happens on honesty reopen; document. Mid-wave live **above** pin is fine; do not ratchet pin until Task 6.)
5. **Write** `docs/superpowers/reports/msh-e3-growth-cpN-YYYY-MM-DD.md` with: closedOk live, golden live, top gap deltas, cards newly closable, 0.12 park list additions.
6. **Commit** peels + tests + report pointer.

---

### Task 1: CP0 — Fresh post-E3a corpus + queue

**Files:**
- Create: `docs/superpowers/reports/msh-post-e3a-2026-08-16.md` (pointer)
- Create: `.superpowers/sdd/e3-growth-queue.md` (scratch; may be gitignored — if ignored, paste top templates into the pointer doc)
- Read: `reports/msh-closed-2026-08-16-e3-growth-cp0/gaps-topk.md` (after run)

**Interfaces:**
- Produces: accurate gap counts on IR `0.10.0` tip; ordered template candidates for CP1–CP4

- [ ] **Step 1: Release compiler for corpus**

```powershell
cargo build -p mtg-compiler-cli --release --bin mtg-compiler --manifest-path packages/rs/Cargo.toml
```

- [ ] **Step 2: Run corpus**

```powershell
node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh --out reports/msh-closed-2026-08-16-e3-growth-cp0
```

Expected: writes `gaps-topk.md`, `trees/`, stdout with closedOk (expect ~113).

- [ ] **Step 3: Record pin vs live**

```powershell
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
```

Expected: `pin closedOk=113 goldenCount=114; live closedOk=113 goldenCount=114` (or note drift).

- [ ] **Step 4: Write pointer doc**

Create `docs/superpowers/reports/msh-post-e3a-2026-08-16.md`:

```markdown
# MSH corpus — post E3a / E3 growth CP0 (IR 0.10.0)

**Date:** 2026-08-16
**Branch:** wave-e3-growth
**Command:** `node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh --out reports/msh-closed-2026-08-16-e3-growth-cp0`

| Metric | Value |
|--------|------:|
| Cards | 281 |
| closedOk | <fill> |
| goldenCount (baseline live) | <fill> |

**Artifacts:** `reports/msh-closed-2026-08-16-e3-growth-cp0/` (gitignored)

**Top gap shapes:** (copy table from gaps-topk)

**CP1 candidates (untyped / other):** (5–10 template lines)
**CP2 candidates (power_up):** …
**CP3 candidates (activated):** …
**CP4 candidates (saga / trigger / modal):** …
```

- [ ] **Step 5: Commit**

```powershell
git add docs/superpowers/reports/msh-post-e3a-2026-08-16.md
git commit -m "docs(corpus): E3 growth CP0 post-E3a MSH gap snapshot"
```

---

### Task 2: CP1 — `gap.other` / untyped effect peels

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/**` (and pattern modules only if the template is pattern-owned)
- Test: `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs` and/or pattern test files
- Create: `docs/superpowers/reports/msh-e3-growth-cp1-2026-08-16.md`

**Interfaces:**
- Consumes: CP0 candidate list
- Produces: typed effects for selected templates; Δ closedOk note

**Starter template (always include if still open after CP0):** Ant-Man's Army —

```text
When this creature enters, create a Food token or a Treasure token.
```

Today compiles to `Effect::Unknown` inside a typed trigger. Target: `Effect::Or` (or existing choice node) of two `CreateToken` arms, remapping reminder text appropriately, honest emit.

- [ ] **Step 1: Confirm still open**

Read CP0 tree or compile Ant-Man's Army; if already closed, pick next CP0 `untyped` candidate instead.

- [ ] **Step 2: Failing test (Food or Treasure)**

In `tests_unit/compile/effect_text.rs` (or triggered_generic tests if peel lives there):

```rust
#[test]
fn create_food_or_treasure_token() {
    let fx = parse_effect_text(
        "create a Food token or a Treasure token",
    );
    // Assert Or/choice of two CreateToken effects — exact enum arms per existing CreateToken IR.
    // Must not be a single Unknown.
    assert!(fx.iter().all(|e| !matches!(e, Effect::Unknown { .. })));
    assert!(fx.len() >= 1);
}
```

Adapt assertions to the real `CreateToken` / `Or` shapes already in `ir/effect.rs` — do **not** invent a new choice IR if `Effect::Or` or modal-like structure already exists; if neither exists and a true new node is required, **park for 0.12** and pick another template.

- [ ] **Step 3: Run — expect FAIL**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml create_food_or_treasure_token -- --nocapture
```

- [ ] **Step 4: Implement minimal peel + PASS**

Wire in `effect_text` near other `create` peels. Emit must round-trip Food/Treasure wording closely enough for honesty.

- [ ] **Step 5: Continue Shared peel protocol** for remaining CP1 templates from CP0 list (3–8 total including starter). Prefer multi-card templates.

- [ ] **Step 6: Measure + CP1 report + commit**

```powershell
git commit -m "feat(compile): E3 growth CP1 untyped-effect peels"
```

---

### Task 3: CP2 — `gap.power_up`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/power_up.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` (compound put + fight / named host → Source)
- Test: new tests beside power_up or effect_text
- Create: `docs/superpowers/reports/msh-e3-growth-cp2-2026-08-16.md`

**Interfaces:**
- Consumes: existing `power_up::try_parse` frame (`limits.power_up`, tag)
- Produces: compound power-up payloads typed end-to-end

**Starter — Abomination, Terrifying Titan:**

```text
Power-up — {5}{R/G}{R/G}: Put a +1/+1 counter on Abomination. He fights up to one target creature an opponent controls.
```

Root cause today: `put_counters_only` rejects multi-sentence / named hosts; fight peel may not see `He fights…`.

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn power_up_put_counter_on_name_then_fights() {
    let text = "Power-up — {5}{R/G}{R/G}: Put a +1/+1 counter on Abomination. He fights up to one target creature an opponent controls.";
    let m = power_up::try_parse(text, text, &pctx).expect("power_up");
    match &m.abilities[0] {
        Ability::ActivatedAbility { effects: Some(fx), limits, tags, .. } => {
            assert_eq!(limits.as_ref().and_then(|l| l.power_up), Some(true));
            assert!(tags.as_ref().is_some_and(|t| t.iter().any(|x| x == "power_up")));
            assert!(fx.iter().any(|e| matches!(e, Effect::PutCounters { .. })));
            assert!(fx.iter().any(|e| matches!(e, Effect::Fight { .. })));
            assert!(!fx.iter().any(|e| matches!(e, Effect::Unknown { .. })));
        }
        other => panic!("{other:?}"),
    }
}
```

(Use the same `PatternCtx` helper other pattern tests use.)

- [ ] **Step 2: Run — expect FAIL**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml power_up_put_counter_on_name_then_fights -- --nocapture
```

- [ ] **Step 3: Implement**

1. In `power_up.rs`: always `parse_effect_text` for multi-clause bodies (or split on `. ` and parse each clause).
2. Extend put-counters peel so `on <CardName>` / `on this creature` map to `ObjectRef::Source` when the name matches the permanent (use `PatternCtx` card name if available; else Source for power-up hosts).
3. Ensure `He fights…` / `It fights…` maps subject to Source via existing `try_fight` / anaphora.

- [ ] **Step 4: PASS + Shared protocol** for other CP0 power_up candidates (put-only, pump, grant, etc.).

- [ ] **Step 5: Measure + report + commit**

```powershell
git commit -m "feat(compile): E3 growth CP2 power-up compound peels"
```

---

### Task 4: CP3 — `gap.activated`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs` and/or `effect_text/**`
- Test: `tests_unit/compile/patterns/activated_generic.rs`
- Create: `docs/superpowers/reports/msh-e3-growth-cp3-2026-08-16.md`

**Interfaces:**
- Consumes: CP0 activated template list
- Produces: typed activated abilities for selected templates
- **Park for 0.12:** copy target activated/triggered ability; become-copy depth needing H3

- [ ] **Step 1: Pick 3–6 activated templates** from CP0 that do **not** require nested CopySpec.

Examples from E2 queue (re-validate against CP0):

- Tap target creature; cost reduction if …
- Put +1/+1 on each other Hero you control
- Reveal top — if artifact, draw
- Mill N; may put Hero/enchantment from among them …

- [ ] **Step 2–5: Shared peel protocol** (TDD per template). For each, assert `Ability::ActivatedAbility` with non-Unknown effects and honest costs.

- [ ] **Step 6: Measure + report + commit**

```powershell
git commit -m "feat(compile): E3 growth CP3 activated peels"
```

---

### Task 5: CP4 — Saga / trigger payoffs / modal mode effects

**Files:**
- Modify: `saga_chapter.rs`, `triggered_generic.rs`, `modal_teamwork.rs`, `effect_text/**` as needed
- Tests: corresponding `tests_unit/compile/patterns/*`
- Create: `docs/superpowers/reports/msh-e3-growth-cp4-2026-08-16.md`

**Interfaces:**
- Saga frame already exists — focus on **chapter effect** typing
- Trigger shells often exist — focus on **payoff** effects
- Modal **choose** frame exists (D2) — focus on **mode effect** bodies

- [ ] **Step 1: Pick templates** from CP0 under `gap.saga_chapter`, `gap.trigger_*`, `gap.modal_choose`.

Starter saga check — Armor Wars (open in E2 report): open its CP0 tree; peel the first untyped chapter effect that is a known effect family (destroy / damage / create / draw).

- [ ] **Step 2–5: Shared peel protocol**

- [ ] **Step 6: Measure + report + commit**

```powershell
git commit -m "feat(compile): E3 growth CP4 saga/trigger/modal peels"
```

---

### Task 6: Exit — IR `0.11.0` + promote + docs

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/game_line.rs` — `IR_VERSION = "0.11.0"`
- Modify: `schema/game-line.schema.json`
- Fixtures via promote + mechanical bump leftovers
- Modify: E3 growth design Status → Shipped
- Modify: roadmap — E3 growth shipped; record Actual closedOk; next = 0.12 or 0.11.x residual
- Create: `docs/superpowers/reports/msh-post-e3-growth-2026-08-16.md` (final snapshot pointer)

- [ ] **Step 1: Characterization** — at least one CP1–CP4 golden path still green:

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml create_food_or_treasure_token power_up_put_counter_on_name_then_fights -- --nocapture
```

(Adjust names to whatever landed.)

- [ ] **Step 2: Bump `IR_VERSION` + schema to `0.11.0`**

- [ ] **Step 3: Full lib**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
```

- [ ] **Step 4: Promote + baseline**

```powershell
cargo build -p mtg-compiler-cli --release --bin mtg-compiler --manifest-path packages/rs/Cargo.toml
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- promote-set msh
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
```

Ratchet `fixtures/corpora/baselines/msh.json` to live Actual (up or documented down). Mechanically bump any leftover fixture still on `0.10.0`.

- [ ] **Step 5: Final corpus + docs**

```powershell
node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh --out reports/msh-closed-2026-08-16-e3-growth-exit
```

Update design + roadmap with Actual closedOk / % of 281 and 0.12 park list.

- [ ] **Step 6: Commit**

```powershell
git commit -m "feat(ir): bump to 0.11.0 — E3 growth catalog climb"
```

---

## Spec coverage (self-review)

| Spec requirement | Task |
|------------------|------|
| CP0 fresh corpus | 1 |
| CP1 untyped / other | 2 |
| CP2 power_up | 3 |
| CP3 activated (no H3) | 4 |
| CP4 saga/trigger/modal | 5 |
| Visible Δ after each CP | Shared protocol + report docs |
| Quality gate unchanged | Global Constraints |
| IR 0.11.0 + promote at exit only | 6 |
| Aspirational 180–230, honest Actual | 6 |
| Park IR-blocked for 0.12 | CP protocol + reports |

No TBD placeholders. Starter tests use real card text; agents must align enum matches to existing IR arms.
