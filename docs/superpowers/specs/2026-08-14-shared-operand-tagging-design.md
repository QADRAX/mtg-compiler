# Shared operand tagging — design

**Date:** 2026-08-14  
**Status:** Approved  
**IR version:** `0.2.0` (breaking)

**Companion specs:**
- [Typed effect depth](./2026-08-14-typed-effect-depth-design.md) — first token/quantity/recipients oleada; **superseded** on goldens, `TokenAbility`, and `Quantity.for_each.filter`
- [GameLine tree](./2026-08-14-gameline-tree-design.md) — `token_blueprint` is `AsPermanent`
- [CR mapping](./2026-08-14-cr-mapping.md) — 603 triggers, 609 effects, 115 targets, 508 attack requirements, 111 tokens
- [Test strategy](./2026-08-14-test-strategy.md) — Layer A still 100% of `compileGolden: true`; this spec changes **which** fixtures are golden

## Problem

Alien Invasion compiles as a single `create_token` whose `with` clause is split on `,` / `and`. Quoted granted text and the following counter sentences become fake `keyword_ability` nodes. `typedRatio` is 1.000 while the tree is wrong.

The same class of bug exists on triggers: `when` is a 6-word slug (`begin_combat_your_turn`), not a 603 event.

`put_counters.on` is a string (`self` collapses both `it` and `this`). `for each` on Treasure is an `ObjectFilter` and cannot count counters. `TokenAbility` is keyword-only, so a token cannot carry the same `Ability[]` as `asPermanent`.

~40 `compileGolden` fixtures freeze that incomplete IR.

## Decisions locked

| Decision | Choice |
|---|---|
| Token shape | Same `AsPermanent` as the card (`kind: token_blueprint`, `state` + `abilities: Ability[]`). No `PlayLine`, no mana cost. Drop `TokenBlueprint` / `TokenAbility`. |
| Quoted grant | `"This token attacks each combat if able."` → `static_ability` + `restrictions: [{ kind: must_attack }]` (CR 508). Not a triggered ability, not a keyword. |
| Shared operands | `ObjectRef`, `Count`, `Quantity`, `Condition`, `Restriction`, `TriggerEvent` are used by **effects and triggered abilities**, not by `put_counters` alone. |
| CR placement | Event / intervening `if` / trigger restriction live on the **ability**. Quantity / `on` live on the **effect**. |
| `for each` | Quantity, not a condition. `Count` is `objects`+filter or `counters`+type+`ObjectRef`. |
| `then` | Not a node. Order of `effects[]` is the sequence (CR 608.2c). |
| `it` vs `this` | Distinct `ObjectRef` kinds. Do not emit `self`. |
| Goldens | **B.** Delete every existing `fixtures/cards/*/game-line.json`. Set `compileGolden: false` on those metas. Recreate goldens one card at a time. This oleada’s only golden is **Alien Invasion**. |
| Compatibility | Breaking JSON. No parallel `when` string, no `on: string`. Bump `irVersion` to `0.2.0`. |
| Decompile | No new wording emitters. Recover via `oracleParagraph` / `create_token.text`. |
| `typedRatio` | Unchanged. |
| Bulk goldens | Do **not** run `write-golden --all`. That would freeze today’s wrong trees again. |

## Success criterion

`canonicalize(compile(oracle))` equals `fixtures/cards/alien-invasion/game-line.json`.

A create/put/trigger in this oleada’s vocabulary is **typed** only if it matches the closed shapes below. Otherwise it is opaque (`parse.opaque_effect` or `clause`). Never stuff leftover English into `keyword_ability` or a `when` slug.

Corpus cards are not failed for opacity.

## 1. CR placement

| CR | IR home | Alien Invasion |
|---|---|---|
| 603.2 event | `triggered_ability.when` (`TriggerEvent`) | `{ event: begin_combat, player: you }` |
| 603.4 intervening if | `triggered_ability.condition` | omit (none) |
| Trigger restriction | `triggered_ability.restrictions` | omit on this card; `once_per_turn` when that sentence exists |
| 609 one-shot | `effects[]` | create + two put_counters |
| “for each …” | `quantity` + `Count` | invasion counters on `this` |
| 109 `it` / `this` | `ObjectRef` | token vs source enchantment |
| 115 target | `ObjectRef.kind = target` | not used on this card |
| 508 attacks if able | `Restriction.must_attack` on the **token’s** static ability | quoted grant |
| 111 token | nested `AsPermanent` `kind: token_blueprint` | Alien 1/1 R |

`Condition` (`if` / `as long as` / `HasCounter`) stays in IR. This card has none. Do not model `for each` as `Condition`.

## 2. Shared types

### 2.1 `ObjectRef`

```json
{ "kind": "it" }
{ "kind": "this" }
{ "kind": "you" }
{ "kind": "target", "filter": { "types": ["creature"], "controller": "you" } }
{ "kind": "filter", "filter": { /* ObjectFilter */ } }
```

| kind | Meaning |
|---|---|
| `it` | Anaphoric object from an earlier instruction on the same ability (the token just created) |
| `this` | Source object (“this enchantment”, “this creature”) |
| `you` | The controller as player |
| `target` | CR 115; `filter` required |
| `filter` | Non-targeted object set (`each` without “target”) |

Do not add `self`. Existing emitters that used `on: "self"` for “on this creature” / “on him” emit `{ kind: this }` when the oracle says *this* / the source, and `{ kind: it }` when the oracle says *it*.

`ObjectFilter` is unchanged (`types`, `subtypes`, `notSubtypes`, `controller`, `players`, `text`).

### 2.2 `Count` and `Quantity`

```json
{ "kind": "fixed", "amount": 1 }

{ "kind": "for_each", "count": {
    "kind": "objects",
    "filter": { "types": ["creature"], "subtypes": ["Villain"], "controller": "you" }
} }

{ "kind": "for_each", "count": {
    "kind": "counters",
    "counter": "invasion",
    "on": { "kind": "this" }
} }
```

`Quantity.for_each.filter` (0.1.0) is **removed**. Treasure “for each Villain you control” uses `count.objects`.

Counter names: `+1/+1`, `invasion`, `plan`, `shield`, `lore` (lowercase words except P/T).

### 2.3 `Restriction`

```json
{ "kind": "must_attack" }
{ "kind": "once_per_turn" }
```

`must_attack` = CR 508.1d requirement to attack each combat if able. No extra fields this oleada.

`once_per_turn` replaces `AbilityLimits.oncePerTurn` on triggered abilities. Stop emitting `limits.oncePerTurn`. `AbilityLimits` remains for activated `once` / `powerUp` only.

### 2.4 `TriggerEvent`

`triggered_ability.when` is an object, never a string.

```json
{ "event": "begin_combat", "player": "you" }
{ "event": "etb" }
{ "event": "dies", "filter": { "subtypes": ["Villain"], "controller": "you" } }
{ "event": "raw", "text": "red hulk is dealt damage" }
```

| Field | Rule |
|---|---|
| `event` | Closed token when known (`begin_combat`, `etb`, `dies`, `landfall`, `draw_second_card`, …). Else `raw`. |
| `player` | Optional. Whose turn / who draws. `you` for “on your turn”. |
| `filter` | Optional. Objects involved in the event. Same `ObjectFilter`. |
| `text` | Required iff `event` is `raw`. The chunk after when/whenever/at, not a 6-word slug. |

This oleada **must** emit `{ event: begin_combat, player: you }` for “At the beginning of combat on your turn”. Other patterns that today emit slugs switch to a known `event` token when the prefix is already special-cased, otherwise `{ event: raw, text }`. Never `begin_combat_your_turn`.

### 2.5 `Condition`

Unchanged (`has_counter`, `raw_condition`). Optional on `triggered_ability` (603.4) and `static_ability`. Alien Invasion omits it. Compilers may leave the field absent.

## 3. Effect and ability shapes

### 3.1 Recursive nest

`Effect` → `AsPermanent` → `Ability` → `Effect` is recursive. Rust stores `create_token.tokenBlueprint` as `Box<AsPermanent>` (serde-transparent: JSON is the object).

`AsPermanentKind` includes `as_permanent` and `token_blueprint` (schema already listed both). Card play lines keep `kind: as_permanent`. Tokens keep `kind: token_blueprint`.

Predefined 111.10: `predefined: "treasure"`. Omit `state` and `abilities`. Schema: `state` is required unless `predefined` is present.

### 3.2 `CreateToken`

```json
{
  "kind": "create_token",
  "text": "create a 1/1 red Alien creature token with haste and \"This token attacks each combat if able.\"",
  "quantity": { "kind": "fixed", "amount": 1 },
  "tokenBlueprint": {
    "kind": "token_blueprint",
    "state": {
      "name": "Alien",
      "supertypes": [],
      "types": ["creature"],
      "subtypes": ["Alien"],
      "power": "1",
      "toughness": "1",
      "colors": ["R"],
      "keywords": ["haste"]
    },
    "abilities": [
      { "kind": "keyword_ability", "keyword": "haste" },
      {
        "kind": "static_ability",
        "restrictions": [{ "kind": "must_attack" }],
        "oracleParagraph": "This token attacks each combat if able."
      }
    ]
  }
}
```

`state.keywords` lists only real 702 keywords (catalog `catalogs/keywords-702.json`). Quoted grants are abilities, not keywords.

`with` closes only if every part is (a) a catalog keyword or (b) a quoted grant this oleada knows (`This token attacks each combat if able`, optional surrounding quotes/period). Otherwise the whole create stays `{ kind: create_token, text }` with no blueprint (`parse.opaque_effect`).

### 3.3 `PutCounters`

```json
{
  "kind": "put_counters",
  "counter": "+1/+1",
  "on": { "kind": "it" },
  "quantity": {
    "kind": "for_each",
    "count": { "kind": "counters", "counter": "invasion", "on": { "kind": "this" } }
  }
}
```

```json
{
  "kind": "put_counters",
  "counter": "invasion",
  "on": { "kind": "this" },
  "quantity": { "kind": "fixed", "amount": 1 }
}
```

`amount: i64` is **removed**. Always `quantity`.

Typed iff `counter` is known **and** `on` is a closed `ObjectRef` **and** `quantity` is closed. Otherwise emit `clause`, never `put_counters` with a leftover string.

“put a +1/+1 counter on target creature you control” → `on: { kind: target, filter: { types: ["creature"], controller: "you" } }`, `quantity: { kind: fixed, amount: 1 }`.

### 3.4 Triggered ability

```json
{
  "kind": "triggered_ability",
  "when": { "event": "begin_combat", "player": "you" },
  "effects": [ /* create_token, put +1/+1 for_each, put invasion */ ],
  "oracleParagraph": "At the beginning of combat on your turn, …"
}
```

Optional `condition`, `restrictions`, `modal`, and empty `effects` on static abilities are omitted (`skip_serializing_if`). `when` is required on Alien Invasion; patterns that today pass `when: null` keep omitting it until rewritten (no golden).

“This ability triggers only once each turn” → `restrictions: [{ kind: once_per_turn }]`, stripped from the payoff before effect parse (same as today’s strip, different IR field).

## 4. Compile

No card-specific Alien Invasion pattern.

### 4.1 Quote-aware instruction split

`parse_effect_text` splits the payoff into instructions **outside double quotes**, then parses each chunk:

- Sentence `. ` (period+space or period at end) not inside `"…"`
- `, then ` / ` then ` not inside `"…"`

Alien Invasion payoff becomes the three chunks in §3.2–3.3. The period inside `"This token attacks each combat if able."` does **not** split.

Do not try the entire payoff as one `create` first if that would swallow later sentences. Split first, then `try_one` per chunk.

### 4.2 `with` on custom tokens

After `creature token(s)`:

- Optional `with` list: split on `,` / `and` **outside quotes**
- Bare words: must be a keywords-702 slug (lowercase). Else fail the structured create
- Quoted span: only the must-attack grant this oleada; else fail the structured create

Keyword `haste` → both `state.keywords` and `keyword_ability`.

### 4.3 Triggers

`begin_combat` pattern and generic when/whenever/at emit `TriggerEvent`, not slugs.

Generic `when_slug` (first 6 words, underscores) is **deleted**. Unknown events use `{ event: raw, text }`.

### 4.4 Honesty

Post-pass `parse.opaque_effect` when:

| Shape | Opaque when |
|---|---|
| `create_token` | no `tokenBlueprint`, or blueprint abilities include a non-catalog keyword string |
| `put_counters` | do not emit this kind unless `on` + `quantity` closed; else `clause` |
| `triggered_ability` | `{ event: raw }` is honest, not `opaque_effect`. Paragraph has “triggers only once each turn” and `restrictions` lacks `once_per_turn` → opaque |

Fake keywords in a blueprint are a compiler bug, not a valid tree.

## 5. Target tree (Alien Invasion)

```
GameLine Alien Invasion
└── playLines[0] cast {1}{R}{R}{G}
    └── as_permanent
        ├── state Alien Invasion · enchantment · GR
        └── abilities
            └── triggered_ability when=begin_combat player=you
                ├── create_token ×1
                │   └── token_blueprint
                │       ├── state Alien · creature — Alien · 1/1 R · haste
                │       └── abilities
                │           ├── keyword_ability haste
                │           └── static_ability restrictions=must_attack
                ├── put_counters +1/+1 on=it for_each counters=invasion on=this
                └── put_counters invasion on=this ×1
```

## 6. Fixtures and tests

1. Delete all `fixtures/cards/*/game-line.json`.
2. Set `compileGolden: false` on every existing `meta.json` that had it true.
3. Add `fixtures/cards/alien-invasion/` with `oracle.json` (from the MSH report oracle), `meta.json` (`compileGolden: true`, `roundTrip: strict`), and `game-line.json` matching §5.
4. Point `validate_*_fixture` at Alien Invasion, not Captain America.
5. Rewrite unit tests that construct `PutCounters`, `TriggeredAbility.when`, `TokenAbility`, or `Quantity::ForEach { filter }` to the 0.2.0 types.
6. `golden_harnesses_compile_equal_game_line` still requires `checked > 0` (Alien Invasion satisfies it).
7. Round-trip tests that only read `oracle.json` (Shock, Plains, Grizzly Bears) stay.
8. Update `fixtures/harness-index.json` for the new slug; drop `compileGolden` harness maps that pointed at deleted game-lines as goldens.
9. Tree markdown: nest token `asPermanent` abilities; label `ObjectRef`, `Count`, `TriggerEvent`, `must_attack`.

## 7. Out of scope

- Re-golden any other card
- Intervening-if parse (field exists; no template this oleada)
- Resolving `it` to an effect index / link group (607)
- Envelope struct wrapping every `Effect` variant (`condition`/`restriction` on all verbs)
- `Effect::MustAttack` (it is a restriction, not a 609 effect)
- Decompile from structured operands
- Changing `typedRatio`
- Damage `recipients` migration onto `ObjectRef` (already typed)

## 8. Schema / version

- `IR_VERSION` and schema `irVersion` const → `0.2.0`
- `tokenBlueprint` already `$ref` `AsPermanent`; add `predefined`, `restrictions` on abilities, `TriggerEvent`, `ObjectRef`, `Count`
- `additionalProperties` stays true on nested ability/effect objects where it already is
