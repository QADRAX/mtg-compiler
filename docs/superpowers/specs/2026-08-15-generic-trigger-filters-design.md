# Generic trigger filters (event + ObjectFilter)

**Date:** 2026-08-15  
**Status:** Approved + phase 1–2 landed (user: “a”, then “go”)  
**Goal:** Replace set-/subtype-specific trigger catalog keys with short `event` + typed `filter`.

## Decision

**Option A:** parametric `TriggerEvent { event, filter, targetFilter?, counter?, … }`.

## Phase 2 (landed)

| Change | Shape |
|---|---|
| Cast targeting | `cast_spell` + optional spell `filter` + `targetFilter` |
| Landfall | `etb` + `{ types:["land"], controller:"you" }` (ability word `Landfall` kept) |
| `with` keywords | `ObjectFilter.keywords` |
| Type OR | `types: ["instant","sorcery"]` / `["artifact","land"]` |

## Phase 1 (landed)

`etb`/`dies`/`cast_spell`/`put_counter`/`attacks`/`deal_damage` + `ObjectFilter` flags (`another`, `nontoken`, `quantity`, `status`, `notTypes`).

## Out of scope (later)

- Become-tapped / equipped-short flats still named
- `*_named` self-name operands (intentional)
- Ability-targets / return-to-hand complex events
