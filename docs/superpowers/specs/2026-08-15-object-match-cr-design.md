# CR-aligned object matching (ObjectMatch) — design

**Date:** 2026-08-15  
**Status:** Approved for spec (user: “si”)  
**Companion:**
- [Shared ObjectFilter NP](./2026-08-15-objectfilter-np-effect-text-design.md) — unified parse/emit; `text` escape still present
- [Generic trigger filters](./2026-08-15-generic-trigger-filters-design.md) — parametric `event` + filter
- [ObjectRef anaphora](./2026-08-15-objectref-anaphora-design.md) — `That` / `Those` / `The`; MayPlay; counter-unless

## Problem

`ObjectFilter` is a flat bag of flags plus an English `text` escape. That is enough for many MSH round-trips, but it does not mirror Magic’s Comprehensive Rules description of objects. Downstream uses (combo detection, archetype signals, format scoring) need **queryable predicates**, not opaque strings like:

```json
{ "text": "target artifact or enchantment card" }
```

## Goals

- Type noun phrases according to CR **109 / 110 / 115** (and related type-line rules).
- Keep one shared `np::{parse,emit}` surface (extend, don’t fork).
- Preserve MSH `honestOk` / `goldenCount` baseline (no drop).
- Make filters useful for analytics: kinds, zones, type ORs, controllers, quantities, comparisons.
- Leave `text` only as a residual escape when structure cannot yet parse.

## Non-goals (this design / early waves)

- Full boolean AST (`and`/`or`/`not` of arbitrary clauses) — deferred until a set forces it.
- Replacing `TriggerEvent.event` flats / join-intent IR (separate waves).
- Runtime game engine / legality checker — IR is descriptive for compile↔decompile and offline analysis.
- Encoding every CR edge case (scheme, dungeon, plane) in wave 1.

## CR anchors

| CR | Role in IR |
|----|------------|
| **109.1–109.2** | Object *kind*: permanent (default), card+zone, spell, source |
| **109.3** | *Characteristics*: name, mana cost/color, types, subtypes, supertypes, abilities/keywords, P/T, loyalty, defense |
| **109.3 (excl.)** | Non-characteristics: controller, owner, tapped, Aura’s enchanted object, … |
| **110.4** | Permanent types vs “card” / “spell” wording |
| **110.5** | *Status* (tapped/untapped, face up/down, phased, flipped) — permanents only |
| **115** | *Targeting* is selection modality (“target …”), not a characteristic |

**109.2 reminder:** “artifact” without “card”/zone ⇒ battlefield permanent. “artifact card” + zone ⇒ card in that zone. The word **card** must be typed, not inferred only from the parent effect.

## Decision: Approach B — layered match

Replace the mental model of a flat `ObjectFilter` with four layers (serialization may stay a single JSON object for ergonomics; Rust may use nested structs or a renamed type).

```text
ObjectMatch
├── kind + zone?     // 109.2
├── characteristics  // 109.3
├── context          // controller/owner/another/nontoken/status (non-characteristics)
└── selection        // 115: targeted + quantity
```

### Recommended Rust / JSON shape

```rust
pub struct ObjectMatch {
    pub kind: ObjectKind,                 // default: Permanent
    pub zone: Option<Zone>,               // required when kind == Card (or explicit)
    pub characteristics: Characteristics,
    pub context: MatchContext,
    pub selection: Selection,
    /// Residual English when a clause cannot be typed yet.
    pub text: Option<String>,
}

pub enum ObjectKind {
    Permanent,   // 109.2 default
    Card,        // 109.2a
    Spell,       // 109.2b
    Source,      // 109.2c
    Player,      // 115 targets that are players
    AnyTarget,   // 115.4 “any target”
}

pub enum Zone {
    Battlefield,
    Graveyard,
    Hand,
    Library,
    Exile,
    Stack,
    Command,
    // …
}

pub struct Characteristics {
    pub types: Vec<String>,        // OR within list (instant or sorcery)
    pub not_types: Vec<String>,
    pub subtypes: Vec<String>,
    pub not_subtypes: Vec<String>,
    pub supertypes: Vec<String>,
    pub colors: Vec<String>,
    pub not_colors: Vec<String>,
    pub keywords: Vec<String>,     // “with flying”
    pub name: Option<String>,
    pub mana_value: Option<NumPred>,
    pub power: Option<NumPred>,
    pub toughness: Option<NumPred>,
    pub loyalty: Option<NumPred>,
}

pub enum NumPred {
    Eq(i64),
    Gte(i64),
    Lte(i64),
    // extend later: Gt, Lt, Between
}

pub struct MatchContext {
    pub controller: Option<ControllerRef>, // you | opponent | defending_player | …
    pub owner: Option<ControllerRef>,
    pub another: bool,
    pub nontoken: bool,
    pub status: Vec<String>,               // tapped, attacking, equipped, …
    pub you_and_other: bool,               // grant recipients
    pub bare_plural: bool,                 // “creatures you control” (emit)
}

pub enum ControllerRef {
    You,
    Opponent,          // “an opponent”
    EachOpponent,
    DefendingPlayer,
    // …
}

pub struct Selection {
    pub targeted: bool,                    // printed “target …”
    pub quantity: Option<QuantitySpec>,
}

pub enum QuantitySpec {
    OneOrMore,
    Exactly { n: i64 },
    UpTo { n: i64 },
    EachOfUpTo { n: i64 },                 // “each of up to two target …”
}
```

**Naming:** Prefer renaming `ObjectFilter` → `ObjectMatch` in code when implementing (or keep the name `ObjectFilter` as alias for one release). Spec uses **ObjectMatch** for clarity.

### Worked examples

**White Widow — GY recursion mode**

Oracle: `Return target artifact or enchantment card from your graveyard to your hand`

```json
{
  "kind": "card",
  "zone": "graveyard",
  "characteristics": { "types": ["artifact", "enchantment"] },
  "selection": { "targeted": true }
}
```

(`ReturnToHand.from` may duplicate `zone` temporarily; migrate to single source of truth in the same wave or immediately after.)

**Decoy Ploy**

`target Villain card` / `target Hero card` from GY:

```json
{
  "kind": "card",
  "zone": "graveyard",
  "characteristics": { "subtypes": ["Villain"] },
  "selection": { "targeted": true }
}
```

**Go Nuts — fight opponent’s creature**

```json
{
  "kind": "permanent",
  "characteristics": { "types": ["creature"] },
  "context": { "controller": "opponent" },
  "selection": { "targeted": true }
}
```

**White Widow — counters mode**

`each of up to two target creatures`:

```json
{
  "kind": "permanent",
  "characteristics": { "types": ["creature"] },
  "selection": {
    "targeted": true,
    "quantity": { "kind": "each_of_up_to", "n": 2 }
  }
}
```

**Battlefield creature you control (default)**

```json
{
  "kind": "permanent",
  "characteristics": { "types": ["creature"] },
  "context": { "controller": "you" }
}
```

## Migration from current `ObjectFilter`

| Current field | New home |
|---------------|----------|
| `types` / `notTypes` / `subtypes` / `notSubtypes` / `keywords` | `characteristics` |
| `controller` string | `context.controller` enum |
| `another` / `nontoken` / `status` / `youAndOther` / `barePlural` | `context` |
| `targeted` | `selection.targeted` |
| `quantity: "one_or_more"` | `selection.quantity` |
| `text` | `text` (escape only) |
| *(new)* `kind` / `zone` | from “card”/“spell” + effect zone / explicit NP |
| *(new)* `NumPred` | toughness/MV comparators (later wave) |

**Serde strategy (implementation choice, lock in plan):**

- Prefer **one breaking reshape** (same as prior ObjectFilter big-bang): rewrite goldens; no dual fields.
- Optional short alias layer only if CLI/fixtures force it — default is clean break.

## Parse / emit

- Extend `np::parse` / `np::emit` to fill/read layers.
- Grammar additions (wave 1): trailing `card`, `spell`; `artifact or enchantment`; `an opponent controls` / `defending player controls`; keep existing another/nontoken/you control/with keywords/type OR.
- Emit must round-trip: `kind=card` ⇒ print `card`; type OR ⇒ `A or B`; opponent controller ⇒ `an opponent controls`.
- When `zone` is only on the parent effect (`ReturnToHand.from`), emit may still say “from your graveyard” on the **effect**; the match still carries `kind=card` (+ optional `zone` mirror).

## Implementation waves

### Wave 1 (MSH tiping + analytics foundation)

- Introduce layered shape (or expand flat fields equivalently, then nest).
- Parse/emit: **card/spell kind**, **type OR**, **subtype + card**, **controller opponent / defending player**.
- Migrate fixtures that today use `text` for those patterns (White Widow, Decoy Ploy, Go Nuts, …).
- Baseline MSH must not drop.

### Wave 2

- Quantities: `up to N`, `each of up to N`, exact N.
- Migrate White Widow counters mode and similar.
- **Partial (2026-08-15):** `up to N` parse/emit as `selection.quantity: "up_to_N"` string; honesty leftover `filter_text`. Enum `QuantitySpec` deferred to waves 3–4.

### Wave 3

- `NumPred` on toughness / mana value / power.
- Status beyond today’s string list where needed (`tapped`).
- Unify effect `from` zone with `ObjectMatch.zone` where redundant (mirror OK short-term).

### Wave 4 (MSH-shaped)

- Nested `anyOf` for zone-disjoint / uneven-modifier ORs; distributed `notTypes` / `notSubtypes`; `otherThan`.
- **Locked detail:** [ObjectMatch waves 3–4 (MSH-shaped)](./2026-08-15-objectmatch-waves3-4-design.md).
- **Plan:** [ObjectMatch waves 3–4 implementation](../plans/2026-08-15-objectmatch-waves3-4.md).

## Analytics / gameplay uses (why this shape)

| Query | How |
|-------|-----|
| GY recursion density | `kind=card` ∧ `zone=graveyard` ∧ selection.targeted |
| Creature removal | effect Destroy/Exile ∧ `types` contains creature ∧ targeted |
| Fight / bite lines | Fight ∧ opponent controller |
| Tribal payoffs | `subtypes` contains Hero/Villain/… on filters or grants |
| Instant/sorcery matter | `types` OR instant\|sorcery on cast filters |

These queries are impossible (or brittle) against `text`.

## Success criteria

- [ ] Spec’d layers map 1:1 to CR 109.2 / 109.3 / 110.5 / 115
- [ ] Wave 1: zero `text` on the MSH examples listed in “Worked examples”
- [ ] `np` remains the single parse/emit path
- [ ] `cargo test -p mtg-compiler` green; `check-baseline msh` ok
- [ ] Documented escape policy: `text` only when parse returns unstructured remainder

## Risks

| Risk | Mitigation |
|------|------------|
| Zone duplicated on effect + match | Wave 1 allow mirror; wave 3 collapse |
| Emit wording drift on “card” / opponent | Golden + honest_hist before/after |
| Over-nesting hurts hand edits | Keep JSON shallow enough; nest only logical groups |
| Controllers as free strings creep back | Enum `ControllerRef` from day one in wave 1 |

## Open choices (lock in implementation plan)

1. Rename type to `ObjectMatch` vs keep `ObjectFilter` name with nested fields.
2. Whether `ReturnToHand.from` becomes derived from `match.zone` in wave 1 or wave 3.
3. Flat-with-prefixes vs nested JSON for serde (nested preferred for CR clarity).

**Defaults unless overruled:** rename to `ObjectMatch` (alias `ObjectFilter` optional), nest JSON, collapse `from` in wave 3.
