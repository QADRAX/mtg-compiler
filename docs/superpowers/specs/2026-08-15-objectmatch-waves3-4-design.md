# ObjectMatch waves 3–4 (MSH-shaped) — design

**Date:** 2026-08-15  
**Status:** Approved (user: approach 2, sections 1–3 OK)  
**Approach:** Wave 3 infra + wave 4 MSH-shaped NPs (not full boolean AST)  
**Companion:**
- [ObjectMatch CR](./2026-08-15-object-match-cr-design.md) — layered match; waves 1–4 outline
- [ObjectRef anaphora](./2026-08-15-objectref-anaphora-design.md) — demonstratives; out of scope for names/`he`/`she`
- [Effect semantic CR](./2026-08-15-effect-semantic-cr-design.md) — effect keep-text (not this wave)

## Problem

After wave 1 (kind/type OR/controllers) and partial wave 2 (`up to N` as `selection.quantity: "up_to_1"` string), MSH still hides structure behind `ObjectMatch.text` for several queryable NPs. Honesty now fails on `filter_text`, which is correct — but the IR still cannot express:

- `nonland, nontoken permanent`
- `noncreature artifact or noncreature enchantment`
- `instant and/or sorcery cards`
- multi-type OR with `non-Aura`
- zone-disjoint OR (battlefield creature **or** GY creature card)
- `other than enchanted creature`

Separately, `quantity: "up_to_1"` is still an opaque string, not `QuantitySpec`.

## Goals

- Tipar las NPs ancla MSH sin `filter.text`.
- Cerrar `Selection.quantity` como enum tipado (`QuantitySpec`).
- Añadir `any_of` mínimo + `other_than` + `NumPred` scaffold + `not_subtypes` / negaciones.
- Un solo camino `np::{parse,emit}`; effect_text no inventa parsers de NP.
- Baseline MSH puede bajar; honesty > golden pins.

## Non-goals

- Boolean AST general (`and`/`or`/`not` arbitrarios).
- ObjectRef para nombres propios / `he`/`she`/`her` (oleada aparte).
- Ability-as-source (`activated or triggered ability … from a … source`).
- Effect wave 6 (`GrantAbility` / `Continuous` / dig-`Look`).
- Hacer que `keep_text_effect` tumbe honesty (radar C).
- Colapsar obligatoriamente `ReturnToHand.from` ↔ `match.zone` (mirror permitido).

## Decision: Approach 2

**Wave 3 infra** (QuantitySpec, NumPred, status mínimo) **+ wave 4 MSH-shaped** (`notTypes`/`notSubtypes`, type OR / and-or, `any_of` zone-disjoint, `other_than`).

Not approach 1 alone (no baja `filter_text` en MSH) and not approach 3 (full boolean AST).

## IR shape

### QuantitySpec (breaking)

Replace `Selection.quantity: Option<String>` with:

```rust
pub enum QuantitySpec {
    OneOrMore,
    Exactly { n: i64 },
    UpTo { n: i64 },
    EachOfUpTo { n: i64 },
}
```

JSON (tagged):

```json
{ "kind": "up_to", "n": 1 }
{ "kind": "each_of_up_to", "n": 2 }
{ "kind": "one_or_more" }
{ "kind": "exactly", "n": 3 }
```

Migrate all existing `"up_to_1"` / `"one_or_more"` string goldens in the same change set.

### Characteristics

Already has `types`, `not_types`, `subtypes`, `not_subtypes`, `keywords`. This wave:

- **Use** `not_types` / `not_subtypes` in parse/emit (e.g. `noncreature`, `nonland`, `non-Aura`).
- Add optional `NumPred` fields: `mana_value`, `power`, `toughness` (scaffold; few MSH anchors).

```rust
pub enum NumPred {
    Eq { n: i64 },
    Gte { n: i64 },
    Lte { n: i64 },
}
```

### MatchContext

```rust
pub other_than: Option<Box<ObjectRef>>,  // “other than enchanted creature” (boxed for Rust cycle)
```

Status: keep `status: Vec<String>` for now; type `tapped` / `attacking` when peel is trivial. No dedicated status enum required for anchors.

### any_of (wave 4 minimum)

```rust
pub struct ObjectMatch {
    // … existing leaf fields …
    /// Mutually exclusive with a filled leaf predicate.
    pub any_of: Option<Vec<ObjectMatch>>,
}
```

**Nesting rule:** `selection` (targeted + quantity) lives on the **parent**. Children are predicate-only (kind/zone/characteristics/context). Parent leaf `characteristics` / `kind` empty when `any_of` is set.

### Zone

NP suffixes `on the battlefield` / `in a graveyard` / `in your graveyard` set child `zone`. Do not force collapsing effect-level `from` in this wave.

## Worked examples (anchors)

### Justice / Wiccan — nonland nontoken permanent

`up to one target nonland, nontoken permanent` / `another target nonland, nontoken permanent`

```json
{
  "characteristics": { "notTypes": ["land"] },
  "context": { "nontoken": true, "another": false },
  "selection": { "targeted": true, "quantity": { "kind": "up_to", "n": 1 } }
}
```

(Wiccan: `another: true`, no `up_to`.)

### Guerrilla Gorilla — distributed notTypes

`target noncreature artifact or noncreature enchantment`

```json
{
  "characteristics": {
    "types": ["artifact", "enchantment"],
    "notTypes": ["creature"]
  },
  "selection": { "targeted": true }
}
```

Emit: **lock distributed form** to match oracle — `noncreature artifact or noncreature enchantment` (repeat `noncreature` per disjunct).

### Rewrite History — and/or + card

`up to two target instant and/or sorcery cards`

```json
{
  "kind": "card",
  "characteristics": { "types": ["instant", "sorcery"] },
  "selection": { "targeted": true, "quantity": { "kind": "up_to", "n": 2 } }
}
```

Emit may use `and/or` when both instant and sorcery and `kind=card` (MSH oracle wording).

### Absorbing Man — rich OR + non-Aura

`up to one target artifact, non-Aura enchantment, or land`

```json
{
  "anyOf": [
    { "characteristics": { "types": ["artifact"] } },
    {
      "characteristics": {
        "types": ["enchantment"],
        "notSubtypes": ["Aura"]
      }
    },
    { "characteristics": { "types": ["land"] } }
  ],
  "selection": { "targeted": true, "quantity": { "kind": "up_to", "n": 1 } }
}
```

Alternative if peel prefers flat type list + not_subtypes only when every branch is simple — **prefer `any_of`** when modifiers are not uniform across disjuncts.

### Taskmaster — zone-disjoint OR

`up to one target creature on the battlefield or creature card in a graveyard`

```json
{
  "anyOf": [
    {
      "zone": "battlefield",
      "characteristics": { "types": ["creature"] }
    },
    {
      "kind": "card",
      "zone": "graveyard",
      "characteristics": { "types": ["creature"] }
    }
  ],
  "selection": { "targeted": true, "quantity": { "kind": "up_to", "n": 1 } }
}
```

### Secret Invasion — other_than (duration on effect)

NP: `up to one target creature other than enchanted creature`  
(Oracle may continue with `until this Aura leaves the battlefield` on the **effect**, not the match.)

```json
{
  "characteristics": { "types": ["creature"] },
  "context": {
    "otherThan": {
      "kind": "filter",
      "filter": {
        "characteristics": { "types": ["creature"] },
        "context": { "status": ["enchanted"] }
      }
    }
  },
  "selection": { "targeted": true, "quantity": { "kind": "up_to", "n": 1 } }
}
```

Emit tip: `enchanted creature`. If a dedicated `ObjectRef`/`EffectTo`-style enchanted tip lands later, migrate; this wave may keep the small filter+status shape. Residual `text` on the **outer** match is failure; residual only on the tip is a documented escape for one release if status peel slips.

## Parse / emit / compile

**Peel order:**

1. `each of up to N` / `up to N` → `QuantitySpec`
2. `target` → targeted
3. Detect zone-disjoint / modifier-uneven `A or B` → parent `any_of`
4. `another` / `nontoken` / `nonland` / `noncreature` / `non-Aura` / …
5. Head: permanent / types OR / `and/or` / trailing `card`/`spell`
6. Controller / zone suffixes
7. `other than X` → `other_than`
8. Else residual `text`

**Emit:** structured fields first; `text` last resort. Parent quantity/target once; children without re-prefixing.

**Compile:** effect_text continues to call `np::parse` / `subject_object_ref`. No parallel NP grammar in effect modules.

## Honesty / baseline

- Leftover `filter_text` stays (fails honest when residual English remains).
- Rewrite goldens for quantity enum migration + anchors.
- `check-baseline msh`: update pin to live if counts drop.
- Do not change keep-text A → leftover policy in this wave.

## Testing

| Layer | What |
|-------|------|
| Unit NP | One test per anchor phrase: parse shape + emit round-trip |
| Unit IR | Serde `QuantitySpec`, `any_of`, `other_than`, `NumPred` |
| Golden | `write-golden` anchors + any fixture broken by quantity migration |
| Suite | `cargo test -p mtg-compiler` |
| Baseline | `check-baseline msh` → pin live |

## Success criteria

- [x] `Selection.quantity` is `Option<QuantitySpec>` (no `"up_to_1"` strings)
- [x] Anchors have no `filter.text` on the typed NP: Justice, Wiccan, Guerrilla Gorilla, Rewrite History, Absorbing Man, Taskmaster, Secret Invasion (NP)
- [x] Guerrilla uses `not_types` (+ type OR)
- [x] Taskmaster uses `any_of` with distinct zones
- [x] Secret Invasion: `other_than` on match; duration not stuffed into match `text`
- [x] Tests green; baseline pinned to live

## Risks

| Risk | Mitigation |
|------|------------|
| Absorbing Man OR too rich | Prefer `any_of` branches; residual if peel fails |
| `and/or` vs `or` emit drift | Lock emit to oracle wording in unit + golden |
| Quantity nesting bugs | Selection only on `any_of` parent |
| Mass golden churn on quantity | Batch rewrite; allow baseline drop |
| Enchanted tip residual | Outer NP still typed; tip may residual one release |

## Open choices (locked)

1. **Selection on parent** for `any_of` — locked (section 1).
2. **Absorbing Man** as `any_of` when modifiers uneven — locked.
3. **Secret Invasion duration** on effect, not match — locked.
4. **Names / pronouns** out of scope — locked.

## Implementation notes (for plan)

Suggested task order:

1. IR: `QuantitySpec` + migrate string quantities (compile/decompile/fixtures).
2. IR: `NumPred` fields + `other_than` + `any_of`.
3. NP peel: negations / and-or / zone suffixes.
4. NP: `any_of` + `other_than`.
5. Anchor unit tests (TDD).
6. Rewrite goldens + baseline pin.
7. Tick success criteria on this doc + companion wave list.
