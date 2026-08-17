# Wave E12 residual — E3b park closure (IR 0.12.1)

**Date:** 2026-08-18  
**Status:** Shipped (**0.12.1**, closedOk **137**)  
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) — **residual 0.12.x** before **0.13 F**  
**Predecessor:** [2026-08-17-wave-e3b-ir-unlocks-design.md](./2026-08-17-wave-e3b-ir-unlocks-design.md) (shipped **0.12.0**, closedOk **134**)  
**Branch:** `wave-e12-residual` (from `wave-e3b` tip)  
**Approach:** **A** — finish E3b park list with minimal new nodes; TDD per CP; promote at exit only.

## Problem

E3b shipped **0.12.0** with honest **closedOk 134 / 281 (47.7%)**. Several **named park items** from 0.11/E3b were re-parked with explicit remaining holes:

| E3b park item | Shipped in 0.12.0 | Still open |
|---------------|-------------------|------------|
| Ability-cost reduction | Not started | Raft Security Officer; Hulk, Gamma Goliath static |
| Draw for each + optional chain | `DrawCards.who` ✅; `quantity` field exists | Armor Wars I (`draw for each artifact` + If you do) |
| Replacement counters | D1 ETB replacements only | Doc Samson (`If you would put… instead`) |
| GreatestAmong + saga | IR ✅; peel partial | Armor Wars III (`target opponent`); no local fixture |
| Doc Samson Add X | ✅ mana ability | Full card blocked on replacement |

Quality gate unchanged. Prefer open + diagnostic over smuggled English.

## Goal

IR **0.12.1** such that:

1. Minimal nodes close the **five anchor cards** (or document honest partial + named hole).
2. Δ closedOk measured after each CP; **promote + IR bump only at exit**.
3. Park list entries from E3b either **close** or **re-park with CR-shaped reason** for 0.13 F.

**Non-goal:** 230–260 closedOk band (roadmap ceiling, not gate).  
**Non-goal:** 0.13 domain registries (M1–M7), ability-word policy (M7), full `gap.other` catalog.

## Locked decisions

| Decision | Choice |
|----------|--------|
| IR exit version | **0.12.1** (minor inside 0.12 ladder; 0.13 remains F) |
| Activation cost reduction | New `Effect::AbilitiesCostLess` for **static** reductions; `ActivatedAbility.activate_reduction: Option<CostReduction>` for **this ability** (Raft) — reuse existing `CostReduction` + `Condition` |
| Do not overload `SpellsCostLess` | Cast-only stays separate; activation uses `AbilitiesCostLess` or per-ability reduction |
| Draw for each | Use existing `DrawCards { quantity: Some(ForEach { count: Objects { filter } }) }` — **peel only**, no new quantity kind |
| Armor Wars I May chain | Compose `Effect::May` + existing `Conditional { DidPrecedingMay }` — no new May variant unless peel fails |
| Replacement counters | Extend `ReplacementEvent::WouldPutCounters { on: ObjectFilter }` + effect `ModifyPutCounters { bonus_per_kind: i64 }` (614.1c-style) |
| Saga chapters | Keep `Ability::SagaChapter`; fix **parse + emit** inside chapters; add `armor-wars` fixture |
| Power-up body (Hulk activated) | **Out of CP1 scope** unless static + reduction CP closes static half only; full Hulk needs power_up peel (tag exists) — CP1 targets static line only |
| Rhythm | CP0 pointer → CP1–CP4 → exit **0.12.1** + promote |

## IR shapes (minimal)

### CP1 — Ability activation cost reduction

```rust
// Static: "Power-up abilities of other creatures you control cost {3} less to activate."
Effect::AbilitiesCostLess {
    amount: String,
    sources: ObjectFilter,           // creatures you control
    ability_tags: Vec<String>,       // ["power_up"]; empty = all activated on sources
    other: bool,                     // true when "other creatures" (exclude self)
}

// Activated: "This ability costs {1} less to activate if it targets …"
ActivatedAbility {
    // … existing fields …
    activate_reduction: Option<CostReduction>,  // reuse costs.rs
}
```

Emit static: `{tags} abilities of {sources} cost {amount} less to activate.`  
Emit activated suffix: ` This ability costs {amount} less to activate if {condition}.`

### CP2 — Draw for each + If you do

```rust
DrawCards {
    amount: 1,
    quantity: Some(Quantity::ForEach {
        count: Count::Objects { filter: /* artifacts you control */ },
    }),
    who: None,
}
// followed by Conditional { DidPrecedingMay, effects: [ DrawCards { who: EachOpponent, amount: 1 } ] }
```

### CP3 — Replacement put counters

```rust
ReplacementEvent::WouldPutCounters { on: ObjectFilter }

Effect::ModifyPutCounters {
    bonus_per_kind: i64,   // Doc Samson: 1 → "plus one of each of those kinds"
}
```

`ReplacementEffect { when: WouldPutCounters, effects: [ModifyPutCounters { bonus_per_kind: 1 }], choices: [] }`

### CP4 — Saga / damage peel

- Parse + emit: `deals X damage to target opponent, where X is the greatest …` (reuse `XDef::GreatestAmong`, `Recipient::TargetOpponent` / damage recipients).
- Fixture: `fixtures/cards/sets/msh/armor-wars/` (oracle from cache).
- Chapter II already types as `SpellsCostLess`; I + III must emit via `SagaChapter`.

## Checkpoint plan

| CP | Unlock | Anchor cards | Done when |
|----|--------|--------------|-----------|
| **CP0** | Corpus on **0.12.0** tip | — | Pointer report + queue |
| **CP1** | `AbilitiesCostLess` + `activate_reduction` | Raft Security Officer; Hulk static (not full card) | Peels + Δ |
| **CP2** | `DrawCards` ForEach + May/If-you-do | Armor Wars I (chapter) | Peels + Δ |
| **CP3** | `WouldPutCounters` replacement | Doc Samson (full card) | Peels + Δ |
| **CP4** | Saga opponent X damage + fixture | Armor Wars (full saga if all chapters) | Peels + Δ |
| **Exit** | **0.12.1** + promote | — | Lib green; pin = Actual |

## Anchor expectations (honest)

| Card | CP | Expected exit |
|------|-----|----------------|
| Raft Security Officer | CP1 | **closedOk** |
| Hulk, Gamma Goliath | CP1 | Static **typed**; card may stay open on power-up body until later peel |
| Armor Wars I | CP2 | Chapter typed + emits; saga may need CP4 for III |
| Doc Samson | CP3 | **closedOk** (replacement + mana) |
| Armor Wars (full) | CP2+CP4 | **closedOk** if I–III all emit |

Political Triumph already **closedOk** at 0.12.0 — not in scope.

## Quality gate

- No English on `Unknown` / smuggled strings in IR.
- No fake modal.
- `can_emit_ability` failure → diagnostic, not silent drop of saga chapter.

## Success criteria

1. CP0–CP4 executed with documented Δ closedOk.  
2. IR **0.12.1** shipped; baseline pin = live Actual.  
3. E3b re-park items above closed or re-parked with named hole.  
4. Full lib + golden harness green at exit.

## Out of wave (explicit park to 0.13 F / catalog)

- Hulk power-up activated body + ETB discount reminder (M7 / power_up catalog)
- Kang extra turn; Thanos odd/even; remove-counter; modal double P/T
- Bulk `gap.other` untyped effect (~52 snippets)
- Schema hard gate (G audit at 1.0.0)
