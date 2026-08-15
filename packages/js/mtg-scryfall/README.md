# @mtg-compiler/scryfall

Node **20+** scripts for Scryfall (zero npm dependencies).  
Rust CLI stays local-only (`compile` / `validate` / goldens).

Dumps and reports are **gitignored** (`fixtures/corpora/data/`, `reports/*/`).

## Commands

```bash
# One card → fixtures/cards/core/<slug>/ (or sets/<code>/ with --set)
node packages/js/mtg-scryfall/scripts/fetch-card.mjs "Shock"
node packages/js/mtg-scryfall/scripts/fetch-card.mjs "Alien Invasion" --set msh

# Bulk oracle_cards → fixtures/corpora/data/bulk/ (optional for later filters)
node packages/js/mtg-scryfall/scripts/ingest-bulk.mjs

# MSH corpus (oracle-unique) → reports/<runId>/ (includes honestOk)
cargo build -p mtg-compiler-cli --release --manifest-path packages/rs/Cargo.toml
node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh

# Promote honest cards as compileGolden under sets/msh/
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- promote-set msh --dry-run
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- promote-set msh
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- check-baseline msh

# One card pipeline markdown
node packages/js/mtg-scryfall/scripts/tree.mjs fixtures/cards/core/shock/oracle.json
```

Env overrides:

| Var | Meaning |
|---|---|
| `MTG_COMPILER_BIN` | Path to `mtg-compiler` |
| `MTG_COMPILER_CORPORA` | Cache root (default `fixtures/corpora/data`) |
| `MTG_COMPILER_REPORTS` | Reports root |
| `MTG_COMPILER_FIXTURES` | `fixtures/cards` |

## MSH workflow

1. `corpus.mjs --set msh` → read `honestOk` / `eligible` in `summary.json`
2. Improve emitters/patterns until more cards are honest
3. `promote-set msh` → writes `fixtures/cards/sets/msh/<slug>/` + baseline pin
4. `check-baseline msh` must stay green
