# @mtg-compiler/scryfall

Node **20+** scripts for Scryfall (zero npm dependencies).  
Rust CLI stays local-only (`compile` / `validate` / goldens).

Dumps and reports are **gitignored** (`fixtures/corpora/data/`, `reports/*/`).

## Commands

```bash
# One card → fixtures/cards/<slug>/oracle.json
node packages/js/mtg-scryfall/scripts/fetch-card.mjs "Shock"

# Bulk oracle_cards → fixtures/corpora/data/bulk/ (optional for later filters)
node packages/js/mtg-scryfall/scripts/ingest-bulk.mjs

# MSH corpus (oracle-unique) → reports/<runId>/
cargo build -p mtg-compiler-cli --release --manifest-path packages/rs/Cargo.toml
node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh
node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh --refresh

# One card pipeline (Oracle → compiled GameLine → decompiled) as markdown
node packages/js/mtg-scryfall/scripts/tree.mjs fixtures/cards/shock/oracle.json
```

Env overrides:

| Var | Meaning |
|---|---|
| `MTG_COMPILER_BIN` | Path to `mtg-compiler` |
| `MTG_COMPILER_CORPORA` | Cache root (default `fixtures/corpora/data`) |
| `MTG_COMPILER_REPORTS` | Reports root |
| `MTG_COMPILER_FIXTURES` | `fixtures/cards` |

## MSH workflow

1. `corpus.mjs --set msh` → read `reports/.../summary.md`, `trees/index.md`, `gaps-topk.md`
2. Pick a gap → `fetch-card.mjs` → hand/`write-golden` → pattern in Rust
3. Re-run corpus and compare `typedRatioAvg` / `withRawClause`
