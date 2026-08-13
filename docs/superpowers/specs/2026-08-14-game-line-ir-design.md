# Game Line IR design

**Date:** 2026-08-14  
**Status:** Approved design (task 1); play-line inventory + CR gap review  
**IR version:** `0.1.0`

**Companion specs:**
- [GameLine tree design](./2026-08-14-gameline-tree-design.md) — structure, rationale, class/data diagram
- [CR mapping](./2026-08-14-cr-mapping.md) — rule ↔ node tables, gap review
- Schemas: `schema/game-line.schema.json`, `schema/costs.schema.json`

## Purpose

A **Game Line** is a typed tree describing what a single Magic card *is* and *does* from Oracle text: how it can be cast or played, what permanent/spell it becomes, its abilities/effects, and objects it defines (tokens, emblems, transformed faces).

It is **not** a match simulator (no priority, global stack, or other cards on the battlefield).

## Pipeline (epic v0)

```
CardOracle → compile → GameLine (+ diagnostics, coverage)
GameLine   → decompile → CardOracle
GameLine   → validate
GameLine   → toSynergyIndex  (derived, non-canonical)
```

Round-trip target: normalized Oracle fidelity; aspirational ~80% on `legal:standard` (oracle-unique). Unparsed text uses `raw_clause` / `raw_effect` so decompile can still recover Oracle.

## Root shape

```
CardGameLine
├── irVersion
├── oracleKey
├── layout
├── playLines[]          # cast | play_land | cast_alt | cast_as | cast_face | raw_play
├── useLines[]?          # cycling, suspend/foretell/plot prep, … (NOT cast/play)
├── diagnostics[]?
└── coverage?
```

Optional Oracle face metadata may exist for decompile; **gameplay truth** is play-line-centric.

## Cost model (CR 118 / 202 / 601) — formal

**Invariant:** *mana cost* (characteristic) ≠ *what you pay*. Alternative and additional costs change payment only (118.8d, 118.9c). Mana value still comes from the relevant mana cost characteristic (202.3), with DFC/X special cases.

### Layers of a cost

| Layer | CR | Meaning | IR field |
|---|---|---|---|
| **Mana cost** | 202 | Printed/characteristic mana cost of the spell/face | `costs.manaCost` |
| **Mana value** | 202.3 | Derived from that mana cost | `costs.manaValue` |
| **Payment** | 118.9 / 601 | What replaces or is the mana payment for this cast | `costs.payment` |
| **Additional** | 118.8 | Paid *in addition*; any number; some optional | `costs.additional[]` |
| **Payment methods** | 702.* | How the *mana portion of the total cost* may be paid (convoke, delve, …) | `costs.paymentMethods[]` |
| **Reductions** | 118.7+ | Declared reductions tied to the line/ability | `costs.reductions[]` |
| **X** | 107.3 | Where X appears / how chosen | `costs.x` |

Only **one** alternative cost may apply to a given cast (118.9a). Additional costs stack (118.8a).

### `payment.mode`

| mode | When | Pays |
|---|---|---|
| `mana` | Normal cast / default | `manaToPay` (usually = `manaCost`) |
| `alternative` | Flashback, escape, evoke, … | `payment.alternative` **instead of** mana cost |
| `characteristics` | `cast_as` (prototype, adventure half, …) | This line’s `manaCost` **is** the spell’s mana cost for that cast (not 118.9) |
| `land_play` | `play_land` | No mana payment |
| `free` | “without paying its mana cost” / plotted cast | Pay 0 mana (other costs may still apply) |
| `raw` | Unparsed | `raw` component |

### Mapping play line kinds → costs

| `playLines.kind` | Typical `payment.mode` | `manaCost` on the line |
|---|---|---|
| `cast` | `mana` | Face/card printed mana cost |
| `cast_alt` | `alternative` | **Unchanged** printed mana cost (characteristic); payment in `alternative` |
| `cast_as` | `characteristics` | The **alternate characteristic** mana cost (prototype box / adventure) |
| `cast_face` | `mana` or as face requires | Chosen face’s mana cost |
| `play_land` | `land_play` | usually `null` |
| `raw_play` | `raw` | as parsed |

### Activated abilities

Use `ActivationCost` (`costs.schema.json` → `ActivationCost`): ordered `components[]` (mana, tap, sacrifice, loyalty ±N/−X, …). Power-up ETB discount → `reductions[]` on that activation cost (`kind: power_up_entered_this_turn`).

### Shape on a play line

```json
{
  "kind": "cast_alt",
  "from": "graveyard",
  "speed": "instant",
  "costs": {
    "manaCost": "{1}{R}",
    "manaValue": 2,
    "payment": {
      "mode": "alternative",
      "alternative": {
        "kind": "flashback",
        "mana": "{3}{R}",
        "replacesManaCost": true
      }
    },
    "additional": [],
    "paymentMethods": [{ "kind": "convoke" }]
  }
}
```

Teamwork / kicker example:

```json
"costs": {
  "manaCost": "{G}",
  "manaValue": 1,
  "payment": { "mode": "mana", "manaToPay": "{G}" },
  "additional": [
    {
      "kind": "teamwork",
      "optional": true,
      "value": 3,
      "text": "tap any number of creatures you control with total power 3 or more"
    }
  ]
}
```

Spree / per-mode costs: put mode-specific payments in `additional[]` with `modeId`, or on each `mode_choice.modes[i].cost`.

### Schema

Canonical types: [`schema/costs.schema.json`](../../../schema/costs.schema.json). Play lines and activated abilities reference `costs` / `activationCost`.

Legacy fixture fields `cost` / `additionalCosts` remain readable during migration; compilers should emit `costs`.

## Play lines — inventario de cobertura


Hoy el spec solo detalla bien: cast/play_land por tipo, DFC/MDFC, adventure/split a alto nivel, saga, power-up, teamwork/modales. Falta tipificar el resto del **gameplay de “cómo entra / se usa esta carta”**.

### Taxonomía de `playLines[].kind` (propuesta ampliada)

| kind | Qué es | Zona origen típica | Notas CR |
|---|---|---|---|
| `cast` | Cast por mana cost impreso | hand (u otra si efecto lo permite) | 601 |
| `play_land` | Jugar tierra | hand | 305; nunca spell |
| `cast_alt` | Cast con **alternative cost** keyword | varía | flashback, escape, evoke, … |
| `cast_as` | Cast con **otro conjunto de características** (no es alt-cost CR) | hand | adventure half, prototype, mutate?, bestow-as-aura |
| `cast_face` | Cast eligiendo cara DFC | hand | modal / transforming MDFC |
| `raw_play` | Texto de play/cast no tipificado | — | fallback |

`cast_alt` vs `cast_as`: Prototype/Adventure **no** son alternative costs (CR); son otra “cara” de características. Flashback/Escape **sí** son alternative costs.

Campos comunes en toda play line: `from`, `speed`, `face`/`halfId`, **`costs`** (ver Cost model), `asThough[]` (flash, …), hijo `as_permanent` | `as_spell` | nested.

### Alternative costs → `cast_alt` (alta prioridad Standard / evergreen)

| Keyword | from | Efecto colateral a modelar |
|---|---|---|
| Flashback | graveyard | exile on leave stack |
| Escape | graveyard | exile N other cards; a menudo bonus al escapar |
| Disturb | graveyard | cast back face / transformed |
| Retrace | graveyard | discard land additional |
| Jump-start | graveyard | discard card |
| Aftermath | graveyard | cast half from GY |
| Evoke | hand | sacrifice on ETB (triggered/replacement) |
| Warp | hand → exile later | cast again from exile (segunda play line) |
| Impending | hand | delayed creature-ness |
| Spectacle / Surge / Prowl / Freerunning | hand | conditional alt cost |
| Emerge | hand | sacrifice creature; MV rules |
| Dash / Blitz | hand | return/exile EOT + often draw |
| Overload | hand | text change / targets all |
| Cleave | hand | strip bracketed text |
| Bestow | hand | **`cast_as` Aura** (not classic alt-cost); enchant quality |
| Mutate | hand | **`cast_as` / special** merge onto target (`mutate_onto`) |
| Morph / Disguise / Manifest / Cloak | hand | face-down cast (`cast_alt`/`cast_as` + 708 status); turn-face-up ability |
| Madness | hand→exile→cast | timing especial al discard |
| Miracle | library→reveal→cast | timing al draw |

Cada uno: `cast_alt` + `keyword` + `from` + coste + flags de post-cast (exile, sacrifice, …).

### `cast_as` / layouts (características distintas)

| Caso | Play lines |
|---|---|
| Adventure | cast creature **y** cast adventure (`as_spell`); adventure no es alt-cost |
| Prototype | cast normal **y** cast prototyped (P/T/cost/color distintos) |
| Split / Fuse | cast left, cast right, optionally fuse |
| Room (DKM) | doors / unlock — modelar como chapters o play modes |
| Omen / Station / Prepare | layouts nuevos → catalog + `cast_as`/`raw_play` hasta tipificar |

### `useLines` (no son cast/play de la carta como hechizo/tierra)

| kind | Ejemplos |
|---|---|
| `activate_in_hand` | Cycling, channel, discard-activated |
| `special_action` | Suspend (exile+counters), Foretell (pay {2} exile), Plot (plot cost exile), Companion ({3} to hand) |
| `cast_later` link | Tras suspend/foretell/plot: play line `cast`/`cast_alt` con `from: exile` y coste resultante (a menudo free / foretell cost) |

**Importante:** Suspend/Foretell/Plot = **dos pasos**: `useLine` (preparación) + `playLine` (cast posterior). No colapsar en una sola play line si se quiere fidelidad a CR.

### Cost modifiers (folded into Cost model)

See **Cost model** above. Convoke/Delve/Affinity → `paymentMethods`. Kicker/teamwork/entwine → `additional`. Do not invent extra play lines unless the text grants a distinct cast permission (alt cost / other characteristics).

### Attachments & auras (gameplay frecuente)

Bajo `as_permanent` / al cast:

- Aura: `enchant` restriction (static) + attach on resolve
- Equipment: `equip` activated; `attach` effects
- Fortify / Roles / Curses: mismos patrones

No son play lines extra, pero el árbol debe tipificarlos (hoy casi ausentes en el spec).

### Structured permanents (azúcar de ability, como saga)

| Subtype / layout | Nodos sugeridos |
|---|---|
| Saga | `saga_chapter` (ya) |
| Class | `class_level` (activated advance + static while level≥N) |
| Case | `case_solve` / to-solve abilities |
| Leveler | `level_up` + striation static P/T/abilities |
| Battle | cast + defense; siege cast rules; defeat trigger |
| Planeswalker | loyalty abilities (activated+loyalty) — ya flags |
| Rooms | door unlock / locked halves |

### Face transitions (anidados, no play lines)

Además de `transform_permanent`: `flip_permanent`, `turn_face_up` (morph), `meld_result` blueprint, `convert` (si aplica), back→front transform si el texto lo dice.

### Abilities / effects aún flojos en el spec

Prioridad para Standard + evergreen:

**Triggers:** ETB/LTB/die/attack/block/damage/draw/cast/play land/combat damage; delayed (“at next end step”); intervening if.

**Activated:** tap abilities, loot, sac outlets, loyalty ±N/−X, equip, crew, station, exhaust/power-up (once).

**Static / continuous:** anthem/pump, grant keyword, “can’t…”, landwalk-like, hexproof/shroud variants, CDA (“is all colors”, “*/*”).

**One-shots:** search, tutor patterns, mill, surveil, scry, impulse (`exile`+`allow_play`/`allow_cast`), copy spell/permanent, counter spell, fight/bite, proliferate, amass, investigate, create Food/Clue/Treasure/Maps, venture, connive, etc. → catálogo de `Effect.kind` versionado (no solo los listados en v0 temprano).

**Replacement:** enters tapped, enters with counters, “as … enters choose”, “if would die, … instead”, damage prevention vs replacement distinction.

### Qué ya está “cerrado” vs backlog

| Cerrado en diseño | Backlog explícito (añadir a catalogs + fixtures) |
|---|---|
| cast vs play_land | flashback, escape, disturb, evoke, warp, … |
| DFC / transforming MDFC / transform nest | morph/disguise face-down lines |
| saga_chapter, power-up activated | class/case/leveler/battle/room sugars |
| mode_choice + additionalCosts | paymentMethods (convoke/delve) |
| token/emblem blueprints | aura enchant + equip attach model |
| raw_clause escape | suspend/foretell/plot two-step useLine+cast |

### Regla de producto

El IR **debe poder representar** todas las filas anteriores (kinds/flags). La épica v0 **implementa plantillas** por frecuencia en Standard; lo no plantillado → `raw_*` + diagnostic, sin borrar la categoría del diseño.

## Cast vs play (CR)

| Term | Rule | IR |
|---|---|---|
| Cast a spell | 601.2 | `playLines[].kind = cast` |
| Play a land | 305.1 | `playLines[].kind = play_land` (no stack) |
| Play a card | 601.1a / 701.18b | Effect kinds `allow_play` (land **or** cast) vs `allow_cast` |
| Cycling etc. | 702.29 | `useLines` / hand activated — **not** a play line |

Default play line from card types:

| Types | Default play line | Child |
|---|---|---|
| Land (or land+other, 305.9) | `play_land` | `as_permanent` |
| Permanent spells | `cast` | `as_permanent` |
| Instant / sorcery | `cast` | `as_spell` |
| MDFC / transforming MDFC | One play line per **legal** face | per face |

## Play line children

### `as_permanent`

`state` (name, supertypes, types, subtypes, power/toughness, loyalty, defense, colors…) + `abilities[]` in Oracle paragraph order.

### `as_spell`

`state` + `abilities[]` (typically `spell_ability`).

### Nested objects

- `create_token` / `create_emblem` → `token_blueprint` / `emblem_blueprint` (same permanent/ability shape).
- Transform effect → `transform_permanent` (same shape as `as_permanent`).

## Abilities

| kind | CR |
|---|---|
| `keyword_ability` | 702 sugar → underlying static/activated/triggered |
| `spell_ability` | 113.3a |
| `activated_ability` | 113.3b (`mana`, `loyalty`, `power_up` flags) |
| `triggered_ability` | 113.3c |
| `static_ability` | 113.3d |
| `replacement_effect` | 614 (e.g. enters-with-counters) |
| `prevention_effect` | 615 |
| `saga_chapter` | 714 sugar over chapter triggers |
| `raw_clause` | unmatched paragraph |

`usesStack` is implied: true for spell/activated/triggered (except **mana** abilities — activated *or* triggered, 113.4); false for static/replacement/prevention.

Abilities that only function in some zones (113.6) should carry `functionsIn: Zone[]` (e.g. flashback static in graveyard; cycling in hand; “can’t be countered” on stack).

## Effects 609–616 (required in IR)

- **610 one-shot** → effect nodes (`draw`, `damage`, `put_counter`, `allow_play`, …) or `raw_effect`.
- **611 continuous** → usually under `static_ability` (or timed continuous from another ability) with `duration`.
- **613 layers** → continuous effects that change characteristics carry `layer` (1–7). Annotation on this card only; no multi-object layer resolution.
- **614 replacement** → `replacement_effect`.
- **615 prevention** → `prevention_effect`.
- **616** multi-object interaction → out of single-card tree (documented only).

## Multiface (play-line-centric)

One tree = one card in hand.

| Layout family | Play lines from hand | Nested transform |
|---|---|---|
| Transforming DFC (classic) | Front only | Yes |
| Modal DFC | Choose one face (`cast` or `play_land`) | No |
| Transforming MDFC | Both faces + transform | Yes |
| Adventure / split | Per half | No |

Do not invent a `cast` play line for a face that cannot be cast (e.g. land back with no mana cost → `play_land` only; classic transform back → only via `transform_permanent`).

## Sagas

- Intrinsic: enters with lore counter (replacement).
- `saga_chapter` I/II/III… with chapter effects (tokens as nested blueprints).
- Sacrifice after final chapter: SBA metadata, not a play line.

## Power-up (702.193)

**Not** a second play line from hand. Model as `activated_ability` with `power_up: true`, `once: true`, and cost reduction if the permanent entered this turn (reduce by that permanent’s mana cost). Synergy projection may tag “ETB-turn effective cost” without faking a cast.

## Modals & additional costs

```
play_line.additionalCosts[]   # e.g. teamwork:3 optional
mode_choice
  select: one | both | n
  upgrade: { when: teamwork_paid | kicked | …, select: both }
  modes: [ effects… ]
```

## Targets & conditions (templates)

Targets: `self`, `you`, `opponent`, `player`, `it`, `target`+filter, `choice`, `permanents`/`cards`+filter, `raw`.  
Conditions: `self_has_counter`, `control`, `compare`, `raw`.

## Coverage

```
coverage: { typedChars, rawChars, typedRatio, … }
```

Used by corpus reports; golden fixtures may declare `expectedCoverage`.

## Out of scope for the IR

Match simulation, global stack, SBAs between objects, resolving 616 across multiple permanents, full 608 resolution engine.

## CR gap review (summary)

Full table lives in [2026-08-14-cr-mapping.md](./2026-08-14-cr-mapping.md#cr-gap-review-2026-08-14). Highest-impact gaps for the IR:

1. **`functionsIn` zones (113.6)** on abilities / cast permissions  
2. **Cost model** — mana vs alternative vs additional vs payment methods (107/118/601)  
3. **701 keyword actions** as `Effect.kind` vocabulary (distinct from 702 abilities)  
4. **Linked abilities (607)** for exile/cast and “the exiled card”  
5. **Predefined tokens (111.10)** via catalog expansion  
6. **Face-down status (708)** vs characteristics  
7. **Delayed triggers (603.7)**  
8. **Targeting (115)** — any target, distribute/divide, modal targets  
9. **Layouts 717–722** (Attraction, Omen, Station, Preparation) + Rooms/Case/Class sugars  
10. Doc consistency: **prototype/bestow/mutate → `cast_as`**, not `cast_alt`
