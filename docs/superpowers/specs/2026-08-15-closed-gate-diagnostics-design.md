# Closed gate + non-redundant diagnostics — design

**Date:** 2026-08-15  
**Status:** Approved (chat §1–§3; user: go)  
**Approach:** 1 — `ClosedReport` replaces honest/RT/validate KPIs; one diagnostic per failed ability/paragraph  
**Companion:** [Typed-only GameLine](./2026-08-15-typed-only-gameline-design.md), [Set honest / golden promotion](./2026-08-15-set-honest-golden-promotion-design.md) (honestOk → closedOk)

## Problem

Corpus trees (e.g. Abomination) show:

- `validateOk` always true (only checks `irVersion` + non-empty `playLines`) — useless KPI.
- Duplicate diagnostics: compile emits `parse.unknown_ability` with oracle snippet; `collect_opaque` re-emits the same Unknown with snippet `"unknown"`.
- `honestOk` and `roundTripOk` co-fail under typed-only (`Unknown` ⇒ incomplete emit ⇒ mismatch), so two KPIs measure one gate.

## Goals

- Single product gate: **closed** = fully typed graph + structural decompile equals oracle.
- Diagnostics: one useful entry per failed ability/paragraph (path + code + oracle snippet).
- Corpus summary/header use only `closedOk` (plus optional typedRatioAvg).
- Baseline pin field `closedOk` (migrate from `honestOk`).

## Non-goals

- Making structural `validate()` mean “closed”.
- Regenerating historical `reports/*` trees (next corpus run emits new shape).
- Exhaustive emit-diff explanations beyond `EmitMismatch` + existing diagnostics.

## §1 Closed gate

```text
ClosedReport {
  ok: bool
  reasons: Vec<ClosedReason>
  diagnostics: Vec<Diagnostic>  // useful only; see §2
}

ClosedReason =
  | CompileFailed
  | Untyped
  | EmitMismatch
```

`ok` iff compile succeeds ∧ leftovers/`Unknown` empty ∧ `normalize(decompile(graph)) == normalize(oracle)`.

- `honest_ok` → thin alias of `closed_ok` (or rename call sites).
- Structural `validate()` remains for CLI/schema; **not** a corpus KPI.
- Do not surface `validate_ok` / `round_trip_ok` on the product report.

## §2 Diagnostics

- Compile miss/partial: one `parse.unknown_ability` (or effect) with **oracle** snippet.
- `collect_opaque`: skip Unknown nodes already covered by a compile diagnostic at the same ability path (dedup by path / path prefix).
- Nested Unknown under an otherwise typed ability: one diagnostic at the effect/`when` path, not ancestors.
- Corpus markdown: single diagnostics list (no duplicate root + `graph.diagnostics`).

## §3 Corpus / baseline

| Before | After |
|--------|--------|
| Header `roundTrip FAIL · validate ok` | `closed FAIL` / `closed OK` |
| Summary `honestOk`, `roundTripOk`, `validateOk` | `closedOk` (+ cards, optional typedRatioAvg) |
| Baseline `honestOk` | `closedOk` (pin to live) |
| `check-baseline` / `promote-set` | read `closedOk` |

## Success criteria

- [ ] Abomination-class card: one diagnostic with Power-up oracle snippet, not two
- [ ] Corpus summary has no validateOk / roundTripOk / honestOk as primary KPIs
- [ ] `closedOk` count matches former honest gate semantics
- [ ] `cargo test -p mtg-compiler` green; baseline check green

## Implementation notes

See plan if present; otherwise: Rust `closed` module + opaque dedupe → CLI/baseline → `corpus.mjs` / `game-line-md.mjs`.
