# mtg-compiler

Deterministic **Magic: The Gathering** card compiler: `CardOracle ↔ GameLine` trees for synergy search, metagame analysis, and Oracle-faithful round-trips.

## Runtime (locked)

| Layer | Choice |
|---|---|
| Contract | `schema/` + `fixtures/` + `catalogs/` (JSON, multi-language) |
| Core | **Rust** — [`packages/rs`](packages/rs) |
| Facades | **WASM** (web/Node), CLI; later C# FFI / PyO3 / optional napi |

See [runtime architecture](docs/superpowers/specs/2026-08-14-runtime-architecture.md).

## Scope

| Done (task 1 + bootstrap) | Epic v0 |
|---|---|
| Specs, schemas, fixtures, catalogs | Full templates → ~80% Standard |
| Rust skeleton compile / validate / CLI / WASM stub | Corpus Scryfall runners + reports |

## Principles

- One card in hand → one GameLine tree (not a match simulator).
- Canonical AST + derived synergy projection.
- CR-honest: cast ≠ play land; costs model 118/202; effects 609–616.
- `raw_clause` for gaps; diagnostics for triage.

## Quick start (Rust)

```bash
cd packages/rs
cargo test -p mtg-compiler
cargo run -p mtg-compiler-cli -- validate ../../fixtures/cards/plains/game-line.json
cargo run -p mtg-compiler-cli -- compile ../../fixtures/cards/shock/oracle.json
```

## Docs

- [GameLine tree design](docs/superpowers/specs/2026-08-14-gameline-tree-design.md)
- [IR design](docs/superpowers/specs/2026-08-14-game-line-ir-design.md)
- [CR mapping](docs/superpowers/specs/2026-08-14-cr-mapping.md)
- [Test strategy](docs/superpowers/specs/2026-08-14-test-strategy.md)
- [Runtime architecture](docs/superpowers/specs/2026-08-14-runtime-architecture.md)

## License

TBD.
