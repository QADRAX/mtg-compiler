# Wave E3b — IR unlocks by leverage (IR 0.12)

**Date:** 2026-08-17  
**Status:** Approved for planning (design locked)  
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) — **E3b+** → `irVersion` **0.11.0 → 0.12.0**  
**Branch:** `wave-e3b`  
**Approach:** **A** — minimal typed nodes that unlock the 0.11 park list, ordered by closedOk leverage. Same wave pattern (spec → plan → CP → measure → exit promote). Quality gate unchanged.

## Problem

E3 growth (`0.11.0`) shipped honest catalog peels: **closedOk 129 / 281 (45.9%)**, +16 vs 113. The aspirational 180–230 band missed because most remaining `untyped effect` (~54) and parked families need **new IR**, not more parses of existing atoms.

Park list (do not smuggle under 0.11 shapes):

| Need | Examples |
|------|----------|
| Exclusive Or (effect / cost) | Ant-Man Food **or** Treasure; additional cost discard **or** pay {M} |
| Draw recipient / optional / for-each | Target player draws four; Armor Wars I |
| NP distributive `each` | Political Triumph / Origin III — put a counter on **each** creature you control |
| H3 nested copy | Echo / Scientist Supreme copy ability; Shuri artifact-becomes-copy |
| XDef / GreatestAmong / Put X | Armor Wars III; Doc Samson Add X; Stature |
| Ability-cost reduction | Hulk Power-up static; Raft Security |
| Other nodes | Extra turn; odd/even MV; remove-counter; quoted token; delayed next-cast copy; modal double P/T; remaining sagas |

Roadmap E3b smells (H3/H4/H6/X1/X2/X4/P3) are **in scope only when a CP template demands them**. Do not implement unused smells for completeness.

## Goal

IR **0.12.0** such that:

1. High-leverage nodes from the park list exist as **typed gameplay IR** (no English payload).
2. Peels using those nodes close MSH cards honestly (compile + emit round-trip).
3. Work runs as **CP1–CP4** with visible Δ closedOk / gaps after each CP (corpus and/or `check-baseline`).
4. Wave exit: bump all fixtures to **0.12.0**, `promote-set msh`, pin = live Actual.
5. Honest Actual is the KPI. Roadmap band **230–260** is a **ceiling, not a gate** (lesson from 0.11).

## Non-goals (E3b)

| Item | Owner |
|------|--------|
| F domain registries (M1–M7); ability-word face pollution | **0.13 F** |
| Forcing closedOk into 230–260 | **Forbidden** |
| Reusing printed `ModalChoose` / “Choose one —” for Food-or-Treasure | Rejected (Approach C) |
| H4 / residual H6 / X1 / X2 / X4 / P3 unless a CP template requires them | Park to 0.12.x / later |
| Weakening honesty / promote / unknown_keyword / strict NP `with` | **Forbidden** |
| Residual 0.11 catalog-only mega-pass (Super-Skrull pump, etc.) | Optional opportunistic peels inside a CP if they share the new node; not a fifth CP |

## Locked decisions

| Decision | Choice |
|----------|--------|
| Packaging | Leverage-ordered CPs (user option **1**) |
| IR depth | Approach **A** — minimal nodes; skip unused smells |
| Exclusive choice | New effect/cost choice shape — **not** fake modal “Choose one —” |
| `each` | NP determiner → typed Filter; do **not** add `QuantitySpec::Each` unless NP cannot express it |
| Draw | Add `who: Recipient` (default you / omit in serde); optional/for-each only if Armor Wars I still blocked |
| Copy | H3: nested `Ability` (or keyword refs), **not** `Vec<String>` prose |
| Rhythm | Measure after each CP; **promote + IR `0.12.0` only at exit** |
| Quality gate | Unchanged |
| KPI | Pin follows Actual; document miss vs 230–260 if it happens |

## IR shapes (minimal)

### CP1 — Exclusive alternatives

```text
Effect::ChooseOne { arms: Vec<Vec<Effect>> }   // "create a Food token or a Treasure token"
CostCombo::Or { arms: Vec<CostCombo> }         // additional cost: discard a card or pay {M}
```

- Emit: `A or B` / `discard a card or pay {M}` — **not** “Choose one —”.
- Two arms this wave; more arms later if corpus demands.
- Do not overload `ModalChoose` (that is printed choose-one / teamwork).

### CP2 — Distributive `each` + draw recipient

- NP: `each creature you control` (and Hero/Villain analogues) → types + `controller: You` + distributive/each flag already on match **or** a small `MatchContext` bit — prefer extending parse of `each ` before inventing `QuantitySpec`.
- `DrawCards { amount, quantity, who: Option<Recipient> }` — omit `who` when You.
- Armor Wars I: if still blocked after `who`, add optional-draw / for-each count **only as needed** (May already exists).

### CP3 — H3 copy

```text
CopyExcept.abilities: Vec<Ability>   // replace Vec<String>
```

- Compile quoted granted abilities into nested `Ability` where peels exist; otherwise Explicit Unknown ability **without** oracle English payload.
- Echo / Scientist Supreme: copy target activated or triggered ability.
- Shuri: artifact becomes a copy of a second artifact (existing `Copy` effect + except).

### CP4 — X / cost-reduction / leftovers

Only templates that still block after CP1–3:

- `XDef` / greatest mana value among filter
- Ability-activation cost reduction (not `SpellsCostLess` cast-only — new or generalize)
- High-leverage leftovers: Put X counters, remove a counter, extra turn — **one node each if a card closes**

Skip: quoted-token IR, delayed next-cast copy, modal double P/T, remaining saga chapters that still need other holes — park with names.

## Checkpoint plan

| CP | Unlock | Anchor cards | Done when |
|----|--------|--------------|-----------|
| **CP0** | Fresh corpus on `0.11.0` tip | — | Pointer report + queue |
| **CP1** | ChooseOne + Cost Or | Ant-Man's Army; discard-or-pay spell | Peels + Δ |
| **CP2** | `each` NP + Draw `who` | Political Triumph / Origin III; target-player draw; Armor Wars I if unblocked | Peels + Δ |
| **CP3** | H3 nested copy | Echo; Scientist Supreme; Shuri | Peels + Δ |
| **CP4** | XDef / ability-cost / leftovers | Armor Wars III; Doc Samson; Hulk/Raft; 0–N leftover nodes | Peels + Δ; unused smells listed |
| **Exit** | `0.12.0` + promote | — | Lib green; pin = Actual |

## Wave pattern

Same as E3 growth: TDD peels per CP → corpus/`check-baseline` note → no mid-wave pin ratchet → exit bump all `irVersion`.

## Quality gate

Do **not** smuggle English into `CopyExcept.abilities`, fake keywords, or dirty Or-as-modal. Prefer open cards over dishonest closes.

## Testing / acceptance

| Gate | Expectation |
|------|-------------|
| Per node | Failing unit → implement IR + parse/emit → pass |
| Per CP | Lib green for path; Δ closedOk documented |
| Exit | Full lib; `promote-set msh`; `check-baseline`; fixtures `0.12.0` |
| Honesty | No new smuggles |

## Success criteria

1. CP0–CP4 executed with visible movement (or documented zero-Δ + reason).  
2. IR **0.12.0** shipped; pin = honest Actual.  
3. Park list from 0.11 either closed or re-parked with a **named remaining hole**.  
4. H4/H6/X1/X2/X4/P3 implemented **only** if a CP required them; otherwise explicit skip.  
5. Next work: residual **0.12.x** peels, or **0.13 F**.

## Out of wave checklist

- Keyword/counter/type registries  
- Ability-word as face 702  
- Inflating KPI by relaxing honesty  
- Modal “Choose one” emit for non-modal or-choice  
