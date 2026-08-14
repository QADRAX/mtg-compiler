# Runtime architecture — Rust core + polyglot facades

**Date:** 2026-08-14  
**Status:** Decision locked  

## Decision

| Layer | Choice |
|---|---|
| Contract (SSOT) | `schema/` + `fixtures/` + `catalogs/` (JSON) |
| Compiler core | **Rust** (`packages/rs/mtg-compiler`) |
| Facades | WASM (web/Node), later napi-rs, C# FFI, Python PyO3 |
| Not chosen as core | TypeScript-only or C#-only runtime |

**Why:** best CPU performance for corpus/compile; one portable core; facades expose the same IR without forking semantics.

## Crate layout

```
packages/rs/
  Cargo.toml                 # workspace
  mtg-compiler/              # core library: compile, decompile, validate, types
  mtg-compiler-cli/          # corpus / schema-check / reports (native)
  mtg-compiler-wasm/         # wasm-bindgen facade → web + bundlers / Node WASM
  # later:
  # mtg-compiler-napi/       # optional native Node addon if WASM is not enough
  # bindings via ffi for C# / PyO3 for Python
```

```mermaid
flowchart TB
  Schema[schema_fixtures_catalogs]
  Core[mtg_compiler_Rust_core]
  CLI[mtg_compiler_cli]
  WASM[mtg_compiler_wasm]
  NAPI[napi_optional]
  CS[csharp_FFI]
  PY[python_PyO3]

  Schema --> Core
  Core --> CLI
  Core --> WASM
  Core --> NAPI
  Core --> CS
  Core --> PY
  WASM --> Web[Browser]
  WASM --> NodeWASM[Node_WASM]
  NAPI --> NodeNative[Node_native]
```

## Facade strategy

| Consumer | Facade | Notes |
|---|---|---|
| Browser apps | `mtg-compiler-wasm` | `wasm-bindgen` / `wasm-pack` |
| Node (portable) | same WASM package | Good enough for many apps; cold start/size tradeoffs |
| Node (max perf) | optional `napi-rs` later | Only if WASM shows up in profiles |
| C# | P/Invoke / UniFFI / `cdylib` + thin C API | Same `CardOracle`/`GameLine` JSON or shared structs |
| Python | PyO3 | Corpus notebooks / pipelines |
| CLI / CI | `mtg-compiler-cli` | `--set` / `--format` corpus runs |

**Rule:** facades are thin. No divergent compile logic. IR JSON round-trips through the core.

## API surface (core)

```text
compile(card: CardOracle) -> CompileResult { graph, diagnostics, coverage }
decompile(graph: GameLine) -> CardOracle
validate(graph: GameLine) -> ValidationResult
normalize_oracle(card: CardOracle) -> CardOracle
# later: to_synergy_index(graph) -> SynergyIndex
```

JSON entry points for facades:

```text
compile_json(oracle_json) -> game_line_json + diagnostics_json
validate_json(game_line_json) -> ok | errors
```

## Implementation order

1. `mtg-compiler` — types + `validate` (jsonschema) + compile skeleton (`raw_clause` fallback)  
2. `mtg-compiler-cli` — fixture tests + schema-check  
3. Golden round-trip on seed fixtures  
4. `mtg-compiler-wasm` — expose JSON APIs  
5. Corpus ingest/report  
6. Extra facades (C# / Py / napi) as needed  

## Non-goals for facades

- Reimplementing paragraph templates in TS/C#  
- Different IR shapes per language  
