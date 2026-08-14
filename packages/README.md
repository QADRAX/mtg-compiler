# Language packages

| Path | Role |
|---|---|
| [`rs/`](./rs/) | **Rust core** + CLI + WASM facade (chosen runtime) |
| `ts/` | Optional thin TS SDK wrapping WASM (later) |
| `cs/` | C# FFI facade (later) |
| `py/` | Python PyO3 facade (later) |

**SSOT:** repo [`schema/`](../schema/) and [`fixtures/`](../fixtures/). Facades must not fork IR semantics.

See [runtime architecture](../docs/superpowers/specs/2026-08-14-runtime-architecture.md).
