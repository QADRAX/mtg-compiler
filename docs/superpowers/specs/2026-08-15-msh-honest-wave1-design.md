# MSH honest wave 1 — emitter-first design

**Date:** 2026-08-15  
**Status:** Approved (dialogue)  
**Goal:** Raise MSH `honestOk` toward 100% via high-leverage effect families, starting with an emitter-first oleada.  
**Companion specs:**
- [Set honest golden promotion](./2026-08-15-set-honest-golden-promotion-design.md)
- [Honest oracle round-trip](./2026-08-14-honest-oracle-round-trip-design.md)
- [Shared operand tagging](./2026-08-14-shared-operand-tagging-design.md)

## Problem

MSH is ~281 cards with `honestOk ≈ 7` (~2.5%) while `roundTripOk ≈ 275`. Almost all cards still depend on recoverable English (`oracleParagraph` / effect `text`). Failures cluster as:

| Bucket (approx.) | Meaning |
|---:|---|
| 88 | Typed tree clean — emitters missing only |
| 180 | Leftovers (clause / opaque / unknown keyword) **and** recoverable text |
| 6 | `round_trip_mismatch` |

Promotion must stay on the **honest** gate, not `roundTripOk` alone.

## Decisions locked

| Decision | Choice |
|---|---|
| Path to 100% | High-leverage **effect families**, set-by-set oleadas |
| Wave 1 approach | **Emitter-first** (wording + catalog + create; no mass clause/opaque typing) |
| Wave 1 package | Clean emitters + CR 702 keyword gaps + expanded create + ability-word `name` |
| Set ability words | Typed as optional **`name`** on the ability / mode — **not** `KeywordAbility` / 702 |
| Marvel ability-word IR | `TriggeredAbility.name` (and peers); `Mode.name` for `Name — …` bullets |
| Ability-word timing | **In wave 1** (preserve + emit prefix) |
| Out of wave 1 | Mass `clause`/`opaque_effect`, complex legendary named creates, bulk mismatch hunt, `write-golden --all` |

## Success criteria

1. MSH corpus `honestOk` **strictly increases**; baseline ratchet via existing `check-baseline`.
2. `promote-set msh` materializes new honest elegibles under `fixtures/cards/sets/msh/`.
3. Unit tests cover each new emitter family; at least one MSH fixture shows ability-word `name` on the game-line.
4. Ability words appear as `name` in typed IR, **not** as `KeywordAbility` leftovers.
5. Existing Alien Invasion golden remains green.

## 1. Scope

### In

- Emitters for IR already produced cleanly:
  - `KeywordAbility` / `KeywordLine`
  - Activated mana (`{T}: Add …`)
  - Draw / gain life / scry / surveil (spell + common triggers)
  - Simple typed damage already in IR
  - ETB / begin-combat and other triggers that already parse without leftovers
- Expand `keywords-702.json` for real CR gaps seen on MSH (e.g. fight, prowess, mill, ward, double strike).
- Create token wording: quantity N, colorless, predefined Food / Treasure.
- Ability-word `name` preserve on compile and `"Name — …"` on decompile.

### Out

- Bulk typing of `leftover:clause` / `opaque_effect` (teamwork, “this spell deals…”, named legendary creates, etc.).
- Separate AbilityWord enum or Marvel keyword catalog.
- Guaranteed fix of all 6 round-trip mismatches.
- Re-enabling `write-golden --all`.

## 2. Architecture

Unchanged honest pipeline:

```text
oracle → compile (typed + optional name) → validate
      → decompile via wording → strip recoverable text → compare
```

| Component | Change |
|---|---|
| `Ability::TriggeredAbility` (+ `ActivatedAbility` / `StaticAbility` when em-dash appears) | `name: Option<String>` |
| `Mode` | `name: Option<String>` |
| Trigger / landfall / generic parsers | Preserve ability-word prefix into `name` |
| Modal parser | `• Name — body` → `mode.name` |
| Spine / keyword stamping | Do **not** stamp ability words as `KeywordAbility`; only 702 (+ valued forms) |
| `wording.rs` | Emit keywords, mana, simple effects, expanded create; prefix `name` |
| `keywords-702.json` | Add missing CR keywords that currently leftover as `unknown_keyword` |
| Ops loop | corpus → `promote-set msh` → baseline ratchet |

**Honesty rule:** if `can_emit_ability` is true, compile must not stamp `oracleParagraph` (existing behavior). `name` is typed metadata, not recoverable English.

## 3. IR and wording detail

### Ability-word `name`

Example (Falcon-style):

```json
{
  "kind": "triggered_ability",
  "name": "Avian Telepathy",
  "when": { "event": "etb" },
  "effects": [ … ]
}
```

Modal mode example (Vision-style):

```json
{
  "kind": "mode",
  "name": "Technopathy",
  "effects": [{ "kind": "draw_cards", "amount": 1 }]
}
```

- Serde: camelCase `name`, omit when `None`.
- Emit: if `name` is `Some`, prefix `"{name} — "` before the ability / mode body.
- Scryfall may list the same string in `keywords`; spine must not also create `KeywordAbility { keyword: "avian_telepathy" }`.

### Emitters (wave 1 families)

1. Keyword lines / keyword abilities → CR titles (`Flying`, `Ward {2}`, …).
2. Typed mana activated abilities.
3. Spell / trigger effect sentences: draw, gain life, scry, surveil, put counters (existing), simple damage.
4. Create: `amount ≥ 1`, colorless, predefined Food / Treasure; keep existing haste + must-attack blueprint path.
5. Named abilities: compose (4) with `name` prefix when present.

### Leftover policy

- `unknown_keyword:*` only for true `KeywordAbility` nodes not in 702 / valued forms.
- Ability words live on `name`; they must not appear as keyword leftovers after spine fix.
- Keyword **actions** / token names wrongly present as `KeywordAbility` are fixed by catalog rules or by not stamping non-702 keywords from Scryfall that are not keyword-line abilities.

## 4. Implementation order

1. IR `name` + compile preserve + decompile prefix + unit tests (ability-word + modal mode).
2. Spine: ability words ≠ `KeywordAbility` leftovers.
3. `KeywordLine` / `KeywordAbility` emitters.
4. Mana + ETB / simple effect emitters.
5. Expanded create + 702 catalog gaps.
6. Run MSH corpus → `promote-set msh` → ratchet `fixtures/corpora/baselines/msh.json`.

Diagnostic helper (optional): `mtg-compiler-cli` `honest_hist` bin for fail-reason histograms during oleadas.

## 5. Testing

- Unit tests in `tests_unit/decompile/wording.rs` (and compile pattern tests) per family.
- One MSH harness (or promote an eligible) whose `game-line.json` includes `name` on a triggered ability.
- Full `cargo test -p mtg-compiler`; Alien Invasion golden must stay honest.
- Corpus metrics: report `honestOk` delta; never promote on `roundTripOk` alone.

## 6. Path beyond wave 1 (non-goals here)

Later oleadas (suggested): clause typing clusters → opaque creates/damage → ability-word bodies that still need effect parsers → remaining mismatches. Same promote/baseline loop.

## Non-goals

- 100% MSH in this single oleada.
- Changing the honest gate definition.
- Hardcoding a Marvel-only ability-word allowlist as the primary leftover strategy (prefer IR `name` + 702-only keyword stamping).
