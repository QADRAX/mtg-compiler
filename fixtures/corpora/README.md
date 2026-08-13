# Scryfall corpora

Bulk dumps are **not** committed (see root `.gitignore`).

## Fetch (manual / future `tools/ingest-scryfall`)

1. List bulks: `https://api.scryfall.com/bulk-data`
2. Prefer `oracle_cards` for compiler identity (one object per Oracle card).
3. Store under `fixtures/corpora/data/` (gitignored) with metadata:

```json
{
  "bulkType": "oracle_cards",
  "downloadUri": "...",
  "updatedAt": "ISO-8601",
  "contentHash": "sha256:..."
}
```

## Filters for corpus runs

- Format: Scryfall `legalities.standard === "legal"` (etc.)
- Set: `set` / `set_code` on prints; map via oracle_id when using oracle_cards
- Layout / keywords: post-normalize filters on `CardOracle` + GameLine

## Errata

If a golden fixture diverges from a fresh dump, emit `oracle.errata_suspect` and update the fixture or pin `oracleSource`.
