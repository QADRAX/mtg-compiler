# MSH honest wave 4 — named trigger catalog + typed emitters

**Date:** 2026-08-15  
**Status:** Approved (dialogue)  
**Goal:** Raise MSH `honestOk` by classifying high-frequency trigger when-clauses into named `TriggerEvent`s (compile) and emitting them from a 1:1 wording catalog, plus emitters for already-typed non-trigger shapes.  
**Companion specs:**
- [MSH honest wave 1](./2026-08-15-msh-honest-wave1-design.md)
- [MSH honest wave 2](./2026-08-15-msh-honest-wave2-design.md)
- [Set honest golden promotion](./2026-08-15-set-honest-golden-promotion-design.md)

## Problem

After wave 3 (mismatch=0), MSH is ~26/281 `honestOk`. ~79 cards are emitter-only. Largest gaps: `triggered/ev=raw`, Power-up, `EntersTapped`, Equip, Damage, Connive/Attach ETB.

~91 distinct `event=raw` texts exist. Emitting `when.text` verbatim would round-trip but is dishonest typing.

## Decisions locked

| Decision | Choice |
|---|---|
| Wave 4 focus | **Emitters**, with **named** trigger events |
| Trigger approach | Classify in compile (`trigger_event`); emit from catalog only |
| Raw text emit | **Forbidden** — `event=raw` must not `can_emit` |
| Self-name triggers | **Out** (`Iron Man attacks`, `Hellcat dies`, … stay `raw`) |
| Also in | EntersTapped, Equip, Damage+source name, Power-up, Enchant, Connive, Attach-on-ETB, saga if body emitible |
| Out | Clause `complex`/`pump` mass typing, teamwork modal, as-long-as conditional |

## Success criteria

1. `honestOk` and `goldenCount` strictly increase; baseline ratchet.
2. No new emitter path depends on `when.text` or `oracle_paragraph` for `can_emit`.
3. Unit tests: compile+emit per P0 family; Equip / Power-up / EntersTapped / Damage.
4. `mismatch` stays ~0; `promote-set msh` skips `core/` slugs.

## Architecture

```text
oracle When/Whenever/At …, payoff
  → triggered_generic::trigger_event
       ├─ family match → TriggerEvent::named(slug)  [no text]
       └─ else → TriggerEvent::raw(chunk)
  → parse_effect_text(payoff)
  → wording::emit_trigger_event(slug) + effects
```

## P0 / P1 trigger families

| Slug | Oracle chunk (canonical) |
|---|---|
| `etb` | this {creature\|artifact\|enchantment\|aura\|vehicle\|land} enters |
| `dies` | this creature dies |
| `attacks_alone` | a creature you control attacks alone |
| `etb_other_villain` | another Villain you control enters |
| `etb_villain` | a Villain you control enters |
| `cast_noncreature_spell` | you cast a noncreature spell |
| `you_attack` | you attack |
| `you_gain_life` | you gain life |
| `you_draw_a_card` | you draw a card |
| `your_end_step` | your end step |
| `your_first_main` | your first main phase |
| `equipped_attacks` | equipped creature attacks |
| `enchanted_attacks_or_blocks` | enchanted creature attacks or blocks |
| `cast_spell_targeting_creature_you_control` | you cast a spell that targets a creature you control |

Additional P1 phrases may be added in-wave if they are stable and have a unique emit string.

## Non-trigger emitters

- `Effect::EntersTapped` → `This {noun} enters tapped.` / land/artifact noun from ctx
- Equip activated (`tags` contains `equip`) → `Equip {cost}.`
- `Effect::Damage` with empty targets → `{Source} deals N damage to any target.`
- Power-up (`limits.power_up` / tag) → `Power-up — {cost}: {body}.`
- `Effect::Enchant` → `Enchant {filter}.`
- `Effect::Connive` → `it connives.` / `connives` in context
- `Effect::Attach` on ETB → `attach it to target creature you control.`

## Out of scope

Self-name identity triggers; teamwork choose-both; opaque creates; mass clause typing.
