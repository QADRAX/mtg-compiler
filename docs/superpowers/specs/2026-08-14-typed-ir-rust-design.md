# Typed GameLine IR (Rust) — design

**Date:** 2026-08-14  
**Status:** Draft for review (approved direction: full typed IR end-to-end)  
**IR version:** `0.1.0` (unchanged wire format)  
**Companion:** [GameLine tree design](./2026-08-14-gameline-tree-design.md), [test strategy](./2026-08-14-test-strategy.md), `schema/game-line.schema.json`

## 1. Goal

Replace `serde_json::Value` in the compile pipeline with a **strongly typed Rust AST** that:

1. Mirrors the existing JSON wire shape (camelCase fields, snake_case `kind` tags).
2. Keeps golden harnesses green (`compileGolden: true`).
3. Makes every compile/pattern step a **pure, documented, unit-testable** function.
4. Compiles with **no warnings** (`#![deny(warnings)]` on the core crate).

Out of scope: JSON Schema rewrite, Layer B corpus, C#/Py bindings, full CR grammar.

## 2. Module layout

```
packages/rs/mtg-compiler/src/
  lib.rs
  error.rs
  canonicalize.rs          # JSON equality helper for golden tests only
  harness.rs
  oracle/
    mod.rs
    card.rs                # CardOracle, CardFace
  ir/
    mod.rs                 # re-exports
    kinds.rs               # Speed, Zone-ish strings, Severity, …
    diagnostic.rs
    coverage.rs
    costs.rs               # Costs, PaymentMode, AdditionalCost, …
    condition.rs
    target.rs
    effect.rs              # Effect enum (tagged by kind)
    ability.rs             # Ability enum (tagged by kind)
    object.rs              # ObjectState, AsPermanent, AsSpell
    play_line.rs           # PlayLine enum
    use_line.rs            # UseLine enum (fixture-compatible)
    game_line.rs           # GameLine, CompileResult
  compile/
    mod.rs                 # compile(&CardOracle) -> CompileResult
    spine.rs               # type-line → PlayLine spine (pure)
    paragraph.rs           # split / strip reminders (pure)
    fallback.rs            # raw_clause + Diagnostic (pure)
    patterns/
      mod.rs               # registry: ordered try_parse
      *.rs                 # one pattern module each
  decompile/
    mod.rs
    emit.rs                # Ability/Effect → oracle paragraph (best-effort)
```

Public API stays: `compile`, `validate`, `decompile`, `compile_json`, `validate_json`.

## 3. Serde conventions (wire compatibility)

| Concern | Rule |
|---|---|
| Field names | `#[serde(rename_all = "camelCase")]` on structs |
| Discriminator | `kind` field; values stay snake_case (`play_land`, `spell_ability`, …) |
| Enums | Prefer `#[serde(tag = "kind", rename_all = "snake_case")]` **or** struct variants that serialize identically to today’s objects |
| Optionals | `skip_serializing_if = "Option::is_none"`; empty vecs: omit or `[]` to match current goldens |
| Nulls in state | Current goldens emit `"power": null` etc. — use `Option<T>` **and** `serialize_null` / keep fields present when fixtures expect null (see §5) |

**Compatibility check:** after refactor, `serde_json::to_value(compile(oracle).graph)` must equal existing `game-line.json` under `canonicalize` (diagnostics/coverage still stripped in equality helper, or kept if present on both sides).

## 4. Core types (sketch)

### 4.1 Oracle input

```rust
// oracle/card.rs
pub struct CardOracle { /* existing fields */ faces: Option<Vec<CardFace>> }
pub struct CardFace {
  pub name: String,
  pub mana_cost: Option<String>,
  pub type_line: Option<String>,
  pub oracle_text: Option<String>,
  pub colors: Option<Vec<String>>,
  pub power: Option<String>,
  pub toughness: Option<String>,
  pub loyalty: Option<String>,
  pub defense: Option<String>,
  pub keywords: Vec<String>,
}
```

### 4.2 Play / use lines

```rust
// ir/play_line.rs — internally enum; serde as { kind, ... }
pub enum PlayLine {
  Cast { /* cost, costs, speed, from, face_index?, as_permanent?, as_spell? */ },
  PlayLand { /* costs, from, as_permanent */ },
  // later: CastAlt, CastAs, CastFace, RawPlay as needed by harnesses
}

// ir/use_line.rs — matches current fixtures (flashback lives here today)
pub enum UseLine {
  CastAlt { mechanism: String, cost: String, from: String },
  // ActivateInHand, SpecialAction, RawUse — add when harnesses need them
}
```

Note: schema lists `cast_alt` under PlayLine; harnesses currently put flashback under `useLines` with `kind: "cast_alt"`. **This refactor preserves fixture behavior**; aligning schema vs harness is a follow-up, not a blocker.

### 4.3 Ability / Effect

Tagged enums covering kinds already produced by patterns:

- Abilities: `keyword_ability`, `spell_ability`, `activated_ability`, `triggered_ability`, `static_ability`, `replacement_effect`, `saga_chapter`, `raw_clause` (+ cost_modifier folded into `Costs`, not stored as ability).
- Effects: `damage`, `add_mana`, `put_counters`, `grant_keyword`, `create_token`, `transform_permanent`, `enchant`, `attach`, `raw_effect`, …

Unknown future kinds: prefer extending the enum in the same PR as the harness (no catch-all `Value` in the happy path). Escape hatch only via `raw_clause` / `raw_effect` text nodes.

### 4.4 Pattern match result

```rust
pub struct PatternMatch {
  pub pattern_id: &'static str,
  pub abilities: Vec<Ability>,
  pub use_lines: Vec<UseLine>,
  pub cost_patch: Option<CostPatch>, // e.g. additional teamwork
}
```

Registry: `fn try_match_paragraph(paragraph: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch>`  
Each pattern: `pub fn try_parse(raw: &str, stripped: &str, ctx: &PatternCtx<'_>) -> Option<PatternMatch>` — **pure**.

## 5. Null / empty serialization policy

To avoid golden churn:

1. `ObjectState` fields that goldens always print (`power`, `toughness`, `loyalty`, `defense`, `colors`) serialize even when `None` → JSON `null` (custom helper or `serde_with`).
2. Empty `supertypes` / `subtypes` serialize as `[]`.
3. `diagnostics` / `coverage` on `GameLine`: keep current write-golden behavior.
4. `canonicalize` for tests continues to drop `diagnostics` + `coverage` before compare **or** we compare full graph if both sides written by the same serializer — prefer keep strip policy documented in test-strategy.

## 6. Function conventions

1. **Doc comment on every public function** (`///`): purpose, purity, CR pointer when relevant.
2. **Pure by default:** `&CardOracle` / `&str` in → owned typed out; no I/O in `compile/` or `ir/`.
3. **No `unwrap` in library code** except in `#[cfg(test)]`; use `Result` / `Option`.
4. **Unit tests** in each pattern module for at least one positive + one non-match.
5. `#![deny(warnings)]` in `lib.rs`; fix dead_code by using or deleting fields.

## 7. Migration steps (implementation order)

1. Add `ir/` + `oracle/` types; keep old `types/mod.rs` as thin re-export until cutover.
2. Implement serde round-trip tests: fixture JSON → typed → JSON ≡ canonicalize.
3. Rewrite `spine`, `fallback`, patterns to return typed nodes.
4. Rewrite `compile::compile` / `decompile` without `Value` in the hot path.
5. `write-golden --all` only if serde deltas require it; otherwise goldens must pass as-is.
6. Enable `deny(warnings)`; `cargo test -p mtg-compiler` green.

## 8. Done criteria

- [ ] No `serde_json::Value` in `compile/` pattern outputs or `GameLine` play/use lines.
- [ ] All `compileGolden` harnesses pass.
- [ ] Determinism test still passes.
- [ ] Zero compiler warnings on `mtg-compiler`.
- [ ] WASM/CLI still call the same JSON APIs (no divergent logic).

## 9. Risks

| Risk | Mitigation |
|---|---|
| Serde shape drift vs goldens | Fixture round-trip tests before switching compile |
| Internally-tagged enum vs ad-hoc fields | Mirror existing objects with struct variants; add `#[serde(flatten)]` only if needed |
| Flashback as useLine vs schema PlayLine | Preserve fixture; document follow-up |
| Large PR | Single crate refactor; keep API surface stable |

## Spec self-review

- No TBD placeholders for required decisions (serde policy and flashback placement documented).
- Scope limited to typed IR + structure/comments/warnings; no schema/corpus rewrite.
- Consistent with approved option 1 (end-to-end typed IR, JSON only at edges).
