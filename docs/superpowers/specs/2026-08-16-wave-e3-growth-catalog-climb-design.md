# Wave E3 growth — Catalog peels + closedOk climb (IR 0.11)

**Date:** 2026-08-16  
**Status:** Shipped (`0.11.0`) — Actual closedOk **129** / 281 (**45.9%**); below aspirational 180–230; honesty held  
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) — **E3 growth** → `irVersion` **0.10.0 → 0.11.0**  
**Branch:** `wave-e3-growth`  
**Approach:** **A** — roadmap-ordered peel families as measurable checkpoints. Same wave pattern as E1/E2/E3a (spec → plan → peels → verify). Quality gate unchanged. Gaps and card closes move together.

## Problem

After E3a (`0.10.0`), MSH sits at **closedOk 113 / golden 114** (~40.2% of 281). The honesty NP work cleaned Training Regimen and reopened two dirty pseudo-keyword closes; it was not a climb wave.

The post-E2 gap map (still the best queue; refresh with a post-E3a corpus at wave start) shows volume in catalog holes, not missing IR waves:

| Gap shape (E2 counts) | Role in E3 growth |
|-----------------------|-------------------|
| `gap.other` (**121**), esp. `untyped effect` (~55) | Highest volume — effect_text / pattern peels |
| `gap.power_up` (**16**) | Localized Marvel Power-Up / once-per-game frames |
| `gap.activated` (**13**) | Incomplete activated peels |
| `gap.saga_chapter` (**10**) + trigger when/whenever/at | Chapter / payoff peels |
| `gap.modal_choose` (**5**) | Mode **effects** (frame already D2) |

Roadmap: **0.11 = main climb**; **0.12** owns H3/H4/residual H6/X*/P3 when templates demand new nodes.

## Goal

IR **0.11.0** such that:

1. Catalog peels under **existing** IR close MSH cards honestly (compile + emit round-trip).
2. Work runs as **checkpoints (CP1–CP4)**; after each CP the team can see Δ closedOk and Δ gap shapes (corpus and/or `check-baseline`) **without** relaxing honesty.
3. Wave exit: full fixture `irVersion` bump to **0.11.0**, `promote-set msh`, ratchet baseline to live Actual.
4. Actual closedOk lands in the roadmap aspirational band **180–230** if the corpus allows; if not, ship the honest Actual and document — **never** invent closes.
5. Fresh corpus snapshot post-E3a (or first CP) replaces stale E2 numbers for triage.

## Non-goals (E3 growth)

| Item | Owner |
|------|--------|
| H3 CopySpec nested abilities; H4 KeywordAction reduction | **0.12 E3b+** |
| Residual H6 continuous layers; X1/X2/X4; P3 empty filters | **0.12** |
| F domain registries (M1–M7); ability-word face pollution policy | **0.13 F** |
| Changing honesty / promote / unknown_keyword / strict NP `with` gates | **Forbidden** |
| Dirty closes / pseudo-keywords / smuggle to inflate closedOk | **Forbidden** |
| Single mega-wave without checkpoint visibility | Rejected (user chose visible CPs) |
| Treating `gap.other` as one feature | Anti-pattern — it is a **queue of templates** |

## Locked decisions

| Decision | Choice |
|----------|--------|
| Packaging | Approach **A** — CP1→CP4 by gap family |
| Rhythm | After each CP: corpus and/or `check-baseline` + short report (Δ closedOk, gap counts, sample cards closed). **Full promote + IR `0.11.0` only at wave exit** (not per CP) |
| Quality gate | **Unchanged** — same honesty and promote rules as E3a |
| IR shape | **No new smell IR** this wave; peels only |
| KPI | Prefer open + diagnostic over dirty close; pin follows live Actual at exit |
| Queue SSOT | Roadmap “Corpus gaps → wave home” + refreshed MSH gaps-topk |
| Prior choice | User selected visible checkpoints over one end-only promote and over per-CP IR minors |

## Checkpoint plan

| CP | Focus | Expected lever | Done when |
|----|--------|----------------|-----------|
| **CP0** | Fresh MSH corpus on `0.10.0` tip | Accurate gap queue post-E3a | Report pointer under `docs/superpowers/reports/`; gaps-topk available |
| **CP1** | `gap.other` / untyped effect — top templates | Highest closedOk volume | Peels + unit tests; corpus/baseline note with Δ |
| **CP2** | `gap.power_up` | Localized closes | Same |
| **CP3** | `gap.activated` (no nested CopySpec / H3) | Medium–high | Same; defer copy-ability depth to 0.12 if IR-blocked |
| **CP4** | Saga chapter effects + trigger payoffs; modal mode effects if cheap | Medium | Same |
| **Exit** | IR bump + promote-set + pin | Ship **0.11.0** | Lib green; baseline = live; design Status → Shipped |

Within a CP: pick a **handful of templates** from gaps-topk (not the whole `gap.other` bag). Prefer peels that close multiple cards. Skip templates that require new IR nodes — park for **0.12**.

## Wave pattern (same as prior E waves)

```mermaid
flowchart LR
  Spec["Design spec"] --> Plan["Implementation plan"]
  Plan --> Peel["Peel family / CP"]
  Peel --> Test["Unit + lib"]
  Test --> See["Corpus / check-baseline Δ"]
  See --> Peel
  See --> Exit["0.11.0 promote + pin"]
```

1. Design (this doc) → user review → writing-plans.  
2. Execute CP0–CP4 with TDD peels.  
3. After each CP: record Actual closedOk / open / top gap deltas (gitignored `reports/…` OK; short pointer doc in `docs/superpowers/reports/`).  
4. Exit: bump `IR_VERSION` + schema + all fixtures; `promote-set msh`; `check-baseline`; roadmap update.

## Quality gate (explicit non-changes)

Do **not**:

- Weaken `fixture_status` / honesty / unknown_keyword checks  
- Reintroduce NP `with` smuggles or non-702 keywords  
- Force `compileGolden` / closedOk on cards that do not round-trip  
- Lower the baseline pin except to match honest live after intentional reopen (document like E3a)

Do:

- Close cards only when typed IR + honest emit match oracle  
- Demote goldens that become dishonest after a peel/gate interaction  
- Leave Explicit Unknown / open cards when peels are incomplete

## Architecture

No new IR kinds required for success. Work lives in:

- `compile/effect_text/**` and `compile/patterns/**` — new / extended peels  
- Existing limits / Power-Up / saga / trigger / modal frames  
- NP only if a peel is blocked by an already-shipped NP hole (P1/P2 done); do not reopen E3a honesty

## Testing / acceptance

| Gate | Expectation |
|------|-------------|
| Per peel | Failing unit → implement → pass (TDD) |
| Per CP | Lib green for touched paths; corpus or `check-baseline` note with Δ |
| Exit | Full lib green; `promote-set msh`; `check-baseline msh` ok; all fixtures `0.11.0` |
| Honesty | No new pseudo-keyword / smuggle closes |

## Success criteria

1. Checkpoints CP0–CP4 executed with visible gap/closedOk movement (or documented zero-Δ with reason).  
2. IR **0.11.0** shipped; baseline pin = honest live Actual.  
3. Quality gate unchanged.  
4. Templates that needed H3/H4/… explicitly parked for **0.12**, not papered over.  
5. Roadmap E3 growth row → shipped; next work **0.12 E3b+** or residual growth hotfix (`0.11.x`) if climb continues without new IR.

## Out of wave checklist

- Nested copy / KeywordAction IR  
- Counter/keyword registries as enums  
- Ability-word face keyword policy (M7)  
- Forcing KPI into 180–230 by relaxing honesty  

## Shipped (2026-08-16)

IR **0.11.0**. MSH pin **closedOk 129 / goldenCount 130** (45.9% of 281; open 152). Wave Δ **+16** vs CP0 113. Quality gate unchanged (`withClause` / `withOpaqueEffect` / `withRaw` = 0). Aspirational 180–230 not reached. Park list and gap snapshot: [msh-post-e3-growth-2026-08-16](../reports/msh-post-e3-growth-2026-08-16.md). Next: **0.12.0 E3b+**.
