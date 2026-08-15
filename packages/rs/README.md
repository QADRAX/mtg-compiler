# Rust workspace (`packages/rs`)

**Core:** `mtg-compiler` — compile / decompile / validate  
**CLI:** `mtg-compiler-cli` → binary `mtg-compiler`  
**WASM:** `mtg-compiler-wasm` — `compileJson` / `validateJson` for web & Node WASM  

Contract SSOT remains repo-root `schema/` + `fixtures/`. See [runtime architecture](../../docs/superpowers/specs/2026-08-14-runtime-architecture.md).

## Commands

```bash
cd packages/rs
cargo test -p mtg-compiler
cargo run -p mtg-compiler-cli -- validate ../../fixtures/cards/core/plains/game-line.json
cargo run -p mtg-compiler-cli -- compile ../../fixtures/cards/sets/msh/alien-invasion/oracle.json
cargo run -p mtg-compiler-cli -- promote-set msh --dry-run
cargo run -p mtg-compiler-cli -- check-baseline msh
```

WASM (when `wasm-pack` is installed):

```bash
cd packages/rs/mtg-compiler-wasm
wasm-pack build --target web
```

## Future facades

- `napi-rs` — optional native Node
- C# — `cdylib` + P/Invoke / UniFFI
- Python — PyO3
