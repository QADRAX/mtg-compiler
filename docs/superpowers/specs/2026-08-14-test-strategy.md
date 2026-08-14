# Test strategy, corpus coverage & project lifecycle

**Date:** 2026-08-14  
**Status:** Approved design (task 1)

## Goals

1. Keep golden fixtures green (schema + intended round-trip).
2. Run **massive** corpus checks from Scryfall filtered by **set** or **format**.
3. Emit actionable **reports** and **diagnostics** to close gaps toward a deterministic compiler (~80% Standard).
4. Absorb continuous MTG growth (new sets, errata, new keywords) via a repeatable lifecycle.

## Layer A — Golden fixtures (CI)

Location: `fixtures/cards/<slug>/`

| File | Role |
|---|---|
| `meta.json` | id, `harnessFor[]`, `patterns[]`, scryfallId/Uri, crRefs, roundTrip, **`compileGolden`**, notes |
| `oracle.json` | `CardOracle` (prefer Scryfall via `mtg-compiler fetch-card`) |
| `game-line.json` | expected `GameLine` (source of truth when `compileGolden: true`) |
| `synergy.json` | optional expected projection |

Index: `fixtures/harness-index.json` maps `harnessFor` → slugs (`mtg-compiler harness-index`).

**Reminder strip:** parenthetical reminder text is removed for pattern matching; whole-paragraph reminders (basic lands) are matched on the inner text. Equality ignores `diagnostics` / `coverage`.

Suites:

1. Schema conformance against `schema/`.
2. Golden compile: for each `meta.compileGolden: true`, `canonicalize(compile(oracle))` ≡ `canonicalize(game-line)`.
3. Golden decompile: normalize(decompile(graph)) ≡ normalize(oracle).
4. Round-trip strict when `meta.roundTrip === "strict"`.
5. Partial fixtures: valid graph with `raw_clause`, documented low coverage (`compileGolden` may still be true for typed spine).
6. Negative validate fixtures (invalid graphs must fail validate).
7. Catalog: keywords used in fixtures exist in `catalogs/keywords-702.json`.
8. Determinism: compile twice → identical canonical JSON (epic v0).

## Layer B — Corpus (Scryfall)

See `fixtures/corpora/README.md`. Dumps are gitignored.

```
ingest → CardOracle[] → filter(--set|--format) → compile/validate/decompile
       → reports/<runId>/
```

### Metrics (per card)

| Field | Meaning |
|---|---|
| `typedRatio` | typed vs raw text/paragraphs |
| `roundTripOk` | normalized decompile equals oracle |
| `validateOk` | schema + invariants |
| `diagnostics[]` | structured codes |

### Aggregates

By format, set code, layout, “has raw_clause”, unknown keyword.

**Epic v0 target:** ~80% round-trip (or agreed typedRatio threshold) on oracle-unique `legal:standard`. New sets may start lower until triaged.

## Diagnostics taxonomy

| code | severity | meaning |
|---|---|---|
| `parse.unmatched_paragraph` | warning | paragraph stored as `raw_clause` |
| `parse.partial_effect` | warning | typed ability with `raw_effect` child |
| `parse.failed` | error | no valid graph |
| `validate.invariant` | error | illegal IR |
| `roundtrip.mismatch` | error | decompile ≠ oracle |
| `roundtrip.field_diff` | error | per-field diff |
| `oracle.errata_suspect` | warning | golden ≠ current Scryfall |
| `catalog.unknown_keyword` | warning | missing catalog entry |
| `layout.unsupported_playline` | warning | DFC/play_line mismatch |
| `determinism.unstable` | error | non-deterministic compile (P0) |

Each diagnostic: `{ code, severity, oracleKey, path?, message, snippet? }`.

## Report artifacts

```
reports/<runId>/
  summary.json
  summary.md
  by-set/<set>.json
  by-format/<fmt>.json
  failures.jsonl
  gaps-topk.md          # frequent raw patterns
  new-since-last.md     # vs previous run
  meta.json             # bulk URI, hash, tool versions, irVersion
```

## Lifecycle

```mermaid
flowchart LR
  NewSet[New_set_or_errata]
  Ingest[Ingest_Scryfall]
  Run[Corpus_run]
  Report[Reports]
  Triage[Triage]
  Fix[Catalogs_templates_fixtures]
  Baseline[Pin_baseline]
  NewSet --> Ingest --> Run --> Report --> Triage --> Fix --> Run
  Run --> Baseline
```

1. **Detect** — corpus run; compare to baseline.
2. **Triage** — errata vs new keyword vs new templating vs compiler bug.
3. **Fix** — update `catalogs/`, add templates (epic v0), add/adjust golden fixture.
4. **Verify** — re-run affected `--set` and Standard.
5. **Pin** — update baseline %; list accepted known-gaps with tickets.

### Determinism rule

Same `CardOracle` + same `irVersion` + same catalogs ⇒ same canonical GameLine JSON. Any flake → `determinism.unstable`.

### Errata rule

Golden vs fresh dump mismatch → `oracle.errata_suspect` → refresh fixture or record `oracleSource`.

## Seed fixtures (task 1)

| Slug | Covers |
|---|---|
| `captain-america-super-soldier` | keyword, replacement enters-with shield, static grant |
| `plains` | `play_land` |
| `lightning-bolt-style` | `as_spell` damage (illustrative) |
| `brave-brawler` | lifelink + power-up activated (not second play line) |
| `avengers-under-siege` | saga chapters + token blueprints |
| `jennifer-walters-she-hulk` | transforming MDFC + transform_permanent |
| `go-nuts` | teamwork additional cost + mode_choice |
| `raw-gap-example` | forced `raw_clause` |

## Task 1 vs epic v0

| Task 1 | Epic v0 |
|---|---|
| Specs + schemas + fixtures + catalogs | compile/decompile/validate |
| Report/diagnostic **schemas** | Real ingest + corpus runners + CI |
| No bulk dumps in git | Nightly corpus + baseline gates |
