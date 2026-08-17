# Wave F — domain taxonomy (IR 0.13.0)

**Date:** 2026-08-18  
**Status:** Approved for planning  
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) — **Wave F** closes **M1–M7** before **1.0 G**  
**Predecessor:** [2026-08-18-wave-e12-residual-unlocks-design.md](./2026-08-18-wave-e12-residual-unlocks-design.md) (shipped **0.12.1**, closedOk **137**)  
**Branch:** `wave-f-domain` (from `main` @ 0.12.1)  
**Approach:** **A** — registry-backed domain IDs in IR; catalogs already exist under `catalogs/`; serde compat via string newtypes or tagged enums; TDD per CP; **0.13.0 + promote only at exit**.

## Problem

Critical smells **C1–C8** are closed. **137 / 281 (48.8%)** MSH closedOk. Remaining Medium smells **M1–M7** leave open strings in gameplay nodes:

| ID | Smell | Current | Risk |
|----|-------|---------|------|
| **M1** | Card types / subtypes / status | `Vec<String>` in `Characteristics` | Pseudo-types smuggled as strings |
| **M2** | Keywords | `Vec<String>` on face + grants | Non-702 tokens in graph (P1 lesson) |
| **M3** | Counters | `counter: String` everywhere | Unknown counter names silently accepted |
| **M4** | Mana cost | `mana_cost: Option<String>` in `CostCombo` / play lines | Not composable; no CR 202 structure |
| **M5** | Payment mode | strings in `Payment` | Ad-hoc method names |
| **M6** | Cost reduction conditions | `Option<String>` leftovers | English conditions on costs |
| **M7** | Ability words | `name: Option<String>` on abilities | Presentational vs gameplay blur (Hawkeye D1) |

Wave F makes domain vocabulary **catalog-backed** so Wave G can run a prose audit CI gate.

## Goal

IR **0.13.0** such that:

1. **M3 → M2 → M4 → M1 → M5/M6 → M7** land in checkpoint order (each CP is shippable).
2. Compile **rejects** unknown counter/keyword/type IDs at graph write time (or maps to `Unknown` gap — no silent strings).
3. Goldens retype at exit; baseline ratchets if catalog peels raise closedOk.
4. **Non-goal:** close 281/281 (that is **1.0 G**); F targets **260–280 band** if peels allow, not guaranteed.

## Locked decisions

| Decision | Choice |
|----------|--------|
| IR exit version | **0.13.0** |
| Catalog SSOT | Existing `catalogs/*.json`; Rust loaders in `lexicon/` |
| Counter ID | Newtype `CounterId` (serde string slug matching `catalogs/counters.json`) |
| Keyword ID | Newtype `KeywordId` (slug in `catalogs/keywords-702.json` + valued templates) |
| Mana cost | `ManaCost` AST: `{ symbols: Vec<ManaSymbol>, hybrid/or/phyrexian via tagged enum }` — parse from `{2}{B/R}` at compile; emit round-trips |
| Card types | `CardType` enum for primary types; subtypes stay catalog-backed slugs until Marvel set registry |
| Migration | `retype-goldens` at exit; mid-CP fixtures stay **0.12.1** |
| KeywordAction bridge (**H4**) | Keep until M2 IDs cover corpus; shrink usage, do not delete in F |
| Ability words (**M7**) | Move to `presentational` channel on `Ability` or strip from gameplay validation path; face `keywords` stays 702-only |

## Checkpoint map

| CP | Smell | Anchor / proof |
|----|-------|-----------------|
| **CP0** | — | Pointer on 0.12.1; gap top-k |
| **CP1** | **M3** | `CounterId` in `PutCounters`, `HasCounter`, `CounterMatch`, trigger `put_counter` |
| **CP2** | **M2** | Face `keywords: Vec<KeywordId>`; grant keywords; reject non-catalog at compile |
| **CP3** | **M4** | `CostCombo.mana_cost: Option<ManaCost>`; Shock / Doc Samson / multi-symbol costs |
| **CP4** | **M1** | `Characteristics.types: Vec<CardType>`; NP type guards use enum |
| **CP5** | **M5 + M6** | `Payment.method: PaymentMethodId`; `CostReduction.condition: Option<Condition>` only |
| **CP6** | **M7** | Ability-word policy: gameplay vs presentational split; Hawkeye regression |
| **Exit** | — | **0.13.0**, `retype-goldens`, `promote-set msh`, post-F report |

## Success criteria (wave exit)

- All M1–M7 items **registry-backed or explicitly removed from gameplay path**
- `cargo test -p mtg-compiler --lib` green; golden harness green
- `check-baseline msh` ok; pin ≥ 137 closedOk
- Roadmap smell table updated; residual **X1/X2/X4** documented for post-F or 1.0 Explicit Unknown

## Out of scope (Wave G)

- CI prose audit script (**G**)
- MSH **281/281** closedOk
- **X1** functionsIn, **X2** link groups, **X4** prevention (unless a CP peel forces minimal node)
