# Typed IR Rust Implementation Plan

> **For agentic workers:** Implement task-by-task. Spec: `docs/superpowers/specs/2026-08-14-typed-ir-rust-design.md`

**Goal:** End-to-end typed GameLine IR in Rust; JSON only at API edges; no warnings.

**Architecture:** `oracle/` + `ir/` typed AST; `compile/` pure functions returning IR; serde matches existing goldens.

**Tech Stack:** Rust, serde, serde_json

## Global Constraints

- IR version `0.1.0`; wire camelCase / kind snake_case
- Preserve flashback in `useLines` as fixture today
- `#![deny(warnings)]` on core crate
- All `compileGolden` harnesses must pass

---

### Task 1: IR + oracle modules
Create typed AST files; re-export from `lib.rs`.

### Task 2: Typed compile pipeline
Rewrite spine/patterns/fallback/decompile without `Value` in hot path.

### Task 3: CLI + tests + goldens
Update scryfall faces; fix tests; `cargo test` green; zero warnings.
