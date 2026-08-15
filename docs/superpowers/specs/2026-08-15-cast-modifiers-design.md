# Cast modifiers catalog + CastCondition / IfCast — design

**Date:** 2026-08-15  
**Status:** Approved (user: “go”)  
**Approach:** C via structure **2** — CR-family catalog + shared `CastCondition`  
**Companion:**
- [Effect semantic CR](./2026-08-15-effect-semantic-cr-design.md) — what effects do; this spec is *when cast conditions apply*
- [Game Line IR](./2026-08-14-game-line-ir-design.md) — cost model, `upgrade.when`, play lines
- [CR mapping](./2026-08-14-cr-mapping.md) — 118.8 / 118.9 / payment methods / 113.6
- [Honest oracle round-trip](./2026-08-14-honest-oracle-round-trip-design.md)

## Problem

`Effect::TeamworkInstead` hardcodes a set keyword into the effect enum. Teamwork is already an **additional cost** on the cast play line (`AdditionalCost::Teamwork`), while Convoke/Delve live in `catalogs/payment-methods.json` as a separate silo. Magic repeats the same payoff pattern for many cast-linked conditions:

- “If this spell was cast using teamwork / kicked / bargained, …”
- “If you cast this spell from your graveyard, …”
- Modal: “Choose one. If …, choose both instead.”

These are one **cast-condition** ontology, not one effect kind per keyword.

## Goals

- Single catalog of cast modifiers classified by CR family.
- Shared `CastCondition` used by effects, modal upgrades, and cost declarations (by id).
- Replace `TeamworkInstead` with generic `IfCast { when, instead, effects }`.
- Spine/keyword classification driven by catalog families (not hardcoded `teamwork` lists).
- MSH baseline `honestOk` / `goldenCount` must not drop.

## Non-goals

- Runtime resolution of “was kicker paid this game.”
- Typing every Magic keyword on day one (catalog grows by wave).
- Merging ObjectMatch / effect-semantic depth into this spec.
- Changing land-play / adventure / prototype `cast_as` rules (only reference ids where relevant).

## Decision: Approach 2 (typed families + shared condition)

### Catalog: `catalogs/cast-modifiers.json`

Four families (CR-aligned):

| Family | CR role | Examples |
|--------|---------|----------|
| `payment_method` | Helps pay mana | convoke, delve, improvise |
| `additional_cost` | 118.8; often optional | teamwork, kicker, bargain |
| `alternative_cost` | 118.9; at most one | flashback, escape, evoke |
| `cast_origin` | Where/how cast for payoffs | graveyard, exile, hand |

Illustrative shape:

```json
{
  "version": "0.1.0",
  "families": {
    "payment_method": {
      "convoke": { "display": "Convoke", "cr": "702.50" },
      "delve": { "display": "Delve", "cr": "702.65" },
      "improvise": { "display": "Improvise", "cr": "702.125" }
    },
    "additional_cost": {
      "teamwork": {
        "display": "Teamwork",
        "optional": true,
        "valued": "power",
        "emitPaid": "using teamwork"
      },
      "kicker": {
        "display": "Kicker",
        "optional": true,
        "valued": "mana",
        "emitPaid": "kicked"
      },
      "bargain": {
        "display": "Bargain",
        "optional": true,
        "emitPaid": "bargained"
      }
    },
    "alternative_cost": {
      "flashback": { "display": "Flashback", "from": "graveyard" },
      "escape": { "display": "Escape", "from": "graveyard" },
      "evoke": { "display": "Evoke" }
    },
    "cast_origin": {
      "graveyard": { "display": "from your graveyard", "emitCastFrom": "from your graveyard" },
      "exile": { "display": "from exile", "emitCastFrom": "from exile" },
      "hand": { "display": "from your hand", "emitCastFrom": "from your hand" }
    }
  }
}
```

**Migration of `payment-methods.json`:** move entries under `families.payment_method`. Keep a thin read alias for one release if needed; prefer single file.

**Emit templates:** per-id fields (`emitPaid`, `emitCastFrom`) avoid English one-size-fits-all (“using teamwork” vs “kicked”).

### Shared IR: `CastCondition`

```rust
pub enum CastCondition {
    AdditionalPaid { id: String },
    AlternativeUsed { id: String },
    CastFrom { zone: Zone },
    PaymentMethodUsed { id: String },
}
```

Ids must exist in the matching catalog family (validate in `validate` / compile diagnostics).

### Costs reshape

```rust
// before
AdditionalCost::Teamwork { power: i64 }

// after
pub struct AdditionalCost {
    pub id: String,
    pub optional: bool,
    pub value: Option<AdditionalValue>,
}

pub enum AdditionalValue {
    Power { n: i64 },
    Mana { cost: String },
}
```

- `costs.payment_methods: Vec<String>` — ids under `payment_method` (unchanged JSON shape, catalog-backed).
- Alternative costs remain on **play lines** (`cast_alt` / `UseLine.mechanism = id`); catalog supplies defaults such as `from: graveyard`.

### Effect: `IfCast` (replaces `TeamworkInstead`)

```rust
Effect::IfCast {
    when: CastCondition,
    instead: bool,
    effects: Vec<Effect>,
    text: Option<String>,
}
```

| Oracle fragment | IR |
|-----------------|-----|
| If this spell was cast using teamwork, … | `AdditionalPaid { id: "teamwork" }`, `instead: false` |
| …, **instead** exile … | `instead: true` |
| If this spell was kicked, … | `AdditionalPaid { id: "kicker" }` |
| If you cast this spell from your graveyard, … | `CastFrom { zone: Graveyard }` |

**Honest residual policy** (same as teamwork wave 1): if payoff does not emit-complete → `effects: []` + `text: Some(full sentence)`; do not nest `Clause` leftovers that fail honest.

### Modals

```rust
pub struct Modal {
    pub choose: String,
    pub modes: Vec<Mode>,
    pub upgrade: Option<CastUpgrade>,
}

pub struct CastUpgrade {
    pub when: CastCondition,
    pub select: ModalSelect, // Both, …
}
```

Same `CastCondition` as `IfCast`. Deprecate magical trigger/choose slugs like `one_or_both_if_teamwork` in favor of emitting from `upgrade`.

### Where each family appears

| Family | Cost / play line | Effect / modal |
|--------|------------------|----------------|
| payment_method | `costs.paymentMethods` | rare `PaymentMethodUsed` |
| additional_cost | `costs.additional` | `AdditionalPaid` / `upgrade.when` |
| alternative_cost | `cast_alt` / `UseLine` | `AlternativeUsed` when text conditions on it |
| cast_origin | `playLines[].from` | `CastFrom` payoffs |

One id vocabulary; multiple attachment sites.

## Implementation waves

| Wave | Scope |
|------|--------|
| **1** | `cast-modifiers.json` + lexicon loader; migrate payment-methods; `CastCondition` IR |
| **2** | Reshape `AdditionalCost`; spine classifies via catalog |
| **3** | `IfCast`; delete `TeamworkInstead`; rewrite MSH teamwork goldens |
| **4** | `Modal.upgrade`; retire `one_or_both_if_teamwork` slug path |
| **5** | Seed parsers for kicker / cast-from-GY as fixtures demand |

Per wave: unit tests → goldens touched → `cargo test` → `check-baseline msh`.

## Compile

- Match cast-condition prefixes using catalog aliases / `emitPaid` reverse map (not only the string `teamwork`).
- Body via `parse_effect_text`; set `instead`; residual `text` when needed.
- Cost paragraphs → `AdditionalCost { id, value }` from catalog `valued` kind.
- Spine: Scryfall keyword → family membership in catalog.

## Decompile

- `IfCast`: `If this spell was cast {emitPaid}, [instead] {body}` or cast-from template.
- `Modal.upgrade`: choose-both (or select) sentence from `when` + `select`.
- Additional / payment method lines: existing emitters, catalog `display`.

## Testing

| Layer | What |
|-------|------|
| Unit | Catalog load; `CastCondition` emit; parse teamwork → `IfCast`; AdditionalCost reshape |
| Golden | Team Tactics, Cruel Alliance, Earth’s Mightiest Heroes; modal cards when wave 4 lands |
| Honest / baseline | No drop |
| Radar | Keep-text-only `IfCast` → `parse.keep_text_effect` |

## Success criteria

- [x] `cast-modifiers.json` with four families; payment-methods migrated or aliased
- [x] Zero `TeamworkInstead`; zero `AdditionalCost::Teamwork` variant
- [x] `IfCast` + `CastCondition` on effect path; `Modal.upgrade` by wave 4
- [x] MSH anchors honest; `check-baseline msh` OK
- [ ] New kicker/flashback support = catalog row + parser, not a new Effect kind

## Risks

| Risk | Mitigation |
|------|------------|
| English template drift | Per-id `emitPaid` / `emitCastFrom` in catalog |
| Scope explosion | Waves 1–3 lock model + teamwork; 4–5 expand ids |
| Payment-methods consumers break | Read alias one release |
| Honest regression on opaque IfCast | Empty effects + full `text` residual |

## Open choices (defaults)

1. **File layout:** one `cast-modifiers.json` (default) vs split files per family.  
2. **`AdditionalCost`:** struct with `id` (default) vs tagged enum still listing known ids.  
3. **Alias period for `payment-methods.json`:** keep read-through one release (default) vs delete immediately.

## Spec self-review

- No normative TBD; open choices have defaults.
- Consistent with cost model (118.8/118.9) and effect-semantic companion (who vs what vs when-cast).
- Scope is multi-wave; waves 1–3 are the first implementable plan unit.
- “Done modeling” means the **vocabulary and attachment sites** are locked; catalog rows and parsers grow without new Effect kinds.
