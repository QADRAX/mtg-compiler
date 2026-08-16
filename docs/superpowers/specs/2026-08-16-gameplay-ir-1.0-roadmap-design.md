# Gameplay IR 1.0.0 — language-decoupled roadmap

**Date:** 2026-08-16  
**Status:** Draft for review  
**Goal:** Reach `irVersion` **1.0.0** where GameLine is **100% gameplay**: validable as Magic rules structure and sufficient to author new cards without any English/oracle wording in the graph. Decompile alone owns style and surface English (oracle is the emit validator via closedOk).

**Related:**
- [gameplay-objectref-design](./2026-08-16-gameplay-objectref-design.md) (Source / SameAs — shipped through 0.4.0)
- [source-this-retirement-design](./2026-08-16-source-this-retirement-design.md) (**Wave A** detail)

## North star

| IR may contain | IR must not contain |
|----------------|---------------------|
| Rules identity (source, targets, filters, zones, events) | Printed pronouns / demonstratives / “how it was spelled” |
| Typed costs, effects, conditions, triggers | Free-English `extra` / `when: String` / template kinds named after English |
| Structured mana, counters, keywords as domain values | Oracle sentence fragments as the model |
| Honest `Unknown` *without* embedded English (gap marker only) | `Unknown` used as a bag for leftover oracle text |

**Authoring test:** given only typed GameLine + face characteristics, a designer can invent a legal card shape; emit produces English; no field requires pasting oracle prose.

## Smell inventory (complete)

### Critical — English / template kinds in the graph

| ID | Smell | Target shape |
|----|-------|----------------|
| C1 | `ObjectRef::This`, `EventSubject::SourceName` | `ObjectRef::Source` + emit cascade |
| C2 | `ActivationCosts.extra: [String]` | Typed cost atoms + `All` / `Or` |
| C3 | `MaySacrificeOrDiscard { sacrifice, discard: String }` | `May` + cost/action composition |
| C4 | `MayPay { cost: String }` | `May` + typed `Cost` |
| C5 | `AddMana.spend_only` / `cant_spend_to: String` | Typed mana restrictions |
| C6 | `ReplacementEffect.when: String` | Typed replacement event / intervening-if |
| C7 | `UseLine` mechanism/cost/from as `String` | Typed alternative/special action costs |
| C8 | Legacy trigger `"when": "enters"` (untyped) | `TriggerPred` only |

### High — weak composition / ad-hoc kinds

| ID | Smell | Target shape |
|----|-------|----------------|
| H1 | `IfYouDo` tied to template `May*` | Generic follow-up to a paid/chosen action |
| H2 | `Modal.choose: String` (`one`, `up_to_that_many`, `one_or_both_if_teamwork`, …) | Typed choose quantifier / modal frame |
| H3 | `CopySpec.abilities: Vec<String>` | Nested `Ability` / keyword refs, not prose |
| H4 | `KeywordAction` as opaque bridge | Prefer real `Effect` / cost / keyword grant atoms |
| H5 | Empty `Filter {}` dealers / hosts | `Source` (or explicit filter) |
| H6 | Underspecified `Continuous` / static remnants | Layered continuous effects with typed operands |

### Medium — free-string domain vocabulary (close for 1.0)

| ID | Smell | Target shape |
|----|-------|----------------|
| M1 | `types` / `subtypes` / `supertypes` / `status` as open strings | Closed enums or lexicon-backed IDs |
| M2 | `keywords: Vec<String>` | Keyword ID enum / registry |
| M3 | `counter: String` | Counter kind ID |
| M4 | `mana_cost: String` (`"{2}{B/R}"`) | Mana cost AST |
| M5 | `Payment.mode` / `payment_methods` strings | Typed payment / methods |
| M6 | `AdditionalCost` / `CostReduction.condition: Option<String>` | Typed conditions |
| M7 | Ability-word `name: Option<String>` on abilities | Presentational channel *outside* gameplay validation, or drop from gameplay IR |

### Low / honest gaps

| ID | Smell | 1.0 rule |
|----|-------|----------|
| L1 | `Ability` / `Effect` / `EventExpr` / activation `Unknown` | Allowed only as **gap marker** — no oracle text payload |
| L2 | Diagnostics `snippet` / `oracleParagraph` | Stay in diagnostics, never gameplay nodes |
| L3 | Face `name` / `typeLine` on GameLine root | Face identity OK; not ability wording |

## Version ladder → 1.0.0

Each wave ends with: lib green, MSH `promote-set` + `check-baseline`, closedOk not regressed without documented oracle-backed emit fixes. IR bump at wave end.

| Wave | IR | Scope | Closes |
|------|-----|--------|--------|
| **A** | 0.4 → **0.5.0** | Source-only ability source; delete `This` / `SourceName`; emit style cascade | C1, H5 (as touched) |
| **B** | 0.5 → **0.6.0** | Cost IR: atoms (`Mana`, `Tap`, `Sacrifice{filter}`, `Discard{filter}`, `PayLife`, …) + `All` / `Or`; kill `extra` | C2, parts of C4/C7/M5/M6 |
| **C** | 0.6 → **0.7.0** | `May` / choice / `WhenYouDo`\|`IfYouDo` compositional; delete `MaySacrificeOrDiscard`, string `MayPay` | C3, C4, H1 |
| **D** | 0.7 → **0.8.0** | Typed replacements; typed `UseLine`; typed modal choose; migrate legacy `"when":"enters"` | C6, C7, C8, H2 |
| **E** | 0.8 → **0.9.0** | Mana spend restrictions; CopySpec nested abilities; KeywordAction reduction; Continuous cleanup; remaining empty-filter sources | C5, H3, H4, H5, H6 |
| **F** | 0.9 → **0.9.x / 1.0.0-rc** | Domain taxonomy: mana AST, counter/keyword/type enums or registry IDs; payment/additional/reduction fully typed; ability-word policy | M1–M7 |
| **G** | **1.0.0** | Hard gate: no English-bearing fields in gameplay IR; `Unknown` has no text; schema + corpus audit (`rg` for prose-shaped strings in effect/cost/trigger nodes = 0); document authoring rules | L1–L3 + residual |

### Wave A (detail)

See [source-this-retirement-design](./2026-08-16-source-this-retirement-design.md). Implement first.

### Wave B (sketch) — Cost IR

```text
Cost := Mana(ManaCost)
      | Tap
      | Sacrifice(ObjectFilter)
      | Discard(ObjectFilter)
      | PayLife(Quantity)
      | Exile(...)
      | ...
Combo := All([Cost]) | Or([Cost])   // “,” vs “or”
```

`ActivationCosts` becomes structured `costs: Combo` (plus legacy mana/tap fields folded in). Play-line / UseLine / May pay share the same atoms.

### Wave C (sketch) — May / You do

```text
Effect::May { action: Cost | Effect, ... }
Effect::YouDoFollowup { timing: When | If, effects: [Effect] }
```

Bullseye ETB: `May(Or(Sacrifice(artifact), Discard(nonland)))` + `YouDoFollowup(When, [Damage(..., dealer: Source)])`.  
Same `Or(...)` reused on the activated ability cost.

### Waves D–G

Detailed specs written **at the start of each wave** (same process: inventary → design → plan → implement). This document is the contract that none of C/H/M/L are dropped before 1.0.0.

## Bullseye acceptance (end state vignette)

After A–C (minimum) and fully by 1.0:

- `who` / `dealer` = `Source` (no `source_name`, no empty `Filter`)
- No `may_sacrifice_or_discard`, no `extra: ["Sacrifice…"]`
- One typed `Or(Sacrifice, Discard)` shared by may-action and activation cost
- Emit reconstructs oracle English; closedOk holds

## Non-goals until after 1.0

- Perfect CR coverage of every obscure mechanic (may remain `Unknown` **gap** without English)
- Replacing face name/type line as card identity
- Multilingual emit (English-first emit is fine; IR stays language-neutral)

## Success criteria for 1.0.0

1. Schema + rust IR: no gameplay field typed as free English for costs, triggers, replacements, may-frames, or modal choose
2. Corpus audit script fails CI if prose-shaped strings appear under abilities/effects/costs/triggers
3. Authoring test: construct Bullseye-class cards from typed nodes only
4. MSH closedOk baseline maintained or explicitly ratcheted with emit fixes (never by reintroducing English into IR)
5. `Unknown` nodes carry no oracle text payload

## Implementation order

1. Approve this roadmap + Wave A detail  
2. writing-plans for **Wave A** only; execute  
3. Design+plan Wave B → … → G until 1.0.0  

Do not start B+ until A is merged unless a spike is explicitly scoped.
