# Scryfall corpora

Bulk dumps and set caches are **not** committed (see root `.gitignore`).
Baselines under `fixtures/corpora/baselines/` **are** committed.

## Tooling

```bash
node packages/js/mtg-scryfall/scripts/ingest-bulk.mjs          # optional bulk
node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh     # report + honestOk
node packages/js/mtg-scryfall/scripts/fetch-card.mjs "Name" --set msh

# Auto-register honest goldens for a set
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- promote-set msh --dry-run
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- promote-set msh
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- check-baseline msh
```

## Layout

```
fixtures/cards/
  core/<slug>/              # harnesses not tied to active set work
  sets/<setCode>/<slug>/    # set goldens (compileGolden)

fixtures/corpora/data/      # gitignored caches
  sets/msh/cards.jsonl

fixtures/corpora/baselines/ # committed pins
  msh.json                  # honestOk + goldenCount ratchet

reports/<runId>/
  summary.json              # includes honestOk + eligible[]
```

## Metrics

| Metric | Meaning |
|---|---|
| `roundTripOk` | pipeline (may use recoverable English) |
| `honestOk` | promotable: typed tree emits oracle without recoverable text |
| baseline pin | CI fails if live honestOk/goldenCount fall below pin |

## Filters

- Set corpus: Scryfall `set:<code>` + `unique=cards` (oracle-unique).
