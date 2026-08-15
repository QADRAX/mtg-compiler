# ObjectRef anaphora + MayPlay / counter-unless — design

**Date:** 2026-08-15  
**Status:** Approved for spec (brainstorm: scope C, MayPlay B, contaminated C, approach 1)  
**Companions:**
- [ObjectMatch CR](./2026-08-15-object-match-cr-design.md) — who/what predicates; `text` escape
- [Shared operand tagging](./2026-08-14-shared-operand-tagging-design.md) — `ObjectRef` (`it` / `this` / `target` / `filter`)
- [Effect semantic CR wave 5](./2026-08-15-effect-semantic-cr-wave5-design.md) — tipped `ReturnToBattlefield.what` → `ObjectRef` (still `filter_text("that card")`)
- [Cast modifiers](./2026-08-15-cast-modifiers-design.md) — `IfCast` / `instead` / teamwork

## Problem

Wave 5 typed the *field* `ReturnToBattlefield.what: ObjectRef`, but anaphoric English still lands as:

```json
{ "kind": "filter", "filter": { "text": "that card" } }
```

`np::parse("that card")` is explicitly tested as keep-text. The same pattern appears for `that creature` / `that spell` / `this card` across MSH goldens. Separately, `MayPlayThatCard` hardcodes the anaphor into the effect kind, and `CounterSpell` swallows contaminated phrases (`that spell unless … if teamwork`) into `filter.text`.

Downstream analytics and ObjectMatch goals need **queryable anaphora**, not opaque strings.

## Goals

- Type pure demonstratives on `ObjectRef`: `that` / `those` / `the` (+ keep `it` / `this` / `you`).
- Parse `that card|creature|spell`, `those cards`, `the exiled card`, `this card` without `ObjectMatch.text`.
- Replace `MayPlayThatCard` with `MayPlay { what: ObjectRef, until_end_of_your_next_turn }`.
- Type counter-unless and We Say Thee Nay teamwork as `CounterSpell` + `IfCast { instead }` (no contaminated filter text).
- Preserve MSH `honestOk` / `goldenCount`.

## Non-goals

- Runtime resolution of which object “that” denotes.
- Full boolean ObjectMatch AST.
- Typing every corpus `unless` / `if` outside counter + teamwork MSH anchors.
- Renaming JSON `ObjectFilter` → `ObjectMatch` globally (Rust alias already exists).

## Decisions (locked)

| Choice | Lock |
|--------|------|
| Scope | Full anaphora family + `those` / `the exiled card` + MayPlay migration |
| Contaminated phrases | Force full typing (unless-pay + IfCast), not leave tails in `text` |
| IR home for demonstratives | New `ObjectRef` kinds (not `MatchContext.demonstrative`) |
| MayPlay | Generalize; delete `MayPlayThatCard` |
| Counter | Extend `CounterSpell` (no separate `CounterUnless` kind) |

## Approach: ObjectRef demonstratives

```rust
pub enum ObjectRef {
    It,
    This,
    You,
    Target { filter: ObjectMatch },
    Filter { filter: ObjectMatch },
    /// Printed “that …”
    That { filter: ObjectMatch },
    /// Printed “those …”
    Those { filter: ObjectMatch },
    /// Printed “the …” (“the exiled card”, …)
    The { filter: ObjectMatch },
}
```

### NP / `from_printed` mapping

| Printed | IR |
|---------|-----|
| `it` | `It` |
| `this` / `this card` / `this creature`… | `This` (source noun handled at emit when needed; no `Filter{text}` for bare `this card`) |
| `that card` | `That { kind: Card }` |
| `that creature` | `That { Permanent + types: [creature] }` |
| `that spell` | `That { kind: Spell }` |
| `those cards` | `Those { kind: Card }` |
| `the exiled card` | `The { kind: Card, zone: Exile }` |

`Filter { text }` remains only for non-anaphoric residuals (printed names, odd NPs).

### JSON (Flying Car `what`)

```json
{
  "kind": "that",
  "filter": { "kind": "card" }
}
```

## Effects

### `MayPlay` (replaces `MayPlayThatCard`)

```rust
MayPlay {
    what: ObjectRef,
    until_end_of_your_next_turn: bool,
}
```

MSH anchors: Blazing Crescendo, Crimson Operative → `what: That { Card }`.

### `CounterSpell`

```rust
CounterSpell {
    what: ObjectRef,                 // was `filter: ObjectMatch`
    unless_pays: Option<String>,     // "{2}" / "{4}"; None = unconditional
    text: Option<String>,            // residual only
}
```

| Printed | IR sketch |
|---------|-----------|
| `Counter target spell` | `what: Target { Spell }`, `unless_pays: None` |
| `Counter target spell unless its controller pays {2}` | same `what` + `unless_pays: "{2}"` |
| `Counter that spell unless … pays {4}` | `what: That { Spell }` + `unless_pays: "{4}"` |

**Field rename:** `filter` → `what` on `CounterSpell` (breaking for goldens; rewrite touched slugs only).

### We Say Thee Nay

1. `CounterSpell { what: Target{Spell}, unless_pays: "{2}" }`
2. `IfCast { when: additional_paid teamwork, instead: true, effects: [ CounterSpell { what: That{Spell}, unless_pays: "{4}" } ], text: None }`

“Instead” is the existing `IfCast.instead` flag; do not encode teamwork English inside `what`.

### `ReturnToBattlefield.what`

Already `ObjectRef`; compilers must emit `That { Card }` / `It`, not `filter_text("that card")`.

## Pipeline

| Layer | Change |
|-------|--------|
| `np::parse` | Close pure anaphor NPs; update/remove `parse_that_card_stays_text` |
| `ObjectRef::from_printed` / emit | Recognize `that`/`those`/`the` prefixes |
| `zone_effect::try_counter` | Parse unless-pays; refuse teamwork-tail into `what` |
| Spell / IfCast wiring | Second WSTN clause → `IfCast` + nested counter |
| Decompile + joins | MayPlay; counter-unless; exile+MayPlay; counter+IfCast |
| Honest strip | Clear `text` only when emit-complete |

## Worked examples

**S.H.I.E.L.D. Flying Car** — return:

```json
{
  "kind": "return_to_battlefield",
  "what": { "kind": "that", "filter": { "kind": "card" } },
  "atNextEndStep": true
}
```

**We Say Thee Nay** — sketch:

```json
"effects": [
  {
    "kind": "counter_spell",
    "what": { "kind": "target", "filter": { "kind": "spell" } },
    "unlessPays": "{2}"
  },
  {
    "kind": "if_cast",
    "when": { "kind": "additional_paid", "id": "teamwork" },
    "instead": true,
    "effects": [
      {
        "kind": "counter_spell",
        "what": { "kind": "that", "filter": { "kind": "spell" } },
        "unlessPays": "{4}"
      }
    ]
  }
]
```

## Success criteria

- [x] No `"text": "that card|that creature|that spell|this card"` on tipped ObjectRef/filter sites for rewritten MSH anchors.
- [x] No `"kind": "may_play_that_card"`; MayPlay carries typed `what`.
- [x] `we-say-thee-nay` counters have no keep-text; teamwork via `IfCast.instead`.
- [x] Unit tests cover `those cards` / `the exiled card` even without goldens.
- [x] `cargo test -p mtg-compiler --tests` green; `check-baseline msh` does not drop.

### Implementation notes (landed with this wave)

Beyond the locked shapes above, compile/emit also tipped:

- `Pump.on: ObjectRef` (was `filter: ObjectFilter`)
- `Untap.what: ObjectRef`
- `ReturnToHand.what: ObjectRef`
- `EffectTo::Ref { what: ObjectRef }` for grant subjects (`that creature`, `it`, `those creatures`, …)


| Risk | Mitigation |
|------|------------|
| Counter `filter`→`what` churn | Rewrite only counter / return / may-play / anaphor goldens |
| IfCast join emit drift | Round-trip WSTN before claiming honest |
| `this card` vs `This` emit | Prefer `This`; match oracle via existing source-noun emit rules |
| Scope creep into all unless-ifs | Non-goal: only counter + teamwork |

## Open choices (defaults)

1. **`the exiled card`:** `The { kind: Card, zone: Exile }` — locked.
2. **`CounterSpell` field name:** `what` (not keep `filter`) — locked.
3. **Mana tip for `unless_pays`:** `String` mana cost this wave; typed mana AST later.
