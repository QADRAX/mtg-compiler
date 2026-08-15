# Typed-only GameLine — no recoverable English — design

**Date:** 2026-08-15  
**Status:** Approved (user: Unknown vacío = 1; big bang = 1; debug = diagnostics; approach A; sections 1–3 OK)  
**Approach:** A — `Ability::Unknown` + `Effect::Unknown` unitarios; purge de English del IR  
**Companion:**
- [Honest oracle round-trip](./2026-08-14-honest-oracle-round-trip-design.md) — **superseded** on recoverable-text policy (see below)
- [Effect semantic CR](./2026-08-15-effect-semantic-cr-design.md) — keep-text / residual `text` **retired**
- [Set honest / golden promotion](./2026-08-15-set-honest-golden-promotion-design.md) — goldens = structural pipeline only

## Problem

The compiler still “passes” by parking English on the model (`Effect::Clause`, `*.text`, `oracleParagraph`, `ObjectFilter.text`). Decompile then **echoes** that English. That is a trick: pipeline fidelity without Magic semantics.

Product intent:

- Compile builds **typed** CR-aligned IR only.
- Decompile emits **only** from structured fields.
- Tests and goldens are cards that **must** survive compile↔decompile under that rule.

## Goals

- Remove recoverable English from `GameLine` / ability / effect / filter schemas.
- Represent untyped material as empty `Unknown` markers.
- Human debug English lives only in `Diagnostic.snippet` (+ path/code).
- `honestOk` and `compileGolden` require zero `Unknown` and structural decompile success.
- Baseline may drop sharply; honesty > golden pins.

## Non-goals

- Typing all of MSH / emptying Unknown from the corpus in this change.
- Runtime layer engine (613).
- Oracle sidecar on `GameLine`.
- Preserving high `honestOk` via text echo.
- Phased “deprecate text but keep fields” — this wave is **big bang**.

## Decision: Approach A

```rust
// ability.rs
Ability::Unknown, // unit — no fields

// effect.rs
Effect::Unknown, // unit — no fields
```

Delete (non-exhaustive; all English payloads):

| Remove | Replacement |
|--------|-------------|
| `Effect::Clause` | `Effect::Unknown` |
| `Ability::RawClause` | `Ability::Unknown` |
| `oracle_paragraph` / `oracle_snippet` on abilities | gone |
| `text: Option<String>` / `text: String` on effects (incl. residuals from wave 6) | if structure incomplete → `Unknown` |
| `ObjectFilter.text` | unclosed NP → parent ability/effect `Unknown` |
| Keep-text-only kinds that only exist to hold English | already typed or → `Unknown` |

`KeywordLine { text }` (exact keyword line for round-trip of printed keyword rows) — **out of scope only if** it is purely lexicon slug emission without free English; if it stores arbitrary oracle lines, treat as recoverable and remove or replace with typed `KeywordAbilities`. Prefer typed keyword lists; if a line cannot tip, `Ability::Unknown`.

## Compile

- Parsers that today return `Clause` / keep-text return `Unknown` and push `Diagnostic` with `snippet` (truncated or effect sentence) and path.
- Partial success: typed prefix + trailing untyped → trailing `Unknown` (do not stash remainder in `text`).
- NP parse: never invent `filter.text`. Fail closed → enclosing effect/ability `Unknown`.
- `strip_recoverable_text`: delete or no-op (nothing to strip on the graph). Honesty no longer depends on strip-then-echo.

## Decompile

- Emit only from structured fields.
- `Unknown` → **no** wording (emit fails for that ability/effect).
- Round-trip equality only when the entire card graph is typed.

## Honesty / leftovers / goldens

| Rule | Behavior |
|------|----------|
| Any `Unknown` in graph | leftover `unknown` → not `honestOk` |
| Decompile incomplete | not `honestOk` / not golden |
| `parse.keep_text_effect` | **retired** (no keep-text payload) |
| Diagnostics with snippets | allowed; do not count as recoverable IR |
| Goldens | `compileGolden` only if structural compile↔decompile OK |
| Baseline | pin `honestOk` / `goldenCount` to live after demote/rewrite |

## Relation to prior specs

- **Honest round-trip** anti-cheat allowed ability/effect recoverable text — **revoked**. New rule: no English on the graph.
- **Effect semantic CR** residual `text` / keep-text Bucket A — **revoked** as IR strategy; unfinished templates become `Unknown` until typed.
- Radar **C** (keep_text → leftover) is **subsumed**: keep-text fields cease to exist.

## Implementation order

See [typed-only GameLine plan](../plans/2026-08-15-typed-only-gameline.md).

## Testing

| Layer | What |
|-------|------|
| Unit | Unknown leftover; typed card still round-trips; Clause constructors gone (compile fail) |
| Golden | Only structural survivors; suite green |
| Corpus | `honest_hist`; baseline pin |
| Negative | Card with Unknown is not honest and not promote-eligible |

## Success criteria

- [x] No `text` / `oracleParagraph` / `oracleSnippet` / `Clause` / `RawClause` / `ObjectFilter.text` in IR
- [x] Decompile never reads English from the graph
- [x] Every golden passes structural compile↔decompile
- [x] `Unknown` ⇒ not honest / not golden
- [x] Baseline pinned; `cargo test -p mtg-compiler` green

## Risks

| Risk | Mitigation |
|------|------------|
| Massive honestOk / goldenCount drop | Expected; pin live; type later |
| Wave-6 residuals (e.g. Cosmic MV) → Unknown | Accept or tip NumPred in same PR if cheap |
| `KeywordLine` ambiguity | Prefer `KeywordAbilities`; else Unknown |
| Diagnostics bloat in goldens | Snippets OK; strip from equality if needed; path+code enough for leftover |

## Open choices (locked)

1. Unknown empty (no string) — locked.  
2. Big bang schema purge — locked.  
3. Debug English in diagnostics only — locked.  
4. Approach A (Ability + Effect Unknown units) — locked.  
5. Goldens = structural pipeline only — locked.
