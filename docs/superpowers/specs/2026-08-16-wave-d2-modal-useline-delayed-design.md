# Wave D2 — Modal / UseLine / Delayed end-step / ResolutionKind (play lines)

**Date:** 2026-08-16  
**Status:** Shipped (`irVersion` **0.8.1**)  
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) **Wave D2** (`irVersion` **0.8.0 → 0.8.1**)  
**Branch:** `wave-d-replacements` (continues after D1; merge to `main` after D2)  
**Approach:** Single IR bump with four parallel migrations: typed modal choose (H2), typed UseLine (C7), compositional delayed next-end-step (X3), `ResolutionKind` on play lines (X6 start). No English in the graph.

## Problem

After D1, Wave D remainder still carries string / flag smells:

| Smell | Current | Target |
|-------|---------|--------|
| **H2** | `Modal.choose: String` (`one`, `one_or_both_if_teamwork`, …) | Typed choose quantifier + optional gate |
| **C7** | `UseLine` `mechanism` / `cost` / `from` as `String` | `UseMechanism` + `CostCombo` + `Zone` |
| **X3** | `ReturnToBattlefield.at_next_end_step: bool` | `DelayedTrigger` + `TriggerPred::at(Instant::next_end_step())` |
| **X6** | No stack-participation tag on play lines | `ResolutionKind` on `PlayLine` (land = SpecialAction) |

Corpus anchors: MSH modals (Hawkeye, Vision, Widow's Bite, …); Think Twice flashback; Wiccan / S.H.I.E.L.D. Flying Car (`atNextEndStep: true`).

## Goal

IR **0.8.1** such that:

1. `Modal.choose` is a structured `ModalChoose { count, gate }`
2. `UseLine` has no free strings for mechanism/cost/from
3. `at_next_end_step` is deleted; end-step return is `DelayedTrigger`
4. Every `PlayLine` carries (or defaults) `ResolutionKind`
5. MSH promote + **full fixture `irVersion` bump** (D1 lesson) + baseline

## Non-goals

| Item | Owner |
|------|--------|
| Mana spend / `AddMana` strings (C5) | **E** / **F** |
| `ResolutionKind` on abilities (mana vs UsesStack) | **E** |
| `functionsIn` / zones on abilities (X1) | **E** (default) |
| Full delayed-trigger catalog beyond next end step | Later growth |
| 614.12 replacement peels | When fixtures exist (shape in D1) |
| Bullseye activated empty dealer (H5); M.O.D.O.K. static (H6) | **E** |

## Locked decisions

| Decision | Choice |
|----------|--------|
| Packaging | Single D2 spec/plan → **0.8.1** (not further D2a/b splits) |
| Depth | H2 + C7 + delayed next-end-step peels/IR + X6 on **play lines only** |
| Modal shape | Compositional `{ count: ChooseCount, gate: Option<ChooseGate> }` |
| UseLine shape | `mechanism: UseMechanism` + `cost: CostCombo` + `from: Zone` |
| End-step delayed | Migrate bool → `DelayedTrigger`; **delete** `at_next_end_step` |
| Approach | Parallel tracks, one bump |

## IR shapes

### Modal choose (H2)

```text
struct Modal {
  choose: ModalChoose,
  modes: Vec<Mode>,
}

struct ModalChoose {
  count: ChooseCount,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  gate: Option<ChooseGate>,
}

ChooseCount: One | Two | OneOrBoth | UpToThatMany | UpToX | Unknown
ChooseGate:  IfTeamwork | NotChosenThisTurn | Unknown
```

String → typed map (compile):

| Legacy string | count | gate |
|---------------|-------|------|
| `one` | One | — |
| `two` | Two | — |
| `one_or_both` | OneOrBoth | — |
| `one_or_both_if_teamwork` | OneOrBoth | IfTeamwork |
| `up_to_that_many` | UpToThatMany | — |
| `up_to_x` | UpToX | — |
| `one_not_chosen_this_turn` | One | NotChosenThisTurn |

### UseLine (C7)

```text
UseLine::CastAlt { mechanism: UseMechanism, cost: CostCombo, from: Zone }
UseLine::ActivateInHand { mechanism, cost, from }

UseMechanism: Flashback | BasicLandcycling | Unknown
```

Helpers: `UseLine::flashback(CostCombo)` → CastAlt + Flashback + Graveyard;  
`UseLine::basic_landcycling(CostCombo)` → ActivateInHand + BasicLandcycling + Hand.

### Delayed next end step (X3)

Delete `ReturnToBattlefield.at_next_end_step`.

```text
Effect::Exile { … }
Effect::DelayedTrigger {
  when: TriggerPred::at(Instant::next_end_step()),  // existing helper
  effects: [ReturnToBattlefield { what, tapped }],
}
```

Reuse existing `Instant::next_end_step()`, `Event::BeginningOf`, `TriggerPred::at`.

### ResolutionKind on play lines (X6 start)

```text
enum ResolutionKind {
  UsesStack,
  ManaAbility,
  SpecialAction,
  StaticContinuous,
}

PlayLine::Cast { …, resolution: ResolutionKind }      // default UsesStack
PlayLine::PlayLand { …, resolution: ResolutionKind }  // default SpecialAction
```

Serde: default + `skip_serializing_if` matching the kind's default so goldens stay quiet unless non-default.

## Compile

| Peel / site | Change |
|-------------|--------|
| `modal_teamwork::choose_kind` | Build `ModalChoose` instead of `String` |
| `flashback` / landcycling use peels | `CostCombo::mana(…)`, typed mechanism + `Zone` |
| Exile+return effect text | If “at the beginning of the next end step” → DelayedTrigger split; never set a bool |
| Play line constructors | Set `resolution` defaults |

## Emit

| Graph | English |
|-------|---------|
| `ModalChoose` | Existing choose phrases (teamwork sentence, “Choose one —”, “up to that many”, …) |
| Flashback / landcycling UseLine | Existing keyword cost lines from typed fields |
| Exile + DelayedTrigger(next end step) + Return | Single joined sentence ending with “at the beginning of the next end step.” |
| PlayLine resolution | No English (metadata only) |

Honesty: `ChooseCount::Unknown` / `UseMechanism::Unknown` / `Replacement`-style gaps → emit `None` where wording cannot be reconstructed.

## Tests

1. Serde roundtrips for `ModalChoose`, typed `UseLine`, DelayedTrigger end-step adjacency, `ResolutionKind` defaults  
2. Compile units: modal strings map; flashback cost; exile+return → DelayedTrigger  
3. Emit units: teamwork choose; flashback; joined end-step return  
4. Full lib suite  
5. Release build → `promote-set msh` → `check-baseline msh`  
6. **Bump every** `fixtures/cards/**/game-line.json` `irVersion` to `0.8.1` (not only honest MSH)

## Acceptance

1. Zero `Modal.choose` string; zero UseLine string mechanism/cost/from; zero `atNextEndStep` / `at_next_end_step`  
2. Play lines have typed `resolution` (explicit or defaulted)  
3. `irVersion` / schema **0.8.1** on **all** fixtures  
4. closedOk **113** or documented drop  
5. Roadmap marks D2 shipped; Wave D bucket closed for C7/H2/X3-next-end-step/X6-play  

## Out of scope reminders

- Do not change Bullseye activated `dealer: Filter {}`  
- Do not migrate `AddMana.spend_only` / mana AST  
- Do not put `ResolutionKind` on abilities yet  
- Do not invent 614.12 peels  

## Spec coverage

| Smell / gap | D2 |
|-------------|-----|
| H2 modal choose string | Yes |
| C7 UseLine strings | Yes |
| X3 delayed next end step (bool → DelayedTrigger) | Yes |
| X6 ResolutionKind on play lines | Yes |
| X3 full delayed library | Partial (next end step only) |
| X1 functionsIn | No → E |
| X6 on abilities | No → E |
| C5 AddMana | No → E/F |
