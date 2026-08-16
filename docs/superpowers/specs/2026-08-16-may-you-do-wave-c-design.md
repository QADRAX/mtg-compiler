# Wave C — May / You do (compositional)

**Date:** 2026-08-16  
**Status:** Shipped (`irVersion` **0.7.0**)
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) **Wave C** (`irVersion` **0.6.0 → 0.7.0**)  
**Branch:** `may-you-do-wave-c`  
**Approach:** Delete template May* / `IfYouDo`. Compose `Effect::May { ActionCombo }` with existing **Condition** (If) and **TriggerPred** via `DelayedTrigger` (When). No English in the graph; no `YouDoFollowup` facade.

## Problem

MSH still uses template effect kinds that embed English or English-shaped fields:

| Kind | Smell |
|------|--------|
| `MaySacrificeOrDiscard { sacrifice: String, discard: String }` | Free strings + one-off template |
| `MayPay { cost: String }` | String cost instead of Action atoms |
| `IfYouDo { when: bool, effects }` | Boolean standing in for CR When vs If; not Condition / Trigger |

That blocks authoring and leaves **H1** open. Wave B already shipped `ActionAtom` / `ActionCombo` (wrappers over Cost atoms) unused by effects.

## Goal

A **scalable** May / follow-up model:

- Optional player action → `May { action: ActionCombo }` (same atoms as activated costs)
- Same-resolution follow-up → `Conditional { condition: DidPrecedingMay, effects }`
- Reflexive “When you do” (CR 603.12) → `DelayedTrigger { when: TriggerPred(YouDidPrecedingMay), effects }`

Growth path: new actions → Cost/Action atoms; new gates → CondPred / Event — **not** new `MayFoo` templates. Decompile owns “you may…” / “If you do” / “When you do”.

## Non-goals (explicit)

| Out of Wave C | Owner |
|---------------|--------|
| Unify `MayPlay` / `optional` flags / connive-may under `Effect::May` | Later (E / keyword) |
| Bullseye activated `dealer: Filter {}` | **E** (H5) |
| M.O.D.O.K. `your opponents control` static | **E** (H6 / NP) |
| `linkGroup` / linked May↔follow-up identity | **E** (X2) — C uses effect-list adjacency |
| Full delayed-trigger library (end step, “next time…”) | **D** (X3) — C only ships `YouDidPrecedingMay` on DelayedTrigger |
| Dual-read of old May* kinds | Forbidden (big-bang) |

## Locked decisions (this wave)

Global defaults: [roadmap Locked decisions](./2026-08-16-gameplay-ir-1.0-roadmap-design.md#locked-decisions-all-waves). Wave-local (brainstorming):

| Decision | Choice |
|----------|--------|
| Corpus scope | All **template** May* in MSH: `MaySacrificeOrDiscard`, `MayPay`, `IfYouDo` |
| Optional other “you may” | Leave `MayPlay` / effect `optional` flags alone |
| Action shape | Reuse Wave B **`ActionCombo`** |
| If vs When | Compositional: **Conditional** vs **DelayedTrigger** — no `YouDoFollowup` |
| Link May ↔ follow-up | Adjacent effects in the same list (today’s shape) |
| Unparseable | `ActionCombo` / `CostAtom::Unknown` or `Condition::Unknown` / `Event::Unknown` — **no** English payload |
| IR bump | **0.7.0** |
| Migration | Big-bang |

## §1 — IR shapes

### Delete

```text
Effect::MaySacrificeOrDiscard { … }
Effect::MayPay { … }
Effect::IfYouDo { when: bool, effects }
```

### Add / use

```text
Effect::May { action: ActionCombo }

Effect::Conditional {
  condition: Condition,       // existing tree
  effects: [Effect]
}

Effect::DelayedTrigger {
  when: TriggerPred,          // existing spine
  effects: [Effect]
}

CondPred::DidPrecedingMay     // If you do — same resolution

Event::YouDidPrecedingMay     // When you do — reflexive trigger event (603.12)
```

`DidPrecedingMay` / `YouDidPrecedingMay` mean: the immediately preceding `May` action in the same effect list was taken (adjacency convention until E linkGroup).

### Composition examples

**If you do** (e.g. Ant-Man — verify oracle; emit “If you do”):

```text
TriggeredAbility { Enters(Source), effects: [
  May { action: Mana("{1}") },
  Conditional {
    condition: Atom(DidPrecedingMay),
    effects: [ PutCounters(…) ]
  }
]}
```

**When you do** (Bullseye ETB):

```text
TriggeredAbility { Enters(Source), effects: [
  May { action: Or(Sacrifice(artifact), Discard(nonland card)) },
  DelayedTrigger {
    when: TriggerPred { timing: When, event: Atom(YouDidPrecedingMay) },
    effects: [ Damage(2, any target, dealer: Source) ]
  }
]}
```

Activated Bullseye cost stays `CostCombo::Or(Sacrifice, Discard)` from Wave B; **do not** change activated `dealer: Filter {}` in C.

## §2 — Compile / decompile

**Compile**

| English | IR |
|---------|-----|
| `you may pay {N}` | `May { ActionCombo::mana }` |
| `you may sacrifice … or discard …` | `May { Or(Sacrifice{filter}, Discard{filter}) }` — typed NPs, not strings |
| `If you do, …` | `Conditional { DidPrecedingMay, parse_effects(…) }` |
| `When you do, …` | `DelayedTrigger { When + YouDidPrecedingMay, parse_effects(…) }` |

Replace peels that build `MaySacrificeOrDiscard` / `MayPay` / `IfYouDo`. Update `joins` / honesty / fixture_status match arms.

**Emit**

| IR | English |
|----|---------|
| `May` | `you may ` + ActionCombo wording (share cost emit where Sacrifice/Discard/Mana/PayLife match) |
| `Conditional(DidPrecedingMay)` | `If you do, ` + effects |
| `DelayedTrigger(YouDidPrecedingMay)` | `When you do, ` + effects |

Join adjacent May + Conditional / DelayedTrigger like today’s May* + IfYouDo join.

## §3 — Corpus & gates

**Migrate (minimum):**

- `bullseye-death-dealer` (ETB When you do)
- `k-un-lun-warrior`
- `vision-of-love`
- `ant-man-colony-commander` (May pay + follow-up)

Grep fixtures clean of:

```text
may_sacrifice_or_discard
may_pay
if_you_do
```

**IR:** `IR_VERSION = "0.7.0"`; schema const; `promote-set msh` + `check-baseline`.

**Exit:** Lib green; closedOk ≥ prior pin unless documented Unknown/emit gap; Bullseye ETB authorable from typed nodes only (May + DelayedTrigger + Source dealer on ETB damage).

## §4 — Roadmap smell coverage

| ID | Status after C |
|----|----------------|
| **H1** | Closed for template May* / IfYouDo |
| **C2** leftovers on May strings | Closed for these kinds |
| **H5** activated empty dealer | Still **E** |
| **X3** delayed triggers | DelayedTrigger frame introduced; only YouDidPrecedingMay in C |

## §5 — Changelog vs roadmap sketch

Roadmap sketch had:

```text
Effect::May { action: Action }
Effect::YouDoFollowup { timing: When | If, effects }
```

**C ships instead:** May + Conditional + DelayedTrigger (compositional). Update roadmap Wave C sketch to match this design when implementing / after merge. Rationale: avoid a permanent YouDo* facade that invites more timing enums; grow CondPred / Event instead.

## Acceptance checklist

1. Old May* / IfYouDo kinds deleted from Rust IR + schema  
2. ActionCombo consumed by `Effect::May`  
3. Bullseye / Ant-Man / K'un-Lun / Vision of Love goldens use new shapes  
4. No English on May / condition / event nodes  
5. IR 0.7.0 + MSH baseline gate  
6. Roadmap Wave C sketch updated to compositional model  
