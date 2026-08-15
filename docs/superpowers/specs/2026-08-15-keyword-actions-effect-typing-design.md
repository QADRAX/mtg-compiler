# Keyword actions (CR 701) + Effect string typing — design

**Date:** 2026-08-15  
**Status:** Approved (brainstorm: approach 1 + campaign C waves)  

**Companion:**
- [CR mapping](./2026-08-14-cr-mapping.md) — 701 vs 702; already suggests `keyword-actions-701.json`
- [Cast modifiers](./2026-08-15-cast-modifiers-design.md) — catalog-driven ids pattern
- [ObjectMatch CR](./2026-08-15-object-match-cr-design.md) — who/what objects (109 / 115)
- [Effect semantic CR](./2026-08-15-effect-semantic-cr-design.md) — bucket A keep-text (not emptied here)
- [Honest oracle round-trip](./2026-08-14-honest-oracle-round-trip-design.md) — residual `text` policy

## Problem

1. **Keyword actions as Rust enum variants** (`Scry`, `Surveil`, `Connive`, `Investigate`, …) do not scale. Each new CR 701 action forces IR + parse + emit + joins + tests.
2. **Bare `String` fields** on `Effect` (`subject`, `dealer`, `who`, `zone`, `keyword`, …) are model gaps: lost tags that should be CR-typed refs.

## Goals

- One IR kind for keyword **actions** (CR **701**), vocabulary in a catalog (same pattern as cast-modifiers).
- Type actor/subject fields with existing CR types (`ObjectRef`, `Recipient`, `Zone`, `Duration`) — not free English.
- Preserve MSH `honestOk` / `goldenCount` (no baseline drop).
- New regular 701 actions = catalog row (+ generic parser when the emit pattern is regular).

## Non-goals

- Emptying bucket A keep-text (`Becomes*`, `Copy`, `SearchLibrary`, `Clause`, …) — owned by effect-semantic-CR.
- Typing mana cost strings (`AddMana.mana`, payment strings).
- Runtime engine / full 701 expansion (e.g. investigate → create Clue token graph).
- Collapsing every historical 701 into wave 1 (`Mill`, `Fight` deferred to later waves of this same design).
- Open `serde_json::Value` arg bags.

## CR anchors

| CR | Role |
|----|------|
| **701** | Keyword *actions* (scry, surveil, investigate, connive, fight, mill, …) — distinct from 702 |
| **702** | Keyword *abilities* — `keywords-702.json` / `GrantKeyword` (wave 3) |
| **701.50** | Connive: instruct a **permanent** (object subject) |
| **701.18 / 701.42 / 701.36** | Scry / Surveil / Investigate: **player** instructions |
| **109 / 608.2k** | Objects and anaphora (`it` / previously referred object) → `ObjectRef` |
| **400** | Zones |
| **611.2** | Duration |

**Subject typing rule:** not “everything is `ObjectMatch`”.

- Object subjects (connive, fight, damage dealer, …) → `ObjectRef` / `EffectTo` / `ObjectMatch`
- Player actors (scry, surveil, mill, investigate, discard who, …) → `Recipient` / player tip / `ObjectRef::You`
- Residual English only when the tip cannot close

## Decision: Approach 1 — `Effect::KeywordAction` + catalog

```text
catalogs/keyword-actions-701.json
        │
        ▼
lexicon::keyword_actions
        │
        ├── compile → Effect::KeywordAction { id, amount?, subject?, optional }
        └── decompile ← catalog emit templates
```

Separate catalogs:

| Catalog | CR | IR use |
|---------|-----|--------|
| `keyword-actions-701.json` | 701 | `Effect::KeywordAction` |
| `keywords-702.json` | 702 | abilities / `GrantKeyword` ids (wave 3) |
| `cast-modifiers.json` | 118 / costs | existing |

### IR shape

```rust
Effect::KeywordAction {
    id: String, // catalog id: "scry" | "surveil" | "connive" | "investigate" | …
    #[serde(default, skip_serializing_if = "Option::is_none")]
    amount: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    subject: Option<ObjectRef>, // object actor (connive); typed fully in wave 2
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    optional: bool,
}
```

Delete variants: `Scry`, `Surveil`, `Connive`, `Investigate` (wave 1).

JSON example (scry):

```json
{ "kind": "keyword_action", "id": "scry", "amount": 2 }
```

Connive (optional + subject):

```json
{
  "kind": "keyword_action",
  "id": "connive",
  "optional": true,
  "subject": { "kind": "it" }
}
```

### Catalog seed (wave 1)

```json
{
  "version": "0.1.0",
  "actions": {
    "scry": {
      "cr": "701.18",
      "actor": "player",
      "args": ["amount"],
      "emit": "scry {amount}"
    },
    "surveil": {
      "cr": "701.42",
      "actor": "player",
      "args": ["amount"],
      "emit": "surveil {amount}"
    },
    "investigate": {
      "cr": "701.36",
      "actor": "player",
      "args": ["amount"],
      "emitSpecial": "investigate_times"
    },
    "connive": {
      "cr": "701.50",
      "actor": "object",
      "args": ["subject", "optional"],
      "emit": "{subject} connives"
    }
  }
}
```

- **`actor`:** `player` | `object` — validates which fields are meaningful.
- **`emit` / `emitSpecial`:** templates; `investigate_times` covers “investigate” / “twice” / “N times”.
- Lexicon API: `is_keyword_action(id)`, `actor_of(id)`, `emit(id, &KeywordActionArgs)`.

### Compile / decompile

- Existing parsers (`scry.rs`, `surveil.rs`, connive, investigate in `effect_text`) emit `KeywordAction` instead of dedicated variants.
- Generic matcher may cover `scry N` / `surveil N` from catalog; connive/investigate may keep specific parse helpers if wording is irregular.
- Decompile / joins / honest / opaque: single `KeywordAction` arm; joins that listed `Scry`/`Connive` match `id` (or `KeywordAction { .. }` with id guard).
- Unknown `id` or args that violate catalog `actor`/`args` → diagnostic (no panic).

### Deferred 701 collapses (same design, later waves)

`Mill`, `Fight` (and other 701 already typed as dedicated kinds) collapse into `KeywordAction` when convenient; wave 1 does not require them.

---

## Waves

### Wave 1 — Catalog + collapse four variants

- Add `keyword-actions-701.json` + lexicon module.
- Add `Effect::KeywordAction`; remove `Scry` / `Surveil` / `Connive` / `Investigate`.
- Rewrite affected MSH goldens; unit + `check-baseline msh`.

### Wave 2 — Type subject / who / zone / duration strings

| Today | Target |
|-------|--------|
| Connive/Fight/Damage dealer / CantBeBlocked subject | `ObjectRef` |
| Discard / Sacrifice / LoseLife `who` | `Recipient` (player tip) |
| `LookAtTop.zone`, `ReturnToHand.from` | `Zone` |
| `GainControl.duration` | `Duration` |

Residual keep-text only when NP cannot close (honest strip clears when structure is complete).

### Wave 3 — Keyword ability ids + counter vocabulary + string inventory

- `GrantKeyword.keyword` validated against `keywords-702` (newtype or compile-time check).
- `PutCounters.counter` → counter catalog seed (e.g. `p1p1`, loyalty, …).
- Document remaining `Effect` `String` fields as explicit gaps; do **not** empty bucket A in this initiative.

---

## Testing

| Layer | What |
|-------|------|
| Unit | Catalog load; parse scry/surveil/connive/investigate → `KeywordAction`; emit round-trip |
| Golden | MSH fixtures that use those actions |
| Honest / baseline | No drop (`check-baseline msh`) |
| Radar | Invalid id / args → diagnostic |

## Success criteria

- [x] `keyword-actions-701.json` present; lexicon wired
- [x] Zero `Effect::{Scry,Surveil,Connive,Investigate}` variants
- [x] Wave 2: subject/who/zone/duration fields typed as above on touched kinds
- [x] Wave 3: `GrantKeyword` id catalog-checked; counter seed; string gap inventory written
- [x] MSH baseline OK

## Risks

| Risk | Mitigation |
|------|------------|
| Heterogeneous args (connive vs scry) | Closed `KeywordAction` fields — no `Value` bag |
| Emit wording drift (investigate times) | `emitSpecial` + golden harness |
| Joins patterns explode by id | Prefer `KeywordAction { .. }` + id guards only where needed |
| Scope creep into bucket A | Explicit non-goal; point to semantic-CR |

## Open choices (defaults)

1. **File:** one `keyword-actions-701.json` (default) vs merge into `keywords-702.json` — **keep separate** (CR 701 ≠ 702).
2. **Connive subject in wave 1:** allow `Option<ObjectRef>` immediately (default) vs keep `Option<String>` until wave 2 — **ObjectRef in wave 1** where parsers already know `it`/`this`/name tips; residual printed name can be `ObjectRef::Filter` / name characteristic when NP closes, else temporary printed tip only if forced (prefer ObjectRef).
3. **Mill/Fight in wave 1:** defer (default).

## Spec self-review

- No TBD placeholders; waves scoped; CR actor split explicit.
- Consistent with cast-modifiers catalog pattern and existing `ObjectRef`.
- Scope is one plan family (waves 1–3); implementation plan may land wave 1 first.
