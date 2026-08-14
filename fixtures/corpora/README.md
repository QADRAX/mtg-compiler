# Scryfall corpora

Bulk dumps and set caches are **not** committed (see root `.gitignore`).

## Tooling

Use the Node package (no npm deps):

See [`packages/js/mtg-scryfall/README.md`](../../packages/js/mtg-scryfall/README.md).

```bash
node packages/js/mtg-scryfall/scripts/ingest-bulk.mjs          # optional bulk
node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh     # set corpus + reports
node packages/js/mtg-scryfall/scripts/fetch-card.mjs "Name"    # harness oracle
```

## Layout (gitignored)

```
fixtures/corpora/data/
  meta.json                 # bulk ingest meta
  bulk/oracle_cards.json
  sets/msh/cards.jsonl      # set search cache

reports/<runId>/
  summary.json | summary.md | gaps-topk.md
  trees/index.md            # all cards
  trees/<slug>.md           # Oracle + compiled GameLine + decompiled Oracle
```

## Filters

- Set corpus: Scryfall `set:<code>` + `unique=cards` (oracle-unique).
- Bulk `oracle_cards` is for future large filters; MSH corpus uses search cache first.
