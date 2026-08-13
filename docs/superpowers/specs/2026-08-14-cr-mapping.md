# Comprehensive Rules → Game Line mapping

**Date:** 2026-08-14  
**Status:** Approved design (task 1); CR gap review added  
**Companion:** [GameLine tree design](./2026-08-14-gameline-tree-design.md) (logical tree + class diagram).  
**CR reference:** Magic Comprehensive Rules (keep catalogs in sync when CR revisions publish)

## Card identity & types

| CR | IR |
|---|---|
| 205 Type line | `state.supertypes`, `state.types`, `state.subtypes` |
| 202 Mana cost / CMC | play line `cost`; state/oracle fields on `CardOracle` |
| 300+ card types | Default `playLines` (land → `play_land`; else usually `cast`) |
| 305.9 Land + other type | Play as land only; never `cast` as spell |
| 306 Planeswalker | `as_permanent` + loyalty; loyalty abilities = activated + `loyalty` |
| 310 Battle | `as_permanent` + `defense` |

## Playing and casting

| CR | IR |
|---|---|
| 601 Casting spells | `playLines.kind = cast` (etc.) |
| 601.1a / 701.18b Play a card | Effect `allow_play` |
| 305.1 Play a land | `playLines.kind = play_land`; `costs.payment.mode = land_play` |
| 116 Special actions | Land play; some `useLines` (suspend/foretell exile) |

## Costs (118 / 202 / 601) — formal

See IR design **Cost model** and [`schema/costs.schema.json`](../../../schema/costs.schema.json).

| CR | IR |
|---|---|
| 202 Mana cost | `costs.manaCost` (characteristic) |
| 202.3 Mana value | `costs.manaValue` |
| 118.8 Additional cost | `costs.additional[]` (`optional` when applicable). Does **not** change mana cost |
| 118.9 Alternative cost | `costs.payment.mode = alternative` + `payment.alternative`. **Only one** per cast. Does **not** change mana cost |
| 118.7 Cost reduction | `costs.reductions[]` (declared); not a full 118.7 solver |
| 107.3 X | `costs.x` |
| Convoke/Delve/Affinity/Improvise | `costs.paymentMethods[]` — methods to pay mana portion, **not** alternative costs |
| 601.2b Announce | Modes, alt cost choice, additional optional costs, X — slots on the play line; not simulated |
| Prototype / Adventure mana | `cast_as` + `payment.mode = characteristics`; line `manaCost` **is** that spell’s mana cost |
| Activated / loyalty costs | `ActivationCost.components[]` on the ability |

**Validate:** `cast_alt` ⇒ `payment.mode === alternative`; `cast_as` ⇒ `characteristics`; never both a second alternative and a conflicting `mana` payment on the same line.

## Abilities (113)

| CR | IR `kind` |
|---|---|
| 113.3a Spell ability | `spell_ability` |
| 113.3b Activated | `activated_ability` |
| 113.3c Triggered | `triggered_ability` |
| 113.3d Static | `static_ability` |
| 113.2c Paragraph ≈ ability | Sibling order in `abilities[]` |
| 605 Mana ability | `activated_ability` **or** `triggered_ability` + `mana: true` (113.4; no stack) |
| 606 Loyalty ability | `activated_ability` + `loyalty: true` |
| 604.3 CDA | `static_ability` + `cda: true` (optional flag) |
| 113.6 Zones of function | `functionsIn: Zone[]` on ability / play-line permission |
| 607 Linked abilities | `linkGroup` / `linkedTo` between abilities/effects |

## Keywords (702)

`keyword_ability` is sugar. Catalog [`catalogs/keywords-702.json`](../../../catalogs/keywords-702.json) maps keyword → underlying CR category (static / activated / triggered) and notes.

Examples:

| Keyword | Desugars to |
|---|---|
| first strike, flying, lifelink, reach, trample, hexproof | static |
| equip | activated |
| cycling | activated (hand) → often `useLines` |
| power-up (702.193) | activated + once + ETB-turn cost reduction |

## Effects (609–616)

| CR | IR |
|---|---|
| 610 One-shot | Effect nodes under abilities |
| 611 Continuous | Continuous effects; `duration` when applicable |
| 613 Layers | Field `layer` on characteristic-changing continuous effects |
| 614 Replacement | `replacement_effect` (`replaces` + instead/effects) |
| 614.12 Enters-the-battlefield modifiers | e.g. enters-with-counters (not “when ETB” trigger wording) |
| 615 Prevention | `prevention_effect` |
| 616 Interaction | Out of single-card tree |

### Layer cheat sheet (613)

| Layer | Typical effect kinds |
|---|---|
| 1 | copy / becomes-copy |
| 2 | change_control |
| 3 | text_change |
| 4 | set/add/lose types |
| 5 | set/add colors |
| 6 | grant/lose abilities & keywords |
| 7 | set_pt / pump / P/T from counters |

## Counters (122)

| CR | IR notes |
|---|---|
| 122.1c Shield counters | Reminder/rules of the **counter**; card text “enters with shield counter” → replacement + optional reminder |
| Loyalty / defense printed | State fields; enter with N counters via rules |

## Double-faced & related (711/712, layouts)

| Family | Play lines | Transform nest |
|---|---|---|
| Transforming DFC | Front only (default) | `transform_permanent` |
| Modal DFC | Either face (cast or play land) | No |
| Transforming MDFC | Either face + transform | Yes |
| Adventure (715) | Creature cast + adventure cast | No (`cast_as`, not alt-cost) |
| Split (709) | Per half (+ fuse if any) | No (`cast_as`) |
| Prototype (718) | Normal cast + prototyped cast | No (`cast_as`, **not** `cast_alt`) |
| Flip (710) | Front cast; flip nests | `flip_permanent` |
| Leveler (711) | Default cast | `level_up` striations |
| Class (716) | Default cast | `class_level` |
| Case (719) | Default cast | case to-solve / solved |
| Omen (720) / Station (721) / Preparation (722) | per CR layout | catalog; `raw_play` until templated |
| Attraction (717) | usually not hand-cast the same way | special (Un- / supplemental) |

## Sagas (714)

| CR | IR |
|---|---|
| 714.2 Chapter symbol | `saga_chapter` (triggered sugar) |
| 714.3a Enters with lore | Intrinsic `replacement_effect` |
| 714.3c Lore after draw step | Turn-based; document as saga intrinsic (not a play line) |
| 714.4 Sacrifice after final chapter | SBA; metadata on saga permanent |

## Linked / modal spell patterns

| Pattern | IR |
|---|---|
| Choose one / both / N (700.2) | `mode_choice` |
| Spree / pawprint modes (700.2i) | `mode_choice` + per-mode costs in `additionalCosts` / mode cost |
| Kicker / teamwork / entwine / bargain | `additionalCosts` + optional `upgrade` on modes |
| Fight / damage / put counter modes | Typed effects inside `modes[]` |

## CR gap review (2026-08-14)

Cross-check of this mapping + IR design against Comprehensive Rules. **Must represent in IR**; templates may lag.

### High — missing or under-specified mappings

| CR area | Gap | IR direction |
|---|---|---|
| **107.12 / 118 Costs** | Formalized — see Costs section + `costs.schema.json` | `costs.*` on play lines / activations |
| **113.2b** | Additional/alternative cost **is an ability** of the card | Often surfaces as play-line fields *and/or* static ability granting the cast permission |
| **113.6** | Zone of function (GY flashback, hand cycling, stack “can’t be countered”) | `functionsIn: Zone[]` on abilities / play lines |
| **115 Targets** | “any target”, multi-target, distribute/divide, modal targeting | Expand target templates; `distribution` effect flag |
| **601.2** announce order | Modes, alt costs, targets, divisions chosen while casting | Not simulated; play line must still *declare* which slots exist |
| **607 Linked abilities** | Exile/cast pairs, note values, “the exiled card” | `linkedTo: abilityPath` / link group id |
| **701 Keyword actions** | Distinct from 702 keyword abilities (scry, mill, fight, cast, activate, …) | Prefer `Effect.kind` = keyword action name |
| **708 Face-down** | Morph/disguise/manifest/cloak characteristics while FD | `cast_alt` face-down + `turn_face_up` ability; status ≠ characteristic |
| **111.10 Predefined tokens** | Treasure/Food/Clue/Blood/… have fixed abilities | `tokenBlueprint.predefined: treasure` expands via catalog |
| **111.13** | Copy of permanent spell → token; not “created” | Flag `becameTokenFromSpellCopy` on blueprint when relevant |
| **202 / 208** | `*`, `X`, `1+*`, hybrid/phyrexian/snow in costs | Keep string mana; P/T as string; CDA for `*/*` |
| **303.4 / Vehicles** | Crew as keyword activated | `keyword_ability`/`activated` crew N |
| **307 Auras** | Enchant quality; illegal attach SBA | `enchant` filter on Aura; attach on resolve |
| **309 Kindred** | Tribal renamed; subtype on noncreature | `types` may include kindred |
| **400 Zones** | Command (emblems, attractions, dungeons), exile face-down | `from` / `functionsIn` include `command`, `exile` |
| **603.7 Delayed triggers** | “At the beginning of the next end step…” | `triggered_ability` + `delayed: true` under creating effect |
| **614.1c–d / “as … enters”** | Choose color/creature type as enters | `replacement_effect` with `choice` slots |
| **700.4–16** | dies, devotion, historic, party, modified, crime, expend, worthy… | Conditions/triggers vocabulary catalog |
| **704** | Legendary rule, toughness 0, etc. | Out of tree *simulation*; may tag intrinsic (“legend”) only |
| **717–722** | Attraction, Omen, Station, Preparation | Layout catalog stubs; `raw_*` until designed |

### Medium — consistency bugs found in our docs

| Issue | Fix |
|---|---|
| Prototype mapped as `cast_alt` here but `cast_as` in IR design | **Use `cast_as`** (CR: not an alternative cost) |
| Bestow listed under both `cast_alt` and `cast_as` in IR inventory | Prefer **`cast_as`** (creature→Aura characteristics) + enchant |
| Mutate listed under `cast_alt` | Prefer **`cast_as`** / special resolve (`mutate_onto`) — not classic alt-cost |
| Root shape still says only `cast \| play_land \| cast_alt` | Align root with `cast_as`, `cast_face`, `raw_play` |
| Layer 7 “P/T from counters” | Counters themselves aren’t layer 7 effects; *effects that set P/T from counters* / continuous P/T mods are; don’t mis-label put_counter |
| Mana abilities | Also **triggered** mana abilities (113.4) — flag on triggered too |
| `cast_face` vs play lines with `face:` | May be redundant; pick one canonical form in schema |

### Low / explicit non-goals (keep out)

| CR | Why out of single-card IR |
|---|---|
| 101–104 game concepts / winning | Match rules |
| 405 stack / 116 priority between players | Match |
| 508–510 combat detail | Match; attack triggers still labeled on card |
| 616 multi-object replacement order | Match |
| 800+ multiplayer variants | Optional later |

### Catalog debts

- Expand `keywords-702.json` toward full 702 index (or generate from CR dump).
- Add `keyword-actions-701.json` for Effect.kind vocabulary.
- Add `predefined-tokens.json` (111.10).
- Add `layouts.json` entries for omen/station/preparation/room/case/class.
- Add `conditions-700.json` for crime/party/modified/historic/…

## Explicit non-goals

608 full resolution engine, 704 SBA simulation across objects, 707 copy loops as a solver, combat step machinery, 616 ordering across multiple objects—label intrinsic card gameplay only.
