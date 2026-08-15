# MSH honest wave 2 — reminders + clause families

**Date:** 2026-08-15  
**Status:** Approved (dialogue)  
**Goal:** Raise MSH `honestOk` by stripping reminder text from typed IR and converting high-volume `Effect::Clause` paths into typed effects + emitters.  
**Companion specs:**
- [MSH honest wave 1](./2026-08-15-msh-honest-wave1-design.md)
- [Set honest golden promotion](./2026-08-15-set-honest-golden-promotion-design.md)
- [Honest oracle round-trip](./2026-08-14-honest-oracle-round-trip-design.md)

## Problem

After wave 1, MSH is ~19/281 `honestOk`. Remaining blockers cluster as:

| Approx. | Code |
|---:|---|
| 166 | `leftover:clause` (`Effect::Clause`) |
| 86 | emitter-only (typed tree, wording gap) |
| 24 | `opaque_effect` |
| 3 | `round_trip_mismatch` |

Separately, keyword lines store **reminder text** in IR:

```json
{ "kind": "keyword_line", "text": "Prowess (Whenever you cast a noncreature spell, …)" }
```

even though matching already uses `strip_reminders`. Equality checks ignore `(…)` via `normalize_oracle`, but the game-line is dishonest noise and fights KeywordAbility emitters after `KeywordLine` strip.

## Decisions locked

| Decision | Choice |
|---|---|
| Wave 2 focus | **Clauses** (high-volume verb families), not opaques |
| Approach | Expand `parse_effect_text` / `try_one` + `wording` emitters (not semi-typed Clause IR) |
| Reminders | Strip on **input** into IR; keep strip on **check** (`normalize_oracle`) |
| Reminders timing | **Task 0** of this oleada (before clause families) |
| Destroy/Exile leftover policy | String `filter` remains non-leftover; honesty needs emitters |
| Out of scope | Named legendary creates, damage-with-source-name, teamwork if-cast, Food\|Treasure choice, full `ObjectFilter` rewrite |

## Success criteria

1. Keyword-only lines in game-line omit parenthetical reminders (e.g. Agent of Atlas → `"Prowess"`).
2. MSH `leftover:clause` count decreases; `honestOk` and baseline **strictly increase**.
3. Unit tests cover reminder strip + each new/extended emitter family.
4. Existing goldens (Alien Invasion, wave-1 set goldens) stay green; re-promote any golden whose KeywordLine still embeds reminders.
5. `promote-set msh` continues to skip slugs that already exist under `core/`.

## 1. Scope

### Task 0 — Reminders

- `KeywordLine.text` is always reminder-stripped (`match_text` / `strip_reminders(paragraph)`).
- Compile sidecars that insert `KeywordLine` use the same stripped string.
- Do **not** weaken the honest gate; `normalize_oracle` still strips reminders for comparison.

### Clause / emitter families (in)

1. Emit already-typed effects that currently lack wording: Destroy, Exile, Pump, GrantKeyword, CantAttackOrBlock, SacrificeSelf (and Mill if needed).
2. Discard subset: `discard a card` / `discard N cards` / `discard your hand`.
3. Sacrifice subset beyond self: `sacrifice a creature` / simple analogous filters → typed effect (extend IR if `SacrificeSelf` is too narrow).
4. Return subset: tipar formas canónicas (e.g. return target creature card from GY to hand) instead of opaque `Return { text }` where possible.
5. “Gains {keyword} until end of turn” grant paths that still fall through to Clause.

### Out

- Opaque create/damage/teamwork clusters.
- Promoting on `roundTripOk` alone; `write-golden --all`.

## 2. Architecture

```text
oracle paragraph
  → strip_reminders (match + KeywordLine storage)
  → parse_effect_text / try_one  → typed Effect (prefer over Clause)
  → can_emit_ability / wording emit
  → honest strip → normalize compare
```

| Component | Role |
|---|---|
| `compile/paragraph.rs` `strip_reminders` | Existing; reused for KeywordLine storage |
| `compile/patterns/mod.rs` | KeywordLine uses stripped text |
| `compile/mod.rs` | Sidecar KeywordLine stripped |
| `compile/effect_text.rs` | New/extended `try_*` parsers; fewer `Clause` |
| `ir/effect.rs` | Only if Sacrifice/Discard need new variants |
| `decompile/wording.rs` | Emitters for listed families |
| Ops | `honest_hist` → `promote-set msh` → baseline ratchet |

### Leftover vs honest

- `Effect::Clause` → `leftover:clause` (unchanged).
- `Effect::Destroy` / `Exile` with string filter → **not** leftover; must **emit** for honest.
- `Return` / `Fight` / etc. with recoverable `text` → still swallowed leftover until tipados; wave 2 tips a subset and emits.

## 3. Implementation order

0. Reminder strip on KeywordLine (+ tests; re-promote Agent of Atlas / affected goldens).
1. Emitters for Destroy, Exile, Pump, GrantKeyword, CantAttackOrBlock, SacrificeSelf.
2. Discard parsers + emitters.
3. Sacrifice (non-self) parsers + emitters / IR as needed.
4. Return subset tipado + emitters.
5. Grant-keyword UEOT gaps still producing Clause.
6. Corpus measure → `promote-set msh` → baseline ratchet.

## 4. Testing

- Unit: keyword line without reminder; each emitter family; discard/sacrifice/return happy paths.
- `cargo test -p mtg-compiler`.
- MSH: `honest_hist` / corpus; `promote-set`; `check-baseline msh`.

## 5. Path beyond wave 2

Opaques (named tokens, sourced damage, teamwork), richer filters (`ObjectFilter` instead of destroy/exile strings), remaining mismatches.

## Non-goals

- 100% MSH in this oleada.
- Changing honest gate definition.
- Storing reminder English in KeywordLine “for round-trip fidelity” (normalize already drops it).
