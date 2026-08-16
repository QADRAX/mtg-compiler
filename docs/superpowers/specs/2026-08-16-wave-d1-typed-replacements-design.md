# Wave D1 — Typed replacements (C6 / X5 / C8-replacement)

**Date:** 2026-08-16  
**Status:** Approved for planning  
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) **Wave D** split — this slice is **D1** (`irVersion` **0.7.0 → 0.8.0**)  
**Branch:** `wave-d-replacements`  
**Approach:** Migrate-in-place. Replace `ReplacementEffect.when: String` with typed `ReplacementEvent`; add optional typed `choices` for 614.12; keep existing effect payloads (`EntersTapped`, `PutCounters`). No English in the graph.

## Problem

MSH (and IR) still encode replacement timing as a free string:

```json
{ "kind": "replacement_effect", "when": "enters", "effects": [{ "kind": "enters_tapped" }] }
```

That is smell **C6** (`when: String`), conflates replacement (614) with ETB triggers (603), and leaves no typed home for “As … enters, choose …” (**X5** / 614.12). In this corpus the only string value is `"enters"` (lands tap + Cap America shield counter) — **C8**’s legacy `"when": "enters"` on replacements is the same field.

## Goal

- `Ability::ReplacementEffect { when: ReplacementEvent, choices, effects }`
- Dedicated `ReplacementEvent` (not `TriggerPred` / not `Event` reuse as the ability’s `when`)
- Typed `ReplacementChoice` slots for 614.12 (empty in MSH peels)
- Big-bang delete of `when: String`
- IR **0.8.0**; MSH promote + baseline

## Non-goals (D1)

| Item | Owner |
|------|--------|
| Typed `UseLine` (C7) | **D2** |
| Typed modal `choose` (H2) | **D2** |
| Delayed-trigger library beyond Wave C’s `YouDidPrecedingMay` (X3 rest) | **D2** |
| `functionsIn` / `ResolutionKind` on play lines (X1 / X6 start) | **D2** or **E** per roadmap |
| Mana spend restrictions / AddMana strings (C5) | **E** / **F** |
| Bullseye activated empty dealer (H5); M.O.D.O.K. opponents-control static (H6) | **E** |
| Intervening-if on replacements | Later (not D1) |
| Peels for real 614.12 “As … enters, choose …” English | When a fixture exists; shape only in D1 |
| Full CR 614 replaced-event catalog | Grow `ReplacementEvent` as needed; D1 ships `EntersBattlefield` + `Unknown` |

## Wave D split (locked)

| Slice | Scope | IR |
|-------|--------|-----|
| **D1** (this spec) | Typed replacements + migrate string `when` | **0.8.0** |
| **D2** | UseLine, modal choose, delayed library, optional X1/X6 start | **0.8.1** (or next minor as sized) |

## Locked decisions

| Decision | Choice |
|----------|--------|
| Decomposition | **B** — D1 replacements first; D2 rest of Wave D bucket |
| Depth | Typed `ReplacementEvent` **plus** 614.12 `choices` in IR even without MSH peels |
| Predicate type | Dedicated **`ReplacementEvent`** (not reuse `TriggerPred`) |
| Choice slots | `choices: Vec<ReplacementChoice>` on `ReplacementEffect`; not `Modal` |
| Approach | **Migrate-in-place** (no parallel `EntersTappedReplacement` ability kinds) |
| IR bump | D1 → **0.8.0** |

## IR shapes

```text
Ability::ReplacementEffect {
  when: ReplacementEvent,
  choices: Vec<ReplacementChoice>,  // omit/skip when empty
  effects: Vec<Effect>,
}

ReplacementEvent (tag = kind, snake_case):
  EntersBattlefield { who: EventSubject }
  Unknown

ReplacementChoice (tag = kind, snake_case):
  Color
  CreatureType { type_name: String }   // open string until Wave F (M1)
  Unknown
```

### Helpers (compile / tests)

- `ReplacementEffect` constructors or ability helpers that set  
  `when: EntersBattlefield { who: EventSubject::source() }`, `choices: []`, effects as today.
- Prefer `EventSubject` for `who` so replacement subjects stay consistent with trigger subjects (`Source` / filter / ref).

### JSON sketch (post-D1)

```json
{
  "kind": "replacement_effect",
  "when": {
    "kind": "enters_battlefield",
    "who": { "kind": "ref", "object": { "kind": "source" } }
  },
  "effects": [{ "kind": "enters_tapped" }]
}
```

With counters (Cap America): same `when`, `effects: [put_counters …]`.

## Compile

| Peel | Output |
|------|--------|
| `enters_tapped` | `ReplacementEffect { when: EntersBattlefield{Source}, choices: [], effects: [EntersTapped] }` |
| `enters_with_counters` | Same `when` / empty `choices`; `PutCounters` as today |

No string `"enters"` written anywhere. Unrecognized replacement text → `Ability::Unknown` / effect gaps per existing honesty rules (no English payload).

## Emit

| Graph | English |
|-------|---------|
| `EntersBattlefield` + `[EntersTapped]` | Existing “This {noun} enters tapped.” / card-name cascade |
| `EntersBattlefield` + counters | Existing enters-with-counters wording |
| Non-empty `choices` | Emit `None` (honesty) until a real 614.12 peel exists |
| `ReplacementEvent::Unknown` | Emit `None` |

## Tests

1. Serde roundtrip: `EntersBattlefield` + empty choices; `choices: [Color]` shape  
2. Compile unit: enters-tapped / enters-with-counters produce typed `when`  
3. Emit unit: same English as pre-D1 for MSH patterns  
4. `cargo test -p mtg-compiler --lib`  
5. Release build → `promote-set msh` → `check-baseline msh` (closedOk **113** or document drop)

## Acceptance

1. Zero `ReplacementEffect.when: String` in Rust IR, schema, and fixtures  
2. `ReplacementChoice` present in IR; MSH goldens omit empty `choices`  
3. `irVersion` / schema const **0.8.0**  
4. Roadmap: D1 marked shipped; D2 listed as remainder of Wave D  
5. closedOk baseline held or explicitly documented  

## Out of scope reminders

- Do not change Bullseye activated `dealer: Filter {}`  
- Do not migrate `AddMana.spend_only` / mana AST  
- Do not implement modal `choose` or UseLine typing  
- Do not expand `DelayedTrigger` beyond Wave C reflexive case  

## Spec coverage

| Smell / gap | D1 |
|-------------|-----|
| C6 `ReplacementEffect.when: String` | Yes |
| X5 614.12 choice slots (shape) | Yes (peels deferred) |
| C8 legacy `"when":"enters"` on replacements | Yes (same field) |
| C7 / H2 / X3 rest / X1 / X6 | No → D2 |
| C5 AddMana strings | No → E/F |
