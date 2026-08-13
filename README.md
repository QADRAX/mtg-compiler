# mtg-compiler

Language-neutral **Magic: The Gathering card compiler** design: deterministic `CardOracle ↔ GameLine` trees for synergy search, metagame analysis, and Oracle-faithful round-trips.

## Scope split

| This repo phase (task 1) | Epic v0 (later) |
|---|---|
| IR design docs, JSON Schemas, golden fixtures, CR catalogs | `compile` / `decompile` / `validate` implementations |
| Test & corpus **lifecycle** design | Scryfall ingest + coverage runners by set/format |
| Multi-language contract (`schema/` + `fixtures/`) | Bindings: TypeScript, Python, Rust, C#, … |

**v0 goal:** ~80% Oracle round-trip on `legal:standard` (oracle-unique), with `raw_clause` / diagnostics for gaps—not a full rules engine or multiplayer simulator.

## Principles (locked)

- **One card in hand** → one `CardGameLine` tree (not a match simulation).
- **Canonical IR** = typed AST; synergy index is a derived projection.
- **`cast` vs `play_land` vs `allow_play` / `allow_cast`** follow Comprehensive Rules (601 / 305).
- Effects families **609–616** are required in the IR (one-shot, continuous+layer, replacement, prevention).
- Multiface gameplay is **play-line-centric** (`transform_permanent` nested under transform).
- Unparsed Oracle → `raw_clause` / `raw_effect` (keeps round-trip possible).

## Layout

```
docs/superpowers/specs/   # design specs
schema/                   # JSON Schema contract (SSOT)
fixtures/cards/           # golden CardOracle + GameLine pairs
fixtures/corpora/         # how to fetch Scryfall bulk (dumps gitignored)
catalogs/                 # keywords, layouts
reports/                  # corpus run outputs (gitignored)
packages/                 # future language bindings
tools/                    # future ingest / corpus / report runners
```

## Docs

- [**GameLine tree design**](docs/superpowers/specs/2026-08-14-gameline-tree-design.md) — structure, rationale, class diagram, CR correspondence
- [Game Line IR design](docs/superpowers/specs/2026-08-14-game-line-ir-design.md) (cost model, play-line inventory)
- [CR mapping](docs/superpowers/specs/2026-08-14-cr-mapping.md)
- [Test strategy & lifecycle](docs/superpowers/specs/2026-08-14-test-strategy.md)

Schemas: `schema/card-oracle`, `game-line`, **`costs`**, `diagnostics`, `coverage-report`, `synergy-index`.

## Lifecycle (continuous MTG growth)

New set / errata → Scryfall snapshot → corpus run (`--set` / `--format`) → diagnostics report → triage (template, catalog, fixture) → re-run → pin baseline.

See the test-strategy spec for diagnostic codes and report shapes.

## License

TBD.
