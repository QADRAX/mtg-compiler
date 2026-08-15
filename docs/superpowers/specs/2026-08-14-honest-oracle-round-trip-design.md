# Honest oracle round-trip design

**Date:** 2026-08-14  
**Status:** Approved  
**IR version:** `0.1.0` (additive fields only; no intentional breaking rename)

**Companion specs:**
- [Test strategy](./2026-08-14-test-strategy.md) — `roundTripOk`, harness `roundTrip`
- [Runtime architecture](./2026-08-14-runtime-architecture.md) — `normalize_oracle` API
- [Game Line IR](./2026-08-14-game-line-ir-design.md) — pipeline `compile` / `decompile`
- [MSH corpus layer B](./2026-08-14-msh-corpus-layer-b-design.md) — report artifacts

## Problem

Corpus metrics that treat “no `raw_clause` / no `raw_effect`” as success are **not honest**.

Opaque `Effect::Clause` (and similar) can clear those counters while `decompile` still cannot reconstruct the input `CardOracle`. The product promise is **Oracle fidelity through the pipeline**, not IR shape gymnastics.

## Success criterion

A card **passes the pipeline** iff:

```text
normalize_oracle(decompile(compile(card).graph)) == normalize_oracle(card)
```

Comparison is the **full** `CardOracle` / `CardFace` document:

| Field | Required equal after normalize |
|---|---|
| `oracleKey` | yes |
| `name` | yes |
| `manaCost` | yes |
| `cmc` | yes |
| `typeLine` | yes |
| `oracleText` | yes |
| `colors` | yes |
| `colorIdentity` | yes |
| `keywords` | yes |
| `power` / `toughness` / `loyalty` / `defense` | yes |
| `layout` | yes |
| `faces` (each face’s fields) | yes when present |

`validate(graph)` remains **necessary but not sufficient**.

## Non-goals

- Storing the entire input `CardOracle` on `GameLine` as a sidecar / passthrough blob.
- Claiming coverage success from absence of `raw_*` alone.
- Perfect CR wording for every typed emitter on day one (recoverable per-ability text is allowed).
- Match simulation / stack / multi-card state.

## Anti-cheat rules

1. **No oracle sidecar** on `GameLine` (no `sourceOracle`, no full-text dump at root used only for decompile).
2. **No recoverable English on the graph** — see [Typed-only GameLine](./2026-08-15-typed-only-gameline-design.md). Untyped material is empty `Ability::Unknown` / `Effect::Unknown`. Debug snippets belong in diagnostics only, never as decompile source.
3. If an ability cannot emit wording from structured fields → **round-trip fail** (do not invent paragraphs; do not echo Unknown).
4. Depth metrics (`unknown` / typed-kind coverage) measure **understanding**, not pipeline pass/fail alone.

## `normalize_oracle`

Implement `normalize_oracle(card: CardOracle) -> CardOracle` in core (as already named in runtime architecture).

Canonicalization only:

- Trim outer whitespace; normalize internal newlines to `\n`; collapse trailing spaces per line.
- Treat missing optional fields consistently (`None` vs empty string / empty vec — pick one convention and apply to both sides).
- Sort `colors` and `colorIdentity` with a stable WUBRG-then-rest order (or lexicographic if colorless markers appear); document the order in code.
- Stabilize `keywords` order: preserve Scryfall order when reconstructing from IR by emitting keywords in IR encounter order (see below); normalize does **not** reorder keywords arbitrarily.
- Strip parenthetical **reminder text** from `oracleText` / face `oracleText` (same rules as compile’s reminder strip), so reminder-only differences are not round-trip failures.

Normalize must **not**:

- Drop fields.
- Rewrite rules text beyond reminder strip + whitespace.
- Infer missing `cmc` from `manaCost` unless both sides already agree on that convention (prefer preserving `cmc` from IR `manaValue` / stored optional).

## IR additions (additive)

### Card-level

| Need | Placement |
|---|---|
| `colorIdentity` | `GameLine.colorIdentity: Vec<String>` (default `[]`) |
| Face aggregation | No sidecar; `layout` + `playLines[].faceIndex` already imply multiface |

Optional later (only if round-trip proves `cmc: null` vs `0` matters for lands): store `cmc: Option<f64>` explicitly on `GameLine` or `Costs`. Default plan: decompile `cmc = Some(costs.mana_value)` always for single-face; for lands Scryfall often sends `cmc: 0` — keep that.

### Already sufficient (keep)

- `oracleKey`, `layout` on `GameLine`
- `ObjectState`: name, types/supertypes/subtypes, P/T/loyalty/defense, colors
- `Costs.manaCost` / `manaValue`
- Ability order on permanent/spell = paragraph order for `oracleText` reconstruction

### Keywords reconstruction

Compile today maps `card.keywords` → `KeywordAbility` with filters (payment methods / keyword actions moved elsewhere).

Decompile must rebuild the Scryfall `keywords: string[]` by collecting, in stable order:

1. `KeywordAbility` (slug → display form matching input casing rules: prefer title case / original if recoverable; otherwise document lowercase→Title mapping used by fixtures).
2. Payment methods from `Costs.paymentMethods` (convoke, delve, improvise).
3. Keyword-like activated/static forms already modeled as abilities (`equip`, `crew`, `enchant`, cycling variants, etc.) using the same inclusion rules Scryfall uses for that card’s `keywords` array.

If a keyword was present on input but dropped and not recoverable → round-trip fail (fix compile filters or retain a typed tag).

### Multiface (`faces`)

- Compile: one `playLine` per face (existing).
- Decompile:
  - Root: `oracleKey` / `name` / `layout` / `colorIdentity` / `cmc` from graph; `faces: Some(vec![...])`.
  - `faces[i]` from `play_lines` with `faceIndex == i` (or positional if indexes missing).
  - Root `oracleText` / face-level fields: face texts live on faces; root text `None` or empty per Scryfall DFC convention used by ingest — **match ingest**, do not invent a second convention.

Fix `Coverage::multiface_placeholder` separately; coverage is not the round-trip gate.

## Decompile algorithm

```text
decompile(graph) -> CardOracle:
  pick root identity (oracleKey, layout, colorIdentity)
  if multiface:
    for each face play line -> CardFace { name, manaCost, typeLine, oracleText, colors, keywords, P/T/... }
    return root CardOracle with faces
  else:
    state + costs + abilities from play_lines[0]
    oracleText = join(emit_ability(a) for a in abilities if emit returns Some)
    keywords = collect_keywords(...)
    return full CardOracle
```

`emit_ability`:

1. Prefer typed faithful emitters (expand over time).
2. Else recoverable text (`RawClause`, `Clause`, `oracle_snippet`).
3. Else skip and record diagnostic `roundtrip.unemittable` (card fails equality).

## Corpus / harness metrics

### Primary

| Metric | Meaning |
|---|---|
| `roundTripOk` | normalized full-card equality |
| `fieldDiffs[]` | per-field mismatches (`roundtrip.field_diff`) |

Wire `packages/js/mtg-scryfall/scripts/corpus.mjs` to actually run `decompile` (CLI or JSON API) and compare — stop stubbing `roundTripOk: 0`.

### Secondary (depth, not pass)

| Metric | Meaning |
|---|---|
| `withRawClause` / `withRawEffect` / `withClause` | understanding gaps |
| `typedRatio` | heuristic only; do not treat as pipeline success |

### Baseline honesty

Update `docs/superpowers/reports/msh-baseline.md` to lead with `roundTripOk`, and note that prior `withRawEffect=0` was **not** pipeline completion.

### Fixtures

- `meta.roundTrip: "strict"` ⇒ CI asserts full-card equality.
- `"partial"` / `"pending"` remain allowed while emitters catch up; corpus still reports truth.

## Relation to `Effect::Clause` / `raw_*`

- Keeping recoverable opaque text is **compatible** with honest round-trip.
- Clearing `raw_effect` by renaming to `clause` without decompile equality is **not** a milestone.
- Optional later: restore `raw_effect` as an alias or keep `clause` as the opaque compiled effect; either is fine if decompile emits `text` and corpus tracks depth.

## Implementation sketch (out of scope for coding until plan)

1. `normalize_oracle` + unit tests.
2. Add `GameLine.colorIdentity`; compile copies from oracle; schema update.
3. Rewrite `decompile` toward full-card reconstruct; diagnostics on unemittable.
4. CLI: `decompile` path usable by corpus; optional `round-trip` command.
5. Corpus: real `roundTripOk` + field diffs + gaps for mismatches.
6. Seed fixtures: promote a few `roundTrip: strict` when green.
7. Drive MSH `roundTripOk` up by emitter work + recoverable text discipline (not by sidecar).

## Open questions (resolved in chat)

| Question | Decision |
|---|---|
| Equality scope | Full `CardOracle`, same input shape |
| Sidecar | Forbidden |
| Reminder text | Stripped in `normalize_oracle` |

## Spec self-review

- No placeholder APIs beyond the listed additive `colorIdentity`.
- No contradiction with test-strategy `roundTripOk` definition; this spec **tightens** it to full card and forbids sidecar.
- Scope limited to fidelity gate + IR/decompile/corpus contract; emitter completeness is iterative under that gate.
