# Tools (epic v0)

Designed runners (not implemented in task 1):

| Tool | Role |
|---|---|
| `ingest-scryfall` | Download bulk, normalize to `CardOracle[]`, cache snapshot metadata |
| `corpus-run` | Filter by `--set` / `--format`, compile → validate → decompile |
| `report` | Emit `reports/<runId>/` summaries, failures.jsonl, gaps-topk |
| `schema-check` | Validate fixtures against `schema/*.schema.json` |

See [test strategy](../docs/superpowers/specs/2026-08-14-test-strategy.md).
