# ObjectRef anaphora + MayPlay / counter-unless Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Type demonstrative anaphora on `ObjectRef` (`That`/`Those`/`The`), replace `MayPlayThatCard` with `MayPlay { what }`, and type counter-unless + We Say Thee Nay teamwork without keep-text filters.

**Architecture:** Extend `ObjectRef` with demonstrative kinds carrying an `ObjectMatch` tip; NP/`from_printed` close pure anaphors; extend `CounterSpell` with `what` + `unless_pays`; parse inverted “counter … instead if teamwork” into `IfCast { instead }`.

**Tech Stack:** Rust `mtg-compiler`, serde camelCase, CLI from `packages/rs`.

**Spec:** `docs/superpowers/specs/2026-08-15-objectref-anaphora-design.md`

## Global Constraints

- MSH `honestOk` / `goldenCount` must not drop.
- No `write-golden --all`; only touched slugs.
- Commit only if the user asks.
- Work from `packages/rs` for cargo/CLI.
- Avoid PowerShell `Set-Content` on Rust sources (UTF-8 corruption).

## File map

| Path | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/filter.rs` | `ObjectRef::{That,Those,The}`; `from_printed` / `emit_short` |
| `packages/rs/mtg-compiler/src/ir/effect.rs` | `MayPlay`; `CounterSpell { what, unless_pays }`; delete `MayPlayThatCard` |
| `packages/rs/mtg-compiler/src/np/parse.rs` | Close anaphor NPs; drop keep-text early-outs for `that card` / `this card` |
| `packages/rs/mtg-compiler/src/np/emit.rs` | Emit structured card/spell/creature; demonstrative emit lives on `ObjectRef` |
| `packages/rs/mtg-compiler/src/compile/effect_text/zone_effect.rs` | `try_counter` → `what` + `unless_pays` |
| `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` | `MayPlay`; return-to-bf `That`; WSTN inverted teamwork counter; `from_printed` callers |
| `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` + `joins.rs` | Emit / join updates |
| `packages/rs/mtg-compiler/src/honest.rs` / `opaque.rs` / `fixture_status.rs` | Match new shapes |
| Tests + goldens | Anchors in Task 4 |

---

### Task 1: IR — `ObjectRef` demonstratives + effect reshape

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`
- Fix compile errors at all `CounterSpell` / `MayPlayThatCard` construction sites (temporary stubs OK until Task 2–3)

**Interfaces:**
- Produces:
  - `ObjectRef::That { filter: ObjectMatch }` / `Those { … }` / `The { … }`
  - `ObjectRef::from_printed` recognizes pure anaphors (implementation can land fully in Task 2)
  - `Effect::MayPlay { what: ObjectRef, until_end_of_your_next_turn: bool }`
  - `Effect::CounterSpell { what: ObjectRef, unless_pays: Option<String>, text: Option<String> }`
  - Deletes `MayPlayThatCard`

- [ ] **Step 1: Extend `ObjectRef` in `filter.rs`**

```rust
pub enum ObjectRef {
    It,
    This,
    You,
    Target { filter: ObjectFilter },
    Filter { filter: ObjectFilter },
    That { filter: ObjectFilter },
    Those { filter: ObjectFilter },
    The { filter: ObjectFilter },
}
```

Update `emit_short` to return `None` for `That`/`Those`/`The` for now (Task 3 fills structural emit), or delegate to a small helper that formats demonstrative + `np::emit`.

Add helpers:

```rust
pub fn that_card() -> Self {
    Self::That {
        filter: ObjectMatch {
            kind: ObjectKind::Card,
            ..Default::default()
        },
    }
}
pub fn that_spell() -> Self { /* Spell */ }
pub fn that_creature() -> Self { /* Permanent + types creature */ }
```

- [ ] **Step 2: Reshape effects in `effect.rs`**

Replace:

```rust
CounterSpell {
    filter: ObjectFilter,
    text: Option<String>,
}
MayPlayThatCard {
    until_end_of_your_next_turn: bool,
}
```

With:

```rust
CounterSpell {
    what: ObjectRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unless_pays: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}
MayPlay {
    what: ObjectRef,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    until_end_of_your_next_turn: bool,
}
```

- [ ] **Step 3: Fix compile breakages**

Update every match arm / constructor: `CounterSpell { filter, .. }` → `what`; `MayPlayThatCard` → `MayPlay { what: ObjectRef::that_card(), .. }`. Prefer `ObjectRef::Target { filter: np::parse(...) }` where the old code had a bare filter NP.

- [ ] **Step 4: `cargo check -p mtg-compiler`**

Run: `cargo check -p mtg-compiler`  
Expected: success

- [ ] **Step 5: Commit only if user asked**

---

### Task 2: NP + `from_printed` anaphora

**Files:**
- Modify: `packages/rs/mtg-compiler/src/np/parse.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs` (`from_printed`)
- Modify: `packages/rs/mtg-compiler/src/np/emit.rs` (ensure `kind: Card` / `Spell` emit)
- Test: `packages/rs/mtg-compiler/src/np/parse.rs` (inline tests) and/or `tests_unit`

**Interfaces:**
- Consumes: `ObjectRef::{That,Those,The}`, `ObjectKind::{Card,Spell}`
- Produces: `np::parse("that card")` → structured match **without** `text`; `ObjectRef::from_printed("that card")` → `That { Card }`

- [ ] **Step 1: Write failing tests**

In `np/parse.rs` tests, replace `parse_that_card_stays_text` / `parse_this_card_stays_text`:

```rust
#[test]
fn parse_that_card_is_typed() {
    let f = parse("that card");
    assert!(matches!(f.kind, ObjectKind::Card));
    assert!(f.text.is_none());
}

#[test]
fn parse_that_creature_is_typed() {
    let f = parse("that creature");
    assert_eq!(f.characteristics.types, vec!["creature"]);
    assert!(f.text.is_none());
}

#[test]
fn parse_the_exiled_card_is_typed() {
    let f = parse("the exiled card");
    assert!(matches!(f.kind, ObjectKind::Card));
    assert_eq!(f.zone, Some(crate::ir::Zone::Exile));
    assert!(f.text.is_none());
}
```

Add ObjectRef tests (same file or `filter` unit module):

```rust
#[test]
fn from_printed_that_card() {
    assert!(matches!(
        ObjectRef::from_printed("that card"),
        ObjectRef::That { filter } if matches!(filter.kind, ObjectKind::Card) && filter.text.is_none()
    ));
}

#[test]
fn from_printed_those_cards() {
    assert!(matches!(ObjectRef::from_printed("those cards"), ObjectRef::Those { .. }));
}
```

- [ ] **Step 2: Run tests — expect FAIL**

Run: `cargo test -p mtg-compiler parse_that_card_is_typed -- --nocapture`  
Expected: FAIL (still keep-text) or compile if tests not wired yet

- [ ] **Step 3: Implement NP anaphor parse**

Remove `"that card"` / `"this card"` / similar from the early `filter_text` return list in `try_parse`.

Add before `filter_text` fallback (or at start of `try_parse`):

```rust
fn try_demonstrative(np: &str) -> Option<ObjectFilter> {
    let lower = np.to_ascii_lowercase();
    // strip leading that/those/the — caller decides ObjectRef kind;
    // here parse the noun tip only when used via np::parse on full phrase:
    // Prefer: parse full phrase into match used inside ObjectRef::from_printed.
    ...
}
```

Preferred split:
1. `np::parse` on **noun tip** (`card`, `creature`, `spell`, `exiled card`) for characteristics/kind/zone.
2. `ObjectRef::from_printed` strips demonstrative and builds `That`/`Those`/`The`/`This`.

Concrete `from_printed`:

```rust
pub fn from_printed(s: &str) -> Self {
    let t = s.trim();
    let lower = t.to_ascii_lowercase();
    match lower.as_str() {
        "it" => Self::It,
        "this" | "this card" | "this creature" | "this permanent" | "this land" => Self::This,
        "you" => Self::You,
        _ => {}
    }
    if let Some(rest) = lower.strip_prefix("that ") {
        return Self::That { filter: np_tip(rest, t) };
    }
    if let Some(rest) = lower.strip_prefix("those ") {
        return Self::Those { filter: np_tip(rest, t) };
    }
    if let Some(rest) = lower.strip_prefix("the ") {
        return Self::The { filter: np_tip(rest, t) };
    }
    Self::filter_text(t)
}

fn np_tip(rest_lower: &str, orig: &str) -> ObjectMatch {
    match rest_lower {
        "card" | "cards" => ObjectMatch { kind: ObjectKind::Card, ..Default::default() },
        "spell" | "spells" => ObjectMatch { kind: ObjectKind::Spell, ..Default::default() },
        "creature" | "creatures" => ObjectMatch {
            characteristics: Characteristics { types: vec!["creature".into()], ..Default::default() },
            ..Default::default()
        },
        "exiled card" => ObjectMatch {
            kind: ObjectKind::Card,
            zone: Some(Zone::Exile),
            ..Default::default()
        },
        _ => np::parse(orig), // may still be text
    }
}
```

Also make `np::parse("that card")` return the **same** structured tip (without demonstrative wrapper) **or** document that callers must use `from_printed` for full phrases. Spec wants no `text` on tipped sites — prefer `np::parse("that card")` → structured `Card` (strip demonstrative inside parse) so accidental `np::parse` still types.

- [ ] **Step 4: Run tests — expect PASS**

Run: `cargo test -p mtg-compiler parse_that_card_is_typed from_printed_that_card parse_the_exiled_card -- --nocapture`  
Expected: PASS

- [ ] **Step 5: Commit only if user asked**

---

### Task 3: Compile + decompile (MayPlay, counter-unless, WSTN, return)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/zone_effect.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/joins.rs`
- Modify: `packages/rs/mtg-compiler/src/honest.rs`, `opaque.rs`, `fixture_status.rs`
- Test: `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs`

**Interfaces:**
- Consumes: Task 1–2 types
- Produces: typed compile for return/may-play/counter/WSTN; structural emit

- [ ] **Step 1: Failing unit tests**

```rust
#[test]
fn return_that_card_is_objectref_that() {
    let fx = parse_effect_text(
        "return that card to the battlefield under its owner's control at the beginning of the next end step",
    );
    assert!(matches!(
        &fx[0],
        Effect::ReturnToBattlefield {
            what: ObjectRef::That { filter },
            at_next_end_step: true,
            ..
        } if matches!(filter.kind, ObjectKind::Card)
    ));
}

#[test]
fn may_play_that_card_typed() {
    let fx = parse_effect_text("Until the end of your next turn, you may play that card");
    assert!(matches!(
        &fx[0],
        Effect::MayPlay {
            what: ObjectRef::That { .. },
            until_end_of_your_next_turn: true,
        }
    ));
}

#[test]
fn counter_target_unless_pays() {
    let fx = parse_effect_text("Counter target spell unless its controller pays {2}");
    assert!(matches!(
        &fx[0],
        Effect::CounterSpell {
            unless_pays: Some(c),
            text: None,
            ..
        } if c == "{2}"
    ));
}

#[test]
fn counter_that_spell_teamwork_instead() {
    let fx = parse_effect_text(
        "Counter that spell unless its controller pays {4} instead if this spell was cast using teamwork",
    );
    assert!(matches!(
        &fx[0],
        Effect::IfCast {
            instead: true,
            text: None,
            effects,
            ..
        } if matches!(
            effects.as_slice(),
            [Effect::CounterSpell {
                what: ObjectRef::That { .. },
                unless_pays: Some(c),
                text: None,
            }] if c == "{4}"
        )
    ));
}
```

- [ ] **Step 2: Run — expect FAIL**

Run: `cargo test -p mtg-compiler return_that_card_is_objectref_that counter_target_unless_pays counter_that_spell_teamwork_instead -- --nocapture`

- [ ] **Step 3: Implement `try_counter`**

In `zone_effect.rs`:

```rust
pub(super) fn try_counter(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let text = text.trim().trim_end_matches('.');
    // Inverted teamwork — handled by caller / try_counter_teamwork_instead
    if lower.contains("instead if this spell was cast using teamwork") {
        return None;
    }
    let rest = lower.strip_prefix("counter ")?;
    let (head, unless_pays) = if let Some(i) = rest.find(" unless its controller pays ") {
        let mana = rest[i + " unless its controller pays ".len()..].trim();
        let mana = mana.trim_matches(|c| c == '.' || c == ',');
        (&rest[..i], Some(mana.to_string()))
    } else {
        (rest, None)
    };
    let what = ObjectRef::from_printed(/* orig slice matching head */);
    Some(Effect::CounterSpell {
        what,
        unless_pays,
        text: None,
    })
}
```

Wire **before** generic counter / after `search` early paths: new `try_counter_teamwork_instead` matching:

`counter … instead if this spell was cast using teamwork`

→ `IfCast { when: additional_paid("teamwork"), instead: true, effects: [CounterSpell{…}], text: None }`

Strip the trailing ` instead if this spell was cast using teamwork` before parsing the inner counter.

- [ ] **Step 4: MayPlay + return**

Replace `MayPlayThatCard` constructors with:

```rust
Effect::MayPlay {
    what: ObjectRef::that_card(),
    until_end_of_your_next_turn: true/false,
}
```

In `try_return_to_battlefield`, use `ObjectRef::from_printed(what)` (already) — ensure `what` string `"that card"` now types via Task 2.

- [ ] **Step 5: Decompile emit**

```rust
Effect::MayPlay { what, until_end_of_your_next_turn: true } => {
    Some(format!(
        "until the end of your next turn, you may play {}",
        emit_object_ref(what)?
    ))
}
Effect::CounterSpell { what, unless_pays, text } => {
    if let Some(t) = text.as_ref().filter(|s| !s.is_empty()) {
        return Some(t.trim().trim_end_matches('.').to_string());
    }
    let mut s = format!("counter {}", emit_object_ref(what)?);
    if let Some(m) = unless_pays {
        s.push_str(&format!(" unless its controller pays {m}"));
    }
    Some(s)
}
```

`emit_object_ref` for `That`/`Those`/`The`:

```rust
ObjectRef::That { filter } => Some(format!("that {}", np_filter(filter)?)),
ObjectRef::Those { filter } => Some(format!("those {}", np_filter(filter)?)),
ObjectRef::The { filter } => Some(format!("the {}", np_filter(filter)?)),
```

Ensure `np::emit` for `{ kind: Card }` → `"card"`; `{ Spell }` → `"spell"`; creature types → `"creature"`; `{ Card, zone: Exile }` → `"exiled card"`.

IfCast instead emit must round-trip WSTN (existing join path for `instead` — verify; extend if second clause was two bare counters).

Joins: `MayPlayThatCard` → `MayPlay`; keep exile+MayPlay.

- [ ] **Step 6: Honest / opaque / fixture_status**

- Match `MayPlay` like former `MayPlayThatCard`.
- `CounterSpell`: strip `text` when `unless_pays` closed and `what` has no residual text.
- `teamwork_effects_emit_complete`: treat typed `CounterSpell { text: None, .. }` as complete.

- [ ] **Step 7: Run unit tests — expect PASS**

Run: `cargo test -p mtg-compiler return_that_card may_play_that_card counter_target_unless counter_that_spell_teamwork -- --nocapture`  
Expected: PASS

- [ ] **Step 8: Commit only if user asked**

---

### Task 4: Goldens + baseline + spec ticks

**Slugs (discover + rewrite):**
- Return/anaphor: `s-h-i-e-l-d-flying-car`, `wiccan-rising-magician`, `the-mighty-thor-jane-foster`, `ares-god-of-war`
- MayPlay: `blazing-crescendo`, `crimson-operative`
- Counter/WSTN: `we-say-thee-nay`
- Other `that creature` / `that spell` / `this card` text sites from `rg` on `fixtures/cards/sets/msh`

```bash
rg -n '"text": "that |"text": "this card"' fixtures/cards/sets/msh
```

- [ ] **Step 1: Batch `write-golden` for each slug**

Run (from `packages/rs`):

```bash
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden <slug>
```

- [ ] **Step 2: Assert old shapes gone**

```bash
rg '"may_play_that_card"|"text": "that card"|"text": "that creature"|"text": "that spell"|"text": "this card"' fixtures/cards/sets/msh
```

Expected: no matches on rewritten anchors (Speedball `forWhat` / other non-ObjectRef fields out of scope unless trivial).

- [ ] **Step 3: Full verify**

```bash
cargo test -p mtg-compiler --tests
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- check-baseline msh
```

Expected: all tests pass; baseline `honestOk`/`goldenCount` unchanged or up.

- [ ] **Step 4: Tick success criteria** in `docs/superpowers/specs/2026-08-15-objectref-anaphora-design.md`

- [ ] **Step 5: Commit only if user asked**

---

## Plan self-review

**Spec coverage:** ObjectRef demonstratives → T1–T2; MayPlay → T1/T3; CounterSpell what+unless → T1/T3; WSTN IfCast → T3; return tip → T3; those/exiled unit tests → T2; goldens/baseline → T4.

**Placeholders:** None intentional.

**Type consistency:** `CounterSpell.what: ObjectRef`, `unless_pays: Option<String>`, `MayPlay.what: ObjectRef`, `ObjectRef::{That,Those,The} { filter: ObjectMatch }`.
