# Set-by-set honest golden promotion — design

**Date:** 2026-08-15  
**Status:** Approved  
**Companion specs:**
- [Test strategy](./2026-08-14-test-strategy.md) — Layer A goldens, Layer B corpus, lifecycle
- [Honest oracle round-trip](./2026-08-14-honest-oracle-round-trip-design.md) — `roundTripOk` vs recoverable text
- [Shared operand tagging](./2026-08-14-shared-operand-tagging-design.md) — typed IR; Alien Invasion golden shape

## Problem

Golden promotion is manual (`promote-golden <slug>`) and fixtures live flat under `fixtures/cards/`. Corpus `roundTripOk` is nearly 100% on MSH because decompile still recovers English via `oracleParagraph` / effect `text`, so bulk-promoting on round-trip alone would freeze dishonest trees (why `write-golden --all` is disabled).

We need a **set-by-set** development cycle that:

1. Starts with MSH and scales to every Magic set.
2. Auto-registers goldens only when compile→decompile is **honest** (typed tree can emit oracle without recoverable English).
3. Tracks gradual progress with a per-set baseline that can ratchet up, never silently down.

## Decisions locked

| Decision | Choice |
|---|---|
| Approach | **C** — corpus reports `honestOk`; `promote-set` materializes/promotes; CI baseline ratchet |
| Promotion gate | Honest: validate + round-trip + no leftovers + decompile still matches after stripping recoverable text |
| Fixture layout | `fixtures/cards/sets/<setCode>/` + `fixtures/cards/core/` |
| Trigger | Corpus lists elegibles; `mtg-compiler promote-set <code> [--dry-run]` writes |
| Manual promote | `promote-golden <slug>` remains; `--all` stays forbidden |
| First set | `msh` |

## Success criteria

1. Fixture discovery finds harnesses under `core/` and `sets/*/` (not only one directory level).
2. Corpus summary for a set reports `honestOk` and an eligible slug list distinct from `roundTripOk`.
3. `promote-set msh --dry-run` lists the same elegibles; without `--dry-run` writes/updates `sets/msh/<slug>/` with `compileGolden: true` and regenerates `harness-index.json`.
4. Baseline file for `msh` exists; a run that decreases `honestOk` or `goldenCount` vs pin fails.
5. Existing Alien Invasion golden moves to `sets/msh/` and remains green; Shock/Plains-class harnesses live under `core/`.

## 1. Fixture layout

```text
fixtures/cards/
  core/                           # minimal harnesses not tied to active set work
    shock/{meta,oracle,game-line}.json
    plains/…
  sets/
    msh/
      alien-invasion/{meta,oracle,game-line}.json
      …
fixtures/harness-index.json       # harnessFor → slug; resolution walks core + sets
fixtures/corpora/baselines/
  msh.json                        # pinned progress for the set
```

### `meta.json` additions

| Field | Required | Meaning |
|---|---|---|
| `setCode` | on set fixtures | lowercase Scryfall set code (`msh`) |
| `compileGolden` | as today | CI freezes `game-line.json` |
| `roundTrip` | prefer `"strict"` when golden | full-card equality |

`core/` fixtures omit `setCode` or set it to the card’s real printing set when known; they are never bulk-touched by `promote-set <other>`.

### Discovery

Replace flat `read_dir(fixtures/cards)` with:

- each child of `core/` that contains `oracle.json`
- each child of `sets/<code>/` that contains `oracle.json`

Slug uniqueness: slug is the directory name; must be unique across `core` and all sets (CI assert). Prefer one folder per oracle identity.

## 2. Honest gate (`honestOk`)

A card is `honestOk` iff all hold:

1. `compile(oracle)` succeeds and `validate(graph)` succeeds.
2. `normalize_oracle(decompile(graph)) == normalize_oracle(oracle)` (`roundTripOk`).
3. `classify(result, compile_golden=false)` is not `Skip` (no `opaque_effect`, `clause`, `raw_clause`, `swallowed`, unknown keyword leftovers).
4. **Recoverable-text independence:** build `graph'` by clearing recoverable English (`Ability` `oracleParagraph` / `oracleSnippet`, `KeywordLine`, effect-level `text` on opaque-capable variants, nested abilities on token blueprints). Then `normalize_oracle(decompile(graph')) == normalize_oracle(oracle)`.

If (2) passes only because of recoverable text, (4) fails → not promotable.

Implementation lives in core (`mtg-compiler`) so CLI and corpus share one definition (`honest_ok(card) -> bool` + optional reason list).

## 3. Corpus metrics (Layer B)

Per card in set reports, add:

| Field | Meaning |
|---|---|
| `roundTripOk` | pipeline fidelity (unchanged) |
| `honestOk` | promotion gate |
| `honestFailReasons[]` | short codes when `honestOk` is false |

Aggregates in `summary.json` / console baseline line:

- `honestOk` count and %
- `eligible[]` slugs (honest, not yet golden or golden stale)
- keep existing depth counters (`withClause`, `withOpaqueEffect`, …)

Corpus **does not** write fixtures unless a future opt-in flag is added; default is report-only.

## 4. `promote-set` command

```text
mtg-compiler promote-set <setCode> [--dry-run] [--from-cache]
```

Behavior:

1. Load set oracle list from `fixtures/corpora/data/sets/<setCode>/cards.jsonl` (same cache as corpus). If missing → error with ingest/corpus hint.
2. For each oracle-unique card: compute `honestOk`.
3. For each honest card:
   - Ensure `fixtures/cards/sets/<setCode>/<slug>/`
   - Write `oracle.json` from CardOracle
   - Write `game-line.json` from `compile(oracle).graph` (canonical)
   - Write/update `meta.json`: `compileGolden: true`, `roundTrip: "strict"`, `setCode`, preserve existing `harnessFor`/`notes` when present; default `harnessFor: []` when new
4. Skip writing under `core/`.
5. Rebuild `fixtures/harness-index.json` from all discovered fixtures.
6. Print counts: honest / promoted / already-golden / skipped.

`--dry-run`: print actions only.

Non-goals for v1: auto-infer rich `harnessFor` tags; deleting goldens that stop being honest (CI baseline + golden mismatch catches regressions).

## 5. Baseline ratchet

File: `fixtures/corpora/baselines/<setCode>.json`

```json
{
  "setCode": "msh",
  "cards": 281,
  "honestOk": 1,
  "goldenCount": 1,
  "pinnedAt": "2026-08-15T00:00:00Z"
}
```

Rules:

- `promote-set` success may refresh the pin to the new counts (or a sibling `baseline-pin <setCode>`).
- CI / optional `mtg-compiler check-baseline <setCode>`: fail if live `honestOk` or `goldenCount` is **strictly less** than the pin.
- Raising the pin is always allowed; lowering requires deliberate file edit (documented as accepted gap).

This is the “go little by little” validation: MSH can start at `honestOk: 1` (Alien Invasion) and climb as emitters land.

## 6. Migration (first oleada)

1. Create `fixtures/cards/core/` and `fixtures/cards/sets/msh/`.
2. Move MSH-linked fixtures into `sets/msh/` (at least `alien-invasion` and other MSH harnesses currently flat).
3. Move non-set-work harnesses (`shock`, `plains`, `grizzly-bears`, `opt`, …) into `core/`.
4. Update path discovery in:
   - `mtg-compiler-cli` fixture commands
   - `mtg-compiler` tests (`tests_unit/lib.rs`, `fixture_status`)
   - `packages/js/mtg-scryfall` (`fixturesCardsDir`, `fetch-card`)
5. Keep `harness-index.json` slug → tags; paths resolved by scan.

## 7. Scaling beyond MSH

Same commands with another code:

```text
node corpus.mjs --set dmu
mtg-compiler promote-set dmu --dry-run
mtg-compiler promote-set dmu
```

Eventually: loop set codes from Scryfall / bulk; baselines per set; optional format rollups in reports. No change to the honest gate.

## Out of scope

- Promoting on `roundTripOk` alone.
- Re-enabling `write-golden --all`.
- Auto-deleting fixtures when honesty regresses (report + CI fail instead).
- Committing Scryfall dumps.

## Spec self-review

- No TBDs on gate, layout, or trigger.
- Compatible with honest-round-trip (recoverable text allowed for pipeline; forbidden for promotion).
- Compatible with test-strategy Layer A/B; extends lifecycle with `honestOk` + `promote-set` + baselines.
- Scope limited to fixture layout, honesty predicate, promote-set, corpus metrics, baseline; emitter work remains separate oleadas that raise `honestOk`.
