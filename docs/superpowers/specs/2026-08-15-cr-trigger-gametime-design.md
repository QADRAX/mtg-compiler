# CR-aligned GameTime + TriggerPred — design

**Date:** 2026-08-15  
**Status:** Approved (chat §1–§4; plan confirmed)  
**IR version:** `0.3.0` (breaking)  
**Approach:** Shared `Instant`/`Span` clock + compositional `TriggerPred`  
**Companion:**
- [Typed-only GameLine](./2026-08-15-typed-only-gameline-design.md) — no English on the graph; `Unknown` units
- [Shared operand tagging](./2026-08-14-shared-operand-tagging-design.md) — superseded on `TriggerEvent` string bag
- [CR mapping](./2026-08-14-cr-mapping.md) — 500 turn structure, 603 triggers, 611 durations

## Problem

`TriggerEvent` is a bag (`event: String` + ad-hoc `player` / `filter` / `target_filter` / `counter`). Compile and decompile grow by concatenating slug matches (`etb_named`, `plan_counter_N`, `draw_second_card`, …). That does not scale to all of Magic and cannot support card creation of arbitrary legal triggers.

`Duration` only covers UEOT / until-your-next-turn / as-long-as. Delayed triggers and rich “until end of combat / for 2 turns / until your next upkeep” need a shared game-time vocabulary, not a `delayed: bool`.

## Goals

- One **GameTime** model shared by triggers, durations, and future embedded “at …” moments.
- **TriggerPred** aligned with CR 603: timing × compositional event expression × typed subjects.
- Closed **atomic** event catalog for wave 1 core; `EventExpr::Unknown` / `Instant::Unknown` / `Span::Unknown` for the rest.
- Typed-only: no recoverable English on trigger/time nodes; leftovers from any `Unknown` in the tree.
- Serve **compile**, **decompile**, and **card creation** with the same types.

## Non-goals (this wave)

- Effect → delayed-trigger linking (603.7 nesting)
- Exhaustive atom catalog for every Magic trigger wording
- Stack / priority simulation
- Full CR legality checker for compositions
- Runtime layer engine (613)

## Locked decisions

| Decision | Choice |
|----------|--------|
| Event catalog | Closed atoms + composition (`Or` / `And`) |
| Pred shape | `TriggerPred { timing, event }` |
| Wave 1 atoms | Core set + `Unknown` |
| Delayed | Same pred watching a future `Instant`; no `delayed: bool`; link later |
| Partial typing | Keep `TriggeredAbility` with `EventExpr::Unknown` inside; `Ability::Unknown` only if not a trigger |
| GameTime | Shared across the whole model |
| Clock shape | `Instant` + `Span` |
| Duration | Rewritten as `Span` |
| IR version | `0.3.0` |

## §1 GameTime

```text
TurnWhose   = You | Active | Opponent | EachPlayer | …
TurnWhich   = This | Next | Nth { n } | Last

StepOrPhase = Untap | Upkeep | Draw
            | PreCombatMain | BeginCombat | DeclareAttackers
            | DeclareBlockers | CombatDamage | EndCombat
            | PostCombatMain | EndStep | Cleanup
            | Turn | Combat | Unknown

Instant = BeginningOf { step, whose, which }
        | EndOf       { step, whose, which }
        | Unknown

Span    = Until { at: Instant }
        | UntilEndOf { step, whose, which }
        | ForTurns { n, whose }
        | AsLongAs { condition }
        | Unknown
```

| Consumer | Type | Example |
|----------|------|---------|
| Trigger “At …” | `Instant` via `Event::BeginningOf` | beginning of combat on your turn |
| Delayed 603.7 | same `Instant` | beginning of the next end step |
| Former `Duration` | `Span` | until end of turn; for 2 turns; until your next upkeep |

No lexical slugs (`your_end_step`). Wording is decompile-only.

## §2 TriggerPred

```text
TriggerPred { timing: When | Whenever | At, event: EventExpr }

EventExpr = Atom(Event) | Or(Vec<EventExpr>) | And(Vec<EventExpr>) | Unknown

Event (wave 1) =
  Enters { who } | Leaves { who, zone_to? } | Dies { who }
  | Attacks { who, alone, defending? }
  | Casts { who, spell, targets? }
  | Draws { who, ordinal? }
  | DealsDamage { who, combat, to? } | IsDealtDamage { who }
  | BecomesTapped { who, reason? } | BecomesTarget { who, of? }
  | PutCounter { counter, on, who? }
  | BeginningOf { at: Instant } | EndOf { at: Instant }
  | Unknown
```

Subjects reuse `ObjectRef` / `ObjectFilter` / player subjects. Intervening-if (`condition`) and `restrictions` stay on `TriggeredAbility`.

## §3 Integration

- `TriggeredAbility.when`: `Option<TriggerEvent>` → `Option<TriggerPred>`
- Delete `TriggerEvent` and string helpers
- `Duration` → `Span`; remove boolean `until_end_of_turn` flags where `Span` applies
- Compile patterns build `TriggerPred`; unknown chunks → `EventExpr::Unknown` + diagnostic
- Decompile emits from structure only; retire slug `match` in trigger wording
- Any `Unknown` in time/event tree ⇒ leftover / not `honestOk`
- Goldens rewritten to `0.3.0` shape; non-closing cards demoted

## §4 Testing

| Layer | What |
|-------|------|
| Unit IR | serde Instant/Span/TriggerPred for core shapes |
| Compile | migrated patterns; unknown → EventExpr::Unknown |
| Decompile | structured emit; Unknown → no wording |
| Honesty | Unknown in tree ⇒ not honest |
| Goldens | structural survivors only |

## Success criteria

- [x] No `TriggerEvent` string bag in IR
- [x] Shared `Instant`/`Span` used by triggers and durations
- [x] Compositional `Or`/`And` on `EventExpr`
- [x] Card creation can build preds without slugs
- [x] `cargo test -p mtg-compiler` green; baseline pinned

## Implementation order

See [CR trigger GameTime plan](../plans/2026-08-15-cr-trigger-gametime.md).
