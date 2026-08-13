# GameLine tree — design document

**Date:** 2026-08-14  
**Status:** Design (task 1)  
**IR version:** `0.1.0`  
**Companion specs:**
- [IR reference](./2026-08-14-game-line-ir-design.md) — inventory, cost model detail, backlog
- [CR mapping](./2026-08-14-cr-mapping.md) — rule ↔ node tables, gap review
- Schemas: `schema/game-line.schema.json`, `schema/costs.schema.json`

## 1. What this document is

A **logical design** of the GameLine tree (also called Game Line Graph in product language): sections, why they exist, data/class model, and how each part maps to the Magic Comprehensive Rules (CR).

It answers: *If I hold one card, what tree describes its intrinsic gameplay?*

It does **not** answer: *What happens in a multiplayer match?* (no global stack, priority, or other cards).

## 2. Design goals and constraints

| Goal | Implication for the tree |
|---|---|
| Synergy / archetype search | Stable, typed nodes (`grant_keyword`, `create_token`, …) + derived tags |
| Oracle fidelity (~80% Standard) | Ordered abilities ≈ paragraphs (113.2c); `raw_clause` when unparsed |
| Multi-language | JSON-serializable AST; schemas are SSOT |
| CR honesty | `cast` ≠ `play_land`; alt cost ≠ additional cost; replacement ≠ ETB trigger wording |
| One card in hand | Multiface = multiple `playLines` + nested `transform_permanent`, not two unrelated cards |

**Canonical vs derived:** the tree is canonical. `toSynergyIndex` is a projection (not used for round-trip).

## 3. Mental model (player with a card)

```mermaid
flowchart TB
  Hand[Card_in_hand]
  Play[playLines_how_it_enters]
  Use[useLines_other_uses]
  Obj[as_permanent_or_as_spell]
  Abil[abilities_ordered]
  Eff[effects_609_616]
  Nest[nested_objects_tokens_transform]

  Hand --> Play
  Hand --> Use
  Play --> Obj
  Obj --> Abil
  Abil --> Eff
  Eff --> Nest
  Abil --> Nest
```

1. **Identity** — which Oracle card / layout.  
2. **Play lines** — legal ways *this* card becomes a spell or land on the battlefield path.  
3. **Use lines** — other intrinsic uses (cycling, foretell exile) that are **not** casting/playing the card as that spell/land.  
4. **Object** — what exists after that line (`as_permanent` / `as_spell`).  
5. **Abilities** — CR 113 categories (+ sugars).  
6. **Effects** — CR 609–616 families.  
7. **Nesting** — tokens, emblems, transformed faces defined by *this* card’s text.

## 4. Tree sections (and why)

### 4.1 Root — `CardGameLine`

| Field | Why |
|---|---|
| `irVersion` | Deterministic evolution of the IR |
| `oracleKey` | Stable identity for fixtures/corpus |
| `layout` | Drives which play lines are legal (DFC, saga, adventure, …) |
| `playLines[]` | **Gameplay spine** — how you put the card into play / resolve it |
| `useLines[]?` | Hand/special uses that must not be confused with cast/play |
| `diagnostics[]?` | Compile gaps (`raw_clause`, unknown keyword, …) |
| `coverage?` | typed vs raw metrics for corpus |

**CR:** card as object (108–109); layout rules 709–722; casting/playing 601/305.

### 4.2 `playLines[]` — ways to bring the card into the game

Each line is one **permission path** the rules give this card.

| `kind` | Meaning | CR anchor |
|---|---|---|
| `cast` | Cast using mana cost | 601, 202 |
| `play_land` | Play as land (no stack) | 305 |
| `cast_alt` | Cast paying an **alternative cost** | 118.9 (flashback, escape, evoke, …) |
| `cast_as` | Cast with a **different characteristic set** | Adventure, prototype, bestow-as-Aura — *not* 118.9 |
| `cast_face` | Choose a DFC face to cast/play | 711/712 modal / transforming MDFC |
| `raw_play` | Unparsed permission | escape hatch |

**Why not one blob?** Triggers and effects care: “when you **cast**” ≠ “when you **play**” ≠ “enters”. The tree must preserve that distinction.

Child of a play line:

- `as_permanent` — resolves (or land play) to a permanent template  
- `as_spell` — instant/sorcery instructions (`spell_ability`)

Plus **`costs`** (see §6).

### 4.3 `useLines[]` — use without casting/playing as that object

| `kind` | Examples | CR |
|---|---|---|
| `activate_in_hand` | Cycling, channel | 702.29, 113.3b |
| `special_action` | Suspend exile, foretell {2}, plot, companion | 116 + keyword |
| `raw_use` | Unparsed | — |

**Two-step keywords:** Suspend / Foretell / Plot = `useLine` (prepare) **plus** a later `playLine` (`from: exile`). Collapsing them would lie about CR.

### 4.4 Object state — `ObjectState`

Characteristics needed to describe the permanent/spell face: name, supertypes, types, subtypes, P/T, loyalty, defense, colors.

**CR:** 205 type line; 208 P/T; 209 loyalty; 210 defense; 105/202 colors.

### 4.5 `abilities[]` — rules text as structured abilities

Order = Oracle paragraph order (**113.2c**), except keywords sharing a line.

| Node `kind` | CR category | Notes |
|---|---|---|
| `spell_ability` | 113.3a | Instant/sorcery body |
| `activated_ability` | 113.3b | Incl. mana (605), loyalty (606), power-up |
| `triggered_ability` | 113.3c | when/whenever/at; delayed 603.7 |
| `static_ability` | 113.3d | Incl. CDA 604.3 |
| `keyword_ability` | 702 sugar | Desugars to one of the four |
| `replacement_effect` | 614 | e.g. enters-with-counters |
| `prevention_effect` | 615 | Distinct from replacement |
| `saga_chapter` | 714 sugar | Chapter triggered |
| `raw_clause` | — | Unparsed paragraph |

`functionsIn: Zone[]` when needed (**113.6**) — e.g. flashback permission in graveyard.

### 4.6 Effects under abilities — 609–616

| Family | CR | Tree role |
|---|---|---|
| One-shot | 610 | `Effect` leaves (`draw`, `damage`, `create_token`, …) |
| Continuous | 611 | Often under `static_ability`; `duration`; **`layer`** if characteristics (613) |
| Replacement | 614 | `replacement_effect` or effect under it |
| Prevention | 615 | `prevention_effect` |
| Interaction | 616 | Out of single-card tree (multi-object) |

### 4.7 Nested objects

| Nest | Why |
|---|---|
| `token_blueprint` / predefined (111.10) | Card defines tokens; sub-tree of state+abilities |
| `emblem_blueprint` | 114 — abilities in command zone |
| `transform_permanent` / `flip_permanent` | Same card, other face gameplay under transform/flip |
| `mode_choice` | 700.2 modal spells/abilities |

## 5. Class / data diagram

Logical types (language-neutral). JSON field names match schemas.

```mermaid
classDiagram
  direction TB

  class CardGameLine {
    irVersion: string
    oracleKey: string
    layout: string
    playLines: PlayLine[]
    useLines: UseLine[]
    diagnostics: Diagnostic[]
    coverage: Coverage
  }

  class PlayLine {
    kind: cast_play_land_cast_alt_cast_as_cast_face_raw
    from: Zone
    speed: sorcery_instant
    face: front_back
    costs: CostModel
    asThough: string[]
  }

  class UseLine {
    kind: activate_in_hand_special_action_raw
    costs: CostModel
    activationCost: ActivationCost
    effects: Effect[]
  }

  class CostModel {
    manaCost: string
    manaValue: number
    payment: Payment
    additional: AdditionalCost[]
    paymentMethods: PaymentMethod[]
    reductions: CostReduction[]
    x: XSpec
  }

  class Payment {
    mode: mana_alternative_characteristics_land_play_free_raw
    manaToPay: string
    alternative: AlternativeCost
  }

  class AsPermanent {
    kind: as_permanent_transform_token_emblem
    state: ObjectState
    abilities: Ability[]
  }

  class AsSpell {
    kind: as_spell
    state: ObjectState
    abilities: Ability[]
    onResolve: Effect[]
  }

  class ObjectState {
    name: string
    supertypes: string[]
    types: string[]
    subtypes: string[]
    power: string
    toughness: string
    loyalty: string
    defense: string
    colors: Color[]
  }

  class Ability {
    kind: AbilityKind
    functionsIn: Zone[]
    linkGroup: string
    activationCost: ActivationCost
    keyword: string
    chapter: string
    trigger: object
    condition: object
    replaces: string
    effects: Effect[]
    text: string
  }

  class Effect {
    kind: string
    layer: int
    duration: string
    targets: Target[]
    condition: object
    tokenBlueprint: AsPermanent
    transformPermanent: AsPermanent
    modes: Effect[]
    select: string
    upgrade: object
  }

  CardGameLine "1" --> "*" PlayLine
  CardGameLine "1" --> "*" UseLine
  PlayLine "1" --> "0..1" CostModel
  PlayLine "1" --> "0..1" AsPermanent : asPermanent
  PlayLine "1" --> "0..1" AsSpell : asSpell
  UseLine --> CostModel
  CostModel --> Payment
  AsPermanent --> ObjectState
  AsPermanent --> Ability
  AsSpell --> ObjectState
  AsSpell --> Ability
  Ability --> Effect
  Ability --> ActivationCost
  Effect --> AsPermanent : nest
```

### Composition rules (validate)

1. Exactly one of `asPermanent` / `asSpell` on a successful typed play line (unless `raw_play`).  
2. `play_land` ⇒ `asPermanent` with `land` ∈ types; `payment.mode = land_play`.  
3. `cast_alt` ⇒ `payment.mode = alternative` and `costs.manaCost` still the characteristic mana cost.  
4. `cast_as` ⇒ `payment.mode = characteristics`.  
5. `abilities[]` order stable for decompile.  
6. Nested blueprints do not get their own hand `playLines` on the parent card.

## 6. Cost model (summary)

Full detail: IR design § Cost model + `schema/costs.schema.json`.

```mermaid
flowchart LR
  MC[manaCost_characteristic_202]
  Pay[payment_what_you_pay]
  Add[additional_118_8]
  Meth[paymentMethods_convoke_delve]
  MC -.->|"unchanged by alt/additional"| MV[manaValue]
  Pay --> Total[total_cost_to_cast]
  Add --> Total
  Meth --> Total
```

| Pay mode | Use |
|---|---|
| `mana` | Normal cast |
| `alternative` | Pay instead of mana cost (only one) |
| `characteristics` | This line’s mana cost *is* the spell’s (prototype/adventure) |
| `land_play` / `free` / `raw` | Land; free casts; unparsed |

Activated abilities use `ActivationCost.components[]` (tap, mana, loyalty, …).

## 7. Correspondence map (tree ↔ CR)

| Tree section | Primary CR | Secondary |
|---|---|---|
| Root / layout | 108–109, 709–722 | Scryfall layout enum |
| `playLines` cast / play_land | 601, 305 | 305.9 land+type |
| `cast_alt` | 118.9, 113.6d | 702 flashback/escape/… |
| `cast_as` | 715 adventure, 718 prototype, bestow/mutate | — |
| `useLines` | 116, 702.29 cycling | suspend/foretell/plot |
| `costs` | 118, 202, 107.3, 601.2 | 702 convoke/delve |
| `ObjectState` | 205, 208–210, 105 | — |
| Ability kinds | 113, 605, 606, 604.3 | 113.6 zones, 607 links |
| `keyword_ability` | 702 | catalog desugar |
| Effects | 609–615 | 701 keyword actions as `Effect.kind` |
| Tokens / emblems | 111, 114 | 111.10 predefined |
| Transform nest | 701.28, 711/712 | — |
| Saga chapters | 714 | — |
| Modals | 700.2 | spree / pawprints |
| Targets | 115 | filters as templates |
| `raw_*` | — | coverage / diagnostics |

## 8. Worked sketches

### 8.1 Normal creature (Captain America)

```
CardGameLine
└── playLine cast + costs.payment.mana
    └── as_permanent
        ├── keyword first_strike
        ├── replacement enters_with shield
        └── static grant hexproof (layer 6) while self_has_counter
```

### 8.2 Transforming MDFC (Jennifer // She-Hulk)

```
CardGameLine
├── playLine cast face=front …
│   └── as_permanent Jennifer
│       └── activated transform
│           └── transform_permanent She-Hulk (full ability tree)
└── playLine cast face=back …
    └── as_permanent She-Hulk
```

One card in hand; two cast paths; transform is nesting, not a second card.

### 8.3 Saga + tokens

```
playLine cast
└── as_permanent Saga
    ├── replacement lore on enter
    ├── saga_chapter I → create_token → token_blueprint (Villain + menace)
    ├── saga_chapter II → damage …
    └── saga_chapter III → create_token Treasure × count
```

### 8.4 Alt cost (flashback pattern)

```
playLine cast_alt from=graveyard
  costs.manaCost = printed
  costs.payment.mode = alternative
  costs.payment.alternative.kind = flashback
  └── as_spell …
```

## 9. What is intentionally outside the tree

| Out | Why |
|---|---|
| Priority / global stack / responses | Match engine |
| 616 ordering across multiple objects | Needs other permanents |
| Full 613 conflict resolution | Needs timestamps of other effects |
| Combat step machine | Match; attack *triggers on this card* stay |
| SBA simulation (704) | Match; saga “sacrifice after III” is metadata |

## 10. Implementation reading order

1. This document — mental model + class diagram  
2. [IR design](./2026-08-14-game-line-ir-design.md) — inventories, cost examples, backlog  
3. [CR mapping](./2026-08-14-cr-mapping.md) — normative tables + gap review  
4. `schema/*.schema.json` + `fixtures/cards/**` — executable contract  

## 11. Open design follow-ups

Tracked in CR gap review; highest leverage next:

- Catalog **701** keyword actions + **111.10** predefined tokens  
- Canonical choice: `cast_face` vs `face` on `cast` only  
- `linkGroup` shape for 607  
- Sugars: `class_level`, case, leveler, battle, rooms  
