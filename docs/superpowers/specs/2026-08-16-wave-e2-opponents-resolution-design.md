# Wave E2 — Opponents control (H6) + ResolutionKind on abilities (X6)

**Date:** 2026-08-16  
**Status:** Shipped  
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) **Wave E** split — this slice is **E2** (`irVersion` **0.9.0 → 0.9.1**)  
**Branch:** `wave-e2`  
**Approach:** Parallel H6 + X6-on-abilities in one bump. New `ControllerRef::Opponents` for `"your opponents control"`. Reuse `ResolutionKind` on ability kinds with defaults + CR 605 mana heuristic. No English in those graph fields.

## Problem

After Wave E1, two Wave E leftovers remain high-value in MSH:

| Smell | Current | Target |
|-------|---------|--------|
| **H6** | M.O.D.O.K. static `Creatures your opponents control get -1/-1` → empty NP filter → honesty → `Unknown` | Typed static `ModifyPt` with real controller filter |
| **X6** | `ResolutionKind` only on play lines (D2) | Same tag on abilities (mana vs UsesStack vs StaticContinuous) |

**Root cause (H6):** `static_generic` already peels `"creatures your opponents control get "`, but NP has `you control` / `an opponent controls` / `each opponent controls` only — not plural `"your opponents control"`.

## Goal

IR **0.9.1** such that:

1. `ControllerRef::Opponents` parses and emits `"your opponents control"`
2. M.O.D.O.K. “Designed Only for Killing” is a typed `StaticAbility` (not Unknown for that paragraph)
3. Relevant ability kinds carry `resolution: ResolutionKind` with quiet serde defaults; mana abilities tagged via 605 heuristic
4. MSH promote + **full fixture `irVersion` bump** + baseline
5. closedOk **≥ 113** (expect +1 if M.O.D.O.K. closes) or documented drop

## Non-goals (E2)

| Item | Owner |
|------|--------|
| H3 CopySpec nested abilities | **E3+** |
| H4 KeywordAction reduction | **E3+** |
| X1 `functionsIn` on abilities | **E3+** |
| X2 link groups (607); X4 prevention (615) | **E3+** |
| Mana AST / domain enums (M4+) | **F** |
| Broader empty-filter cleanup (PutCounters hosts, grant bodies, …) | Later |
| Ability-word pollution into keywords | Later |
| Full continuous-layer IR (611/613 catalog) | Later growth beyond M.O.D.O.K. NP |

## Wave E split (locked)

| Slice | Scope | IR |
|-------|--------|-----|
| **E1** | C5 SpendRestriction + H5 empty dealers | **0.9.0** ✅ |
| **E2** (this spec) | H6 opponents-control + X6 on abilities | **0.9.1** |
| **E3+** | H3, H4, X1, X2, X4 | **0.9.2+** |

## Locked decisions

| Decision | Choice |
|----------|--------|
| Packaging | Bundle H6 + ability ResolutionKind in one bump |
| Approach | Parallel tracks → **0.9.1** |
| X6 depth | Defaults + **605 heuristic** for ManaAbility (not optional-only; not naive AddMana-only without cost shape) |
| H6 controller | New `ControllerRef::Opponents` (not reuse/repurpose `EachOpponent`) |

## IR shapes

### ControllerRef::Opponents (H6)

```text
enum ControllerRef {
  You,
  Opponent,          // "an opponent controls"
  EachOpponent,      // "each opponent controls"
  Opponents,         // NEW — "your opponents control"
  DefendingPlayer,
}
```

NP:

- Parse suffix `" your opponents control"` → `MatchContext.controller = Some(Opponents)`
- Emit `Opponents` → `"your opponents control"`

Corpus: M.O.D.O.K. static → `Effect::ModifyPt` with `to: Filter` whose characteristics are creature and controller is Opponents.

### ResolutionKind on abilities (X6)

Reuse existing `ResolutionKind` (`UsesStack` | `ManaAbility` | `SpecialAction` | `StaticContinuous`). No new variants.

Add `resolution` field to:

| Ability kind | Default | Non-default |
|--------------|---------|-------------|
| `ActivatedAbility` | UsesStack | **ManaAbility** when 605 heuristic matches |
| `StaticAbility` | StaticContinuous | — |
| `TriggeredAbility` | UsesStack | — |
| `SpellAbility` | UsesStack | — |
| `ReplacementEffect` | StaticContinuous | — |
| `KeywordAbility` / `KeywordAbilities` / `SagaChapter` / `Unknown` | **omit** (no field) | — |

**605 heuristic (activated → ManaAbility):**

1. Every effect is `AddMana { … }` (one or more)
2. Those effects carry no targets / no non-mana side effects in the typed graph
3. Costs match the existing mana-ability cost shape (mana and/or `{T}` only — same gate as `mana_ability` peel)

Serde: default + `skip_serializing_if` matching the kind’s default (play-line pattern). Goldens stay quiet for UsesStack / StaticContinuous; mana abilities serialize `"resolution": "mana_ability"`.

## Compile

| Peel / site | Change |
|-------------|--------|
| `np/parse.rs` | Opponents suffix |
| `np/emit.rs` | Opponents phrase |
| `static_generic` | Existing opponents-control PT peel becomes honest once NP works |
| Ability constructors / peels | Set `resolution` defaults; shared helper for 605 on activated peels (`mana_ability`, `activated_generic` when AddMana-only) |
| Schema + package version | **0.9.1** |

## Emit

| Graph | English |
|-------|---------|
| Filter with `Opponents` | `… your opponents control` |
| M.O.D.O.K. static | Ability word + `Creatures your opponents control get -1/-1.` |
| Ability `resolution` | No English (metadata only) |

## Tests

1. NP parse/emit: `creatures your opponents control`  
2. Compile: M.O.D.O.K. static → `StaticAbility` + `ModifyPt`, not Unknown  
3. Compile: `{T}: Add {W}.` → `ManaAbility`; non-mana activated → UsesStack (omitted)  
4. Serde skip-if-default for ability resolution  
5. Full lib suite  
6. Release → `promote-set msh` → `check-baseline msh`  
7. Bump **every** `fixtures/cards/**/game-line.json` `irVersion` to `0.9.1`

## Acceptance

1. M.O.D.O.K. static paragraph typed (no unknown_ability diagnostic for that line)  
2. Mana abilities show `mana_ability` where heuristic applies  
3. `irVersion` / schema **0.9.1** on **all** fixtures  
4. closedOk **≥ 113** or documented  
5. Roadmap: H6 (opponents-control slice) + X6 abilities marked done for E2; E3+ remains open  

## Out of scope reminders

- Do not migrate CopySpec ability strings (H3)  
- Do not collapse KeywordAction (H4)  
- Do not invent link groups / prevention IR  
- Do not put `functionsIn` on abilities yet  
- Do not change `EachOpponent` emit to `"your opponents control"`  

## Spec coverage

| Smell / gap | E2 |
|-------------|-----|
| H6 M.O.D.O.K. / `your opponents control` | Yes |
| X6 ResolutionKind on abilities | Yes |
| H3 / H4 | No → E3+ |
| X1 / X2 / X4 | No → E3+ |
| Full 611/613 continuous catalog | Partial (NP + existing static PT only) |
