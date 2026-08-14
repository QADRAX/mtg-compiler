# Typed effect depth — design

**Date:** 2026-08-14  
**Status:** Approved  
**IR version:** `0.1.0` (additive fields only)

**Companion specs:**
- [GameLine tree](./2026-08-14-gameline-tree-design.md) — `token_blueprint`, saga+tokens example
- [CR mapping](./2026-08-14-cr-mapping.md) — 111.10 predefined tokens, 115 targets
- [Honest oracle round-trip](./2026-08-14-honest-oracle-round-trip-design.md) — pipeline pass ≠ understanding
- [Test strategy](./2026-08-14-test-strategy.md) — Layer A goldens, diagnostics taxonomy
- [MSH corpus](./2026-08-14-msh-corpus-layer-b-design.md) — `gaps-topk`, report artifacts

## Problem

The compiler tags the **verb** (`create_token`, `damage`, `triggered_ability`) and then stores the rest as opaque `text`. Coverage and round-trip can both look green while the tree does not know:

- token type / subtype / P/T / colors / keywords
- `for each …` quantity
- `each` recipients vs CR 115 targets
- “This ability triggers only once each turn”

Example today (`Avengers: Under Siege`): chapter I is `create_token { text }`; chapter II is `damage` whose `targets[0].filter.text` is the whole sentence (and is **not** a target); chapter III is another opaque create.

## Decisions locked

| Decision | Choice |
|---|---|
| Honesty vs pipeline | Round-trip corpus stays a pipeline gate. Depth is a **separate** signal. |
| Quality gate | Layer A `compileGolden` 100% green. Raise the bar **per fixture**, not by failing every opaque card. |
| IR shape | Nested `tokenBlueprint` (reuse permanent `state` + `abilities`) + shared `ObjectFilter` + `recipients` + `limits.oncePerTurn`. |
| Opaque leftover | Keep current JSON shape (`create_token.text`, damage `filter.text`). Emit `parse.opaque_effect`. |
| First goldens | `avengers-under-siege` (upgrade) + `ant-man-colony-commander` (new). `shock` unchanged. |
| Decompile | No new wording emitters. Recover via `oracleParagraph` / `create_token.text`. |
| `typedRatio` | Unchanged this oleada. |

## Success criterion

A **golden** passes iff `canonicalize(compile(oracle))` equals its `game-line.json` (diagnostics/coverage ignored, as today).

A **compiled effect** in this oleada’s vocabulary is **typed** iff it matches the closed shapes below. Otherwise it is **opaque** and must be detectable.

A **corpus card** is not failed for opacity. Reports must count and rank opaques so the next golden can be chosen.

## 1. IR vocabulary

Additive fields; `skip_serializing_if` empty/none so un-upgraded goldens keep matching until a pattern actually emits the new shape.

### 1.1 `ObjectFilter`

Shared predicate for `for each`, `each` recipients, and later trigger filters.

| Field | Meaning |
|---|---|
| `types[]` | `creature`, … |
| `subtypes[]` | `Villain`, `Insect`, … |
| `notSubtypes[]` | `non-Villain` → `["Villain"]` |
| `controller` | `you` \| `opponent` (omit = any) |
| `players` | `opponents` \| `you` — player-as-object, not a creature filter |
| `text` | leftover inside the filter (opaque fragment) |

### 1.2 `Quantity`

```json
{ "kind": "fixed", "amount": 2 }
{ "kind": "for_each", "filter": { "types": ["creature"], "subtypes": ["Villain"], "controller": "you" } }
```

`a` / `one` / omitted article → `amount: 1`. `two` → 2. Words not in the small table stay opaque (do not guess).

### 1.3 `tokenBlueprint`

Aligns with existing schema (`Effect.tokenBlueprint` → permanent-shaped object). `kind` is `token_blueprint`.

| Field | Custom token | Predefined (111.10) |
|---|---|---|
| `kind` | `token_blueprint` | `token_blueprint` |
| `predefined` | omit | slug, e.g. `treasure` |
| `state` | required (`ObjectState`) | omit |
| `abilities` | keyword abilities granted by “with …” | omit |

Unnamed creature token: `state.name` = primary creature type/subtype used as the name (`Villain`, `Insect`). P/T stay strings (`"2"` / `"1"`). Colors WUBRG letters.

Catalog: `catalogs/predefined-tokens.json`. This oleada requires **`treasure`**. Compile stores the slug only; it does **not** expand reminder abilities onto the tree (that would break decompile wording).

### 1.4 `Effect::CreateToken`

```json
{
  "kind": "create_token",
  "text": "Create two 2/1 black Villain creature tokens with menace",
  "quantity": { "kind": "fixed", "amount": 2 },
  "tokenBlueprint": {
    "kind": "token_blueprint",
    "state": {
      "name": "Villain",
      "supertypes": [],
      "types": ["creature"],
      "subtypes": ["Villain"],
      "power": "2",
      "toughness": "1",
      "colors": ["B"],
      "keywords": ["menace"]
    },
    "abilities": [{ "kind": "keyword_ability", "keyword": "menace" }]
  }
}
```

Treasure chapter:

```json
{
  "kind": "create_token",
  "text": "Create a Treasure token for each Villain you control",
  "quantity": {
    "kind": "for_each",
    "filter": {
      "types": ["creature"],
      "subtypes": ["Villain"],
      "controller": "you"
    }
  },
  "tokenBlueprint": { "kind": "token_blueprint", "predefined": "treasure" }
}
```

`text` remains for decompile. Gameplay truth is `quantity` + `tokenBlueprint`. Opaque form is `{ "kind": "create_token", "text": "…" }` only.

### 1.5 `Effect::Damage` — targets vs recipients

CR 115: “any target” / “target creature” are **targets**. “each non-Villain creature” and “each opponent” are **not**.

| Field | When |
|---|---|
| `targets[]` | CR 115 (Shock: `filter.anyTarget`) |
| `recipients[]` | non-targeted: `each` + `ObjectFilter` |

Avengers II:

```json
{
  "kind": "damage",
  "amount": 2,
  "recipients": [
    { "kind": "each", "filter": { "types": ["creature"], "notSubtypes": ["Villain"] } },
    { "kind": "each", "filter": { "players": "opponents" } }
  ]
}
```

Do not put that sentence in `targets[].filter.text` once the pattern closes. Until it closes, keep today’s shape and mark opaque.

### 1.6 Trigger `limits.oncePerTurn`

`AbilityLimits` already exists (`once`, `powerUp`). Add `oncePerTurn`.

Ant-Man second trigger: `limits: { "oncePerTurn": true }`. The `when` slug is unchanged. The restriction sentence stays in `oracleParagraph` for round-trip.

## 2. Honesty (what is “unknown”)

An effect/ability is **opaque** when:

| Shape | Opaque when |
|---|---|
| `create_token` | no `tokenBlueprint` |
| `damage` | not `anyTarget`, and no typed `recipients` |
| `triggered_ability` | paragraph contains “triggers only once each turn” (case-insensitive) and `limits.oncePerTurn` is absent |
| `clause` | counted separately (`withClause`), not as `opaque_effect` |

Diagnostic (existing schema family, new code):

```json
{
  "code": "parse.opaque_effect",
  "severity": "warning",
  "oracleKey": "…",
  "path": "playLines[0].asPermanent.abilities[n].effects[m]",
  "message": "Effect kind tagged but payload not typed",
  "snippet": "Create two 2/1 black Villain…"
}
```

Emit from a **post-pass** over the compiled graph (not only inside each parser), so saga / generic trigger / wrap_unmatched all get the same radar.

Layer A equality **ignores** `diagnostics` and `coverage`. Emitting warnings does not fail goldens.

There is **no** CI gate “zero opaques on the whole corpus” or “zero opaques on every golden”. Un-upgraded goldens may still contain opaque `create_token`.

## 3. Tests (Layer A gate)

TDD order:

1. Additive schema + Rust types + `predefined-tokens.json`.
2. Author expected trees (tests fail).
3. Patterns until compile matches.
4. If another `compileGolden` output changes, update that fixture in the same change. Suite stays 100% green.

| Fixture | Role |
|---|---|
| `avengers-under-siege` | Upgrade `game-line.json` to the three chapter trees in §1. Keep `compileGolden` + `roundTrip: strict`. |
| `ant-man-colony-commander` | New fixture, same gates. Insect 1/1 green + `limits.oncePerTurn` on the counter trigger. First trigger may remain `clause` if still untyped. |
| `shock` | Unchanged (`damage` + `anyTarget`). |

`harnessFor` additions: `effect.create_token` (blueprint), `effect.damage_each`, `ability.trigger_once_per_turn`.

Unit tests on `parse_effect_text` (and trigger limit stripping) for those three templates, in addition to card goldens.

If a generic token parser also closes another existing golden (e.g. another 1/1 token), **raise that golden too** in the same change.

## 4. Compile

No card-specific pattern. `saga_chapter` and `triggered_generic` already call `parse_effect_text`.

`parse_effect_text`:

- `create …` → structured **only if** quantity + blueprint both close (custom `N P/T color subtype type tokens with keywords`, or predefined `a Treasure token` + optional `for each …`). Else `{ kind, text }`.
- `deals N damage to any target` → existing Shock path.
- `deals N damage to each A and each B` → `recipients`. If A/B cannot be typed, leave today’s opaque damage.
- Other verbs unchanged.

Triggers: strip `This ability triggers only once each turn` from the payoff before effect parse; set `limits.oncePerTurn`. If the phrase remains on the ability and limits are missing, the post-pass flags it.

## 5. Corpus (Layer B radar)

Not a pass/fail gate. Add:

- `summary` / `summary.json` totals: `withOpaqueEffect` (same style as `withClause`)
- `gaps-topk.md`: ranked opaque snippets (`Create a …`, `deals N damage to each…`, `triggers only once…`)
- per-card tree markdown: flag `opaque` next to `clause`

Do not recompute `typedRatio` this oleada (MSH baseline 0.991 stays comparable).

## 6. Out of scope

- “Create a Food token **or** a Treasure token”
- Intervening-if (`When …, if …`)
- Synthesizing Oracle from blueprint fields
- Typed destroy/exile filters
- Named/legendary tokens, “tokens that are copies of”, emblems
- Expanding 111.10 reminder abilities onto the tree
- Global “zero opaque” CI on corpus or on all goldens

## Spec self-review

- No placeholders. Field names locked to existing schema (`tokenBlueprint`, not a sibling `token` key).
- Pipeline honesty (round-trip) and effect honesty (opaque) are distinct; goldens are the only depth gate.
- Scope is one oleada: three templates + radar, two fixtures.
- “Opaque create_token” means missing `tokenBlueprint`, even if `text` is present.
