# Shared ObjectFilter NP + effect_text split (big-bang) — design

**Date:** 2026-08-15  
**Status:** Approved  
**Companion:** [Decompile/lexicon scalability](./2026-08-15-decompile-lexicon-design.md) (wave 1 done)

## Problem

MSH tiping is blocked by maintainability debt that grows per card, not per catalog row:

1. **Split NP brain** — triggers emit rich `ObjectFilter`; effects store `filter: String` / `EffectTo::Filter { you_and_other: String }` and echo English.
2. **`effect_text.rs` monolith** (~1.7k lines, ordered `try_*` chain) — hard to navigate; order is load-bearing but ownership is unclear.

Wave 1 fixed lexicon + dual emit. This wave removes the half-typed filter IR and splits the effect parser **without** half-measures (no dual fields, no compat shims).

## Goals

- One `ObjectFilter` parse + emit path for effects **and** triggers.
- All former `Effect.filter: String` fields become `ObjectFilter`.
- `EffectTo::Filter` carries `ObjectFilter`, not precomposed English.
- `effect_text` becomes a module tree with stable `try_one` dispatch order.
- Big-bang: rewrite affected goldens; no consumers outside this repo.
- Baseline `honestOk` / `goldenCount` for MSH must not drop.

## Non-goals (wave 2)

- Join-intent IR / collapsing `looks_like_*` in `joins.rs`
- Emptying `TriggerEvent.event` string flats / `*_named` catalog
- Generalizing Teamwork / Power-up / Plan into set-agnostic templates
- Pronoun / gender on continuous grants (`him`)
- Replacing every opaque `Effect::* { text: String }` keep-through-strip variant

## Architecture

```text
oracle NP
   │
   ▼
np::parse  ──────────────►  ObjectFilter
   ▲                              │
compile (effects, triggers)       │
                                  ▼
                           np::emit  ──► English
                                  ▲
                     decompile wording (effects + triggers)
```

```text
compile/effect_text/
  mod.rs           # parse_effect_text, split_instructions, try_one (order locked)
  destroy.rs
  pump.rs
  create.rs
  counters.rs
  life_draw.rs
  mana.rs
  control_combat.rs  # fight, tap, sacrifice, gain control, …
  opaque_keep.rs     # Becomes*, VariablePump, TeamworkInstead, Clause text
```

Shared NP lives at `src/np/` (or `lexicon/np/` if preferred for catalog adjacency). Prefer **`src/np/`** so compile does not depend on decompile wording.

## IR changes (breaking, one shot)

### `Effect` filter fields

Replace every `filter: String` with `filter: ObjectFilter` on at least:

- `Pump`, `Destroy`, `Exile`, `Enchant`, `Fight`, `Sacrifice`, `GainControl`, `ReturnToHand`, `Tap`, `Untap`

(Confirm full list against `ir/effect.rs` at implement time; no leftover `filter: String` on Effect.)

### `EffectTo`

```rust
// before
EffectTo::Filter { you_and_other: String }

// after
EffectTo::Filter { filter: ObjectFilter }
```

EnchantedCreature / EquippedCreature unchanged.

### Escape hatch

When a NP cannot be parsed structurally, use:

```rust
ObjectFilter { text: Some(english), ..Default::default() }
```

Emit prints `text` as-is (same as today). Prefer typed fields whenever current compile already knows types/controller/subtypes.

### Unchanged this wave

- Opaque keep-text effects (`LookOrReveal`, `SearchLibrary`, `TeamworkInstead`, `Becomes*`, `Clause`, …)
- `TriggerEvent.event: String`
- `LoseLife.who: String`, `ReturnToBattlefield.what`, etc. (not “filter NP” shaped)

## Compile

1. Extract shared NP parser from `triggered_generic` / `cast_targets` / effect_text helpers into `np::parse`.
2. Destroy/exile/pump/etc. arms call `np::parse` instead of slicing raw English into `filter: String`.
3. Static grant / “you and other Heroes…” builds `ObjectFilter` (another + subtype Hero + controller you), not a sentence string.
4. Split `effect_text.rs` into domain modules; **`try_one` arm order must stay identical** (lock with existing unit tests + golden harness).

## Decompile

1. Move `emit_object_filter_np` to `np::emit`.
2. Delete `emit_typed_filter` (or make it a one-line call to `np::emit`).
3. Destroy/Exile/Pump/… format via `np::emit(&filter)`.
4. `emit_effect_to` uses `np::emit` for `EffectTo::Filter`.
5. Agreement (`get_verb` / `have_verb`) continues to inspect the emitted subject string; no new MSH hardcodes. Plurals still from `lexicon::pluralize_head`.

## Fixture migration

- No dual serialization.
- After IR change: rewrite all affected `fixtures/cards/**/game-line.json` via `write-golden` / batch script.
- Run `cargo test -p mtg-compiler --tests` and `check-baseline msh`.
- Stale goldens are a build failure, not “OK until promote”.

## Testing

| Layer | What |
|-------|------|
| Unit | `np::parse` / `np::emit` round-trip for creature / you control / another Hero / nontoken / with flying / type OR |
| Unit | Existing `effect_text` + wording tests updated to `ObjectFilter` |
| Golden | Full harness equality after rewrite |
| Baseline | `honestOk` ≥ pin, `goldenCount` ≥ pin |

## Success criteria

- [ ] Zero `filter: String` on `Effect`
- [ ] Zero `you_and_other` on `EffectTo`
- [ ] Single NP emit used by triggers and effects
- [ ] `effect_text/` module tree; no 1.7k-line monolith
- [ ] Tests green; MSH baseline holds
- [ ] Adding a new NP shape = extend `np::{parse,emit}` once, not both wording and effect_text

## Risks

| Risk | Mitigation |
|------|------------|
| `try_one` order changes silently | Move functions only; keep dispatch list in `mod.rs`; golden + unit tests first |
| NP parse weaker than old string slice | Fall back to `ObjectFilter.text`; track leftovers; prefer typed when tests cover |
| Honest regression from emit wording drift | Diff oracle_text on emitter_only bucket before/after |
| Large golden churn | Batch `write-golden`; one commit for IR+goldens |

## Wave 2 (explicit deferral)

Join-intent IR, TriggerEvent enum/flats, Teamwork/Power-up generics, pronouns.
