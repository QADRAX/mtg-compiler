# Retire `ObjectRef::This` — Source-only ability source

**Date:** 2026-08-16  
**Status:** Approved for planning  
**Parent:** [2026-08-16-gameplay-objectref-design.md](./2026-08-16-gameplay-objectref-design.md)  
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) **Wave A**  
**Approach:** Big-bang (migrate writers → rewrite emit → delete `This` / `EventSubject::SourceName` → IR `0.5.0`)

## Problem

Wave 1–2 made ability-source pronouns and names into `ObjectRef::Source`, and deixis into `SameAs`. Printed **`this` / `this creature` / `this enchantment`…** still compile to **`ObjectRef::This`**, and triggers still use **`EventSubject::SourceName`** when the oracle prints the card name. That keeps English shape in the IR and splits source identity (`This` vs `Source` vs `SourceName`).

## Goal

Every reference to the **ability source** is `ObjectRef::Source`. Decompile rebuilds English by reverse-engineering Magic style from the face + oracle closedOk — not by storing printed form in the graph.

## Non-goals

- Temporal “this” (`TurnWhich::This`, `EnteredThisTurn`, “this turn”) — not object deixis
- Changing `SameAs` / `DiscourseRole` (already shipped)
- Inventing style rules that contradict MSH oracle; closedOk is the validator

## Locked decisions

Wave-local (this doc). Global defaults for A–G: [roadmap Locked decisions](./2026-08-16-gameplay-ir-1.0-roadmap-design.md#locked-decisions-all-waves).

| Decision | Choice |
|----------|--------|
| Scope | Full: effect operands, activation `who`, conditions, trigger subjects — anything that meant “this source” |
| `EventSubject::SourceName` | Remove; use `EventSubject::Ref { object: Source }` |
| `ObjectRef::This` | Delete after migration; IR bump **0.4.0 → 0.5.0** |
| Style authority | Oracle / closedOk; emit hypotheses adjusted only when corpus proves them wrong |
| Migration | Big-bang (no long dual-read of `This`) |
| Emit cascade | Gender → legendary name → `this {noun}` → `it` (see roadmap) |

## Emit cascade for `Source` (hypothesis)

Derived from MTG face style (gender, legendary, card types), validated against oracle:

1. `grammaticalGender` is `Some` → `her` / `him` / `it` (possessives `her` / `his` / `its` where needed)
2. Else if `supertypes` contains **legendary** → short source name
3. Else → `this {source_noun}` from types/subtypes (`creature`, `enchantment`, `artifact`, `land`, `Aura`, `Equipment`, …)
4. Else → `it`

Special wording still lives in emit only, e.g. “this card” when returning from graveyard (zone + `Source`), not a separate IR arm.

Trigger subjects use the same cascade (“this creature enters” vs “NAME enters”).

If closedOk drops because a legendary still says “this creature” in oracle, **fix the cascade** (evidence-driven), do not restore `ObjectRef::This`.

## Compile mapping

| Printed (ability-source context) | IR |
|----------------------------------|-----|
| `this` / `this creature` / `this enchantment` / `this artifact` / `this land` / … | `Source` |
| Source name in effect/trigger subject | `Source` |
| `her` / `him` / `it` (source) | `Source` (unchanged) |

Helpers: `ObjectRef::this()` becomes `source()` → `Source`. `EventSubject::this()` → `Ref { Source }`.

## IR / schema

- Remove `ObjectRef::This`
- Remove `EventSubject::SourceName`
- `IR_VERSION = "0.5.0"`; update `schema/game-line.schema.json`
- Serde rejects `"kind": "this"` and former `source_name` subject kind
- Rewrite goldens; `promote-set msh` + `check-baseline msh`
- Target: closedOk ≥ pre-change (115) unless emit cascade needs a documented oracle-backed tweak

## Success criteria

- No `"kind": "this"` in game-line goldens for object refs
- No `EventSubject` `source_name` in goldens
- Maria Hill → `Source` + emit `her`; Tigra → `Source` + emit `Tigra`; HYDRA / Alien Invasion → `Source` + emit `this creature` / `this enchantment`
- Lib + golden harnesses green; baseline pin honest

## Risks

| Risk | Mitigation |
|------|------------|
| Legendary with printed “this creature” | Adjust cascade from corpus evidence |
| “this card” / Equipment / Aura nouns | Existing `source_noun` + zone-aware emit |
| Large golden churn | Single IR bump; promote-set once at end |
| Residual empty `Filter` dealers | Out of band unless they block closedOk |

## Implementation sketch

1. Spec approved → writing-plans
2. TDD emit cascade for `Source` (legendary / typed this-N / gender)
3. Remap all compile writers `This` / `SourceName` → `Source`
4. Delete arms + IR 0.5.0 + promote + baseline
