# MSH corpus baseline (aggregates only)



**Date:** 2026-08-14  

**Set:** `msh` (oracle-unique via Scryfall `unique=cards`)  

**Cards:** 281  

**Tooling:** `packages/js/mtg-scryfall` + `mtg-compiler` IR `0.1.0`  

**Latest report:** `reports/msh-1786724724182` (100% round-trip). Historical **61.9%** is the first honest-gate row below — not the current run.

Per-card pipeline reports (Oracle → compile → decompile): [`reports/msh-1786724724182/trees/index.md`](../../../reports/msh-1786724724182/trees/index.md).  

**Gate:** [`honest-oracle-round-trip-design`](../specs/2026-08-14-honest-oracle-round-trip-design.md)



## Primary metric (pipeline)



| Run | roundTripOk | validateOk |

|---|---:|---:|

| Honest gate (first wire) | 174 (61.9%) | 281/281 |

| KeywordLine + DFC fields + use-line recovery | **281 (100%)** | 281/281 |



Pipeline pass = `normalize_oracle(decompile(compile(card))) == normalize_oracle(card)` (full `CardOracle`).



## Secondary (depth — not pass/fail)



| Metric | Value |

|---|---:|

| typedRatioAvg | 0.991 (DFC coverage placeholder) |

| withClause | 118 |

| withRawClause | 0 |

| withRawEffect | 0 |



## What fixed RT to 100%



- Skip emitting `KeywordAbility` into `oracleText`; keep exact lines via `KeywordLine`

- Preserve use-line / cost-patch / crew paragraphs when abilities lack recoverable text

- DFC: root `name` / `typeLine` on `GameLine`; face `keywords` on `ObjectState`



## Next (optional)



Specialize `clause` → richer typed effects; fix multiface `typedRatio` placeholder; promote fixtures to `roundTrip: strict`.


