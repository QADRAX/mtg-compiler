# MSH corpus Layer B — design

**Date:** 2026-08-14  
**Status:** Draft for review  
**Decisions locked:**
- Scope: **MSH main set only**, oracle-unique (not MSC, not MAR, not alt prints as separate entries)
- Goal: **baseline + triage** (report + prioritize gaps → harnesses/patterns)
- Ingest: **Scryfall bulk `oracle_cards`** (plus print index as needed)
- **No corpus dumps or run reports in git** (`fixtures/corpora/data/`, `reports/*/`)

**Companions:** [test strategy](./2026-08-14-test-strategy.md), [runtime architecture](./2026-08-14-runtime-architecture.md), `schema/coverage-report.schema.json`

## 1. Goal

Run the typed compiler against every **oracle-unique** card that has a print in Scryfall set **`msh`**, produce a local coverage report, then triage the top gaps into harness-driven pattern work (MSH mechanics first: Plan, Power-Up, Teamwork, Hero/Villain templates, DFCs already seeded).

Out of scope for this oleada: CI nightly, Standard-wide corpus, committing bulk JSON, fixed % gate.

## 2. Pipeline

```mermaid
flowchart LR
  API[Scryfall_bulk-data]
  DL[Download_oracle_cards]
  Cache[fixtures_corpora_data]
  Index[MSH_oracle_id_set]
  Filter[Filter_oracle_cards]
  Compile[compile_validate]
  Report[reports_runId]
  Triage[gaps_topk_harnesses]
  API --> DL --> Cache --> Index --> Filter --> Compile --> Report --> Triage
```

### 2.1 Ingest (gitignored; Node scripts)

Package: `packages/js/mtg-scryfall` (stdlib only — **not** the Rust CLI).

```bash
node packages/js/mtg-scryfall/scripts/ingest-bulk.mjs [oracle_cards]
```

1. GET `https://api.scryfall.com/bulk-data` → pick `oracle_cards`.
2. Download to `fixtures/corpora/data/bulk/` (gitignored).
3. Write `fixtures/corpora/data/meta.json` with `contentHash`.

### 2.2 / 2.3 Corpus run

```bash
cargo build -p mtg-compiler-cli
node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh [--refresh]
```

- Resolves MSH oracle-unique via Scryfall search (`unique=cards`), caches `sets/msh/cards.jsonl`.
- Invokes local `mtg-compiler compile` / `validate` (Rust stays network-free).
- Writes `reports/<runId>/` (gitignored).

### 2.4 Fetch for harnesses

```bash
node packages/js/mtg-scryfall/scripts/fetch-card.mjs "Card Name"
```

## 3. CLI surface (Rust — local only)

| Command | Role |
|---|---|
| `compile` / `validate` | Core |
| `write-golden` / `harness-index` | Fixture helpers (no network) |

Scryfall / corpus **are not** in `mtg-compiler-cli`.

## 4. Triage loop (after first baseline)

1. Open `gaps-topk.md` — cluster by leading tokens (`Plan`, `Power-up`, `Teamwork`, `Whenever`, …).  
2. Pick clearest MSH card per cluster → `fetch-card` → hand-written / `write-golden` expected graph.  
3. Implement/extend pattern → golden green.  
4. Re-run `corpus --set msh`; compare typedRatioAvg / withRawClause to previous `summary.json`.

Initial priority candidates (from set design, not corpus yet):

1. Power-up (already partial)  
2. Teamwork + modal (already partial)  
3. **Plan** enchantments (new)  
4. Transform / DFC (Jennifer seed)  
5. Saga chapters (seed)  
6. Keyword-only / evergreen lines  
7. Common ETB / damage templates if they dominate gaps

## 5. Done criteria (this oleada)

- [ ] `ingest-bulk` works; data under gitignored path only  
- [ ] `corpus --set msh` produces `summary.json` + `gaps-topk.md`  
- [ ] Documented workflow in `fixtures/corpora/README.md`  
- [ ] Baseline numbers recorded in a **committed** short note (optional): e.g. `docs/superpowers/reports/msh-baseline.md` with aggregates only (no card dumps)  
- [ ] Triage list of top gaps (5–10) written into that note or plan follow-ups  

## 6. Risks

| Risk | Mitigation |
|---|---|
| Bulk size / disk | Document; keep gzip if Scryfall serves gzip; don’t expand into git |
| oracle_id ↔ set mapping | Prefer search `set:msh` for id set; verify count ~270–300 unique |
| Round-trip noise | Soft metric in v1; focus typedRatio / raw_clause |
| Rate limits | Bulk download once; search only for id index |

## Spec self-review

- Scope matches user choices (MSH-only, baseline+triage, bulk, no commit dumps).  
- No TBD on “commit data” — explicitly forbidden.  
- Aligns with existing gitignore and coverage-report schema.  
- Implementation stays in Node `mtg-scryfall`; Rust CLI remains network-free.
