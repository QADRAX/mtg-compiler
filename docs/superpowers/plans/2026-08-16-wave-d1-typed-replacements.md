# Wave D1 — Typed Replacements Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace `ReplacementEffect.when: String` with typed `ReplacementEvent`, add `choices: Vec<ReplacementChoice>` for 614.12, migrate peels/emit/goldens, bump IR to `0.8.0`.

**Architecture:** Migrate-in-place on `Ability::ReplacementEffect`. Dedicated `ReplacementEvent` (not `TriggerPred`). MSH peels emit `EntersBattlefield { Source }` + empty `choices`. Big-bang delete of `when: String`.

**Tech Stack:** Rust `mtg-compiler`, serde JSON goldens, MSH `promote-set` / `check-baseline`.

**Specs:**
- [`docs/superpowers/specs/2026-08-16-wave-d1-typed-replacements-design.md`](../specs/2026-08-16-wave-d1-typed-replacements-design.md)
- [`docs/superpowers/specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md`](../specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md) — Wave D1 sketch

## Global Constraints

- Dedicated `ReplacementEvent` — **not** reuse `TriggerPred` as `ReplacementEffect.when`
- `ReplacementChoice` shape in IR; MSH peels leave `choices` empty (no invent 614.12 English peels)
- `Unknown` / gap markers — **no** English payload
- Bullseye activated `dealer: Filter {}` untouched (Wave E / H5)
- M.O.D.O.K. opponents-control static untouched (Wave E)
- Do not type UseLine / modal choose / delayed library (D2)
- Do not migrate `AddMana.spend_only` / mana AST (E/F)
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Release build before promote-set / corpus
- Pre-wave closedOk baseline **113** — document if Unknown forces a drop
- IR bump **0.8.0** at end (Task 4)

---

## File map

| File | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/replacement.rs` | **Create** — `ReplacementEvent`, `ReplacementChoice` |
| `packages/rs/mtg-compiler/src/ir/ability.rs` | `ReplacementEffect { when, choices, effects }`; helpers |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | Re-export new types |
| `packages/rs/mtg-compiler/src/compile/patterns/enters_tapped.rs` | Typed `when` + empty `choices` |
| `packages/rs/mtg-compiler/src/compile/patterns/enters_with_counters.rs` | Same |
| `packages/rs/mtg-compiler/src/decompile/wording/mod.rs` | Match `EntersBattlefield` instead of `when == "enters"` |
| `packages/rs/mtg-compiler/src/fixture_status.rs` | Walk `when` unknowns / subjects |
| `packages/rs/mtg-compiler/src/compile/opaque.rs` | Match arms if needed |
| `packages/rs/mtg-compiler/src/ir/game_line.rs` | `IR_VERSION = "0.8.0"` (Task 4) |
| `schema/game-line.schema.json` | `irVersion` 0.8.0 |
| `packages/rs/mtg-compiler/tests_unit/ir/replacement.rs` | Serde roundtrips |
| `packages/rs/mtg-compiler/tests_unit/compile/patterns/enters_tapped.rs` | Assert typed `when` |
| `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs` | Emit with typed `when` |
| `fixtures/cards/sets/msh/**/game-line.json` | Typed replacement `when` via promote |

---

### Task 1: IR — `ReplacementEvent` / `ReplacementChoice` + ability field change

**Files:**
- Create: `packages/rs/mtg-compiler/src/ir/replacement.rs`
- Create: `packages/rs/mtg-compiler/tests_unit/ir/replacement.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/ability.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`
- Modify: `packages/rs/mtg-compiler/src/fixture_status.rs` (walk new `when`)
- Modify: any compile-breaking call sites temporarily with typed `when` so `cargo check` works (peels/tests that construct `ReplacementEffect`) — prefer finishing peels in Task 2 if the tree still builds via helpers only; **must** update every `when: "enters".into()` to compile.

**Interfaces:**
- Produces:
  - `enum ReplacementEvent { EntersBattlefield { who: EventSubject }, Unknown }`
  - `enum ReplacementChoice { Color, CreatureType { type_name: String }, Unknown }`
  - `Ability::ReplacementEffect { when: ReplacementEvent, choices: Vec<ReplacementChoice>, effects: Vec<Effect> }`
  - Helpers on `Ability`:
    - `fn enters_tapped_replacement() -> Ability`
    - `fn enters_with_counters_replacement(counter: impl Into<String>, on: ObjectRef, n: i64) -> Ability` (or equivalent using existing `Effect::put_n_counters`)
- Serde: `tag = "kind"`, `rename_all = "snake_case"`, `rename_all_fields = "camelCase"` (match other IR enums)
- `choices`: `#[serde(default, skip_serializing_if = "Vec::is_empty")]`

- [ ] **Step 1: Failing serde test**

Create `packages/rs/mtg-compiler/tests_unit/ir/replacement.rs`:

```rust
use crate::ir::*;

#[test]
fn enters_battlefield_replacement_roundtrips() {
    let ab = Ability::ReplacementEffect {
        when: ReplacementEvent::EntersBattlefield {
            who: EventSubject::source(),
        },
        choices: vec![],
        effects: vec![Effect::EntersTapped],
    };
    let v = serde_json::to_value(&ab).unwrap();
    assert_eq!(v["kind"], "replacement_effect");
    assert_eq!(v["when"]["kind"], "enters_battlefield");
    assert_eq!(v["when"]["who"]["kind"], "ref");
    assert_eq!(v["when"]["who"]["object"]["kind"], "source");
    assert!(v.get("choices").is_none());
    let back: Ability = serde_json::from_value(v).unwrap();
    assert_eq!(back, ab);
}

#[test]
fn replacement_choice_color_roundtrips() {
    let ab = Ability::ReplacementEffect {
        when: ReplacementEvent::EntersBattlefield {
            who: EventSubject::source(),
        },
        choices: vec![ReplacementChoice::Color],
        effects: vec![Effect::EntersTapped],
    };
    let v = serde_json::to_value(&ab).unwrap();
    assert_eq!(v["choices"][0]["kind"], "color");
    let back: Ability = serde_json::from_value(v).unwrap();
    assert_eq!(back, ab);
}
```

Wire from `replacement.rs`:

```rust
#[cfg(test)]
#[path = "../../tests_unit/ir/replacement.rs"]
mod tests;
```

- [ ] **Step 2: Run test — expect FAIL** (types missing)

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml enters_battlefield_replacement_roundtrips -- --nocapture
```

Expected: compile error — `ReplacementEvent` / field type mismatch.

- [ ] **Step 3: Implement IR**

`packages/rs/mtg-compiler/src/ir/replacement.rs`:

```rust
//! Replacement events and 614.12 choice slots (CR 614).

use serde::{Deserialize, Serialize};

use crate::ir::trigger_pred::EventSubject;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum ReplacementEvent {
    EntersBattlefield { who: EventSubject },
    Unknown,
}

impl ReplacementEvent {
    pub fn enters_source() -> Self {
        Self::EntersBattlefield {
            who: EventSubject::source(),
        }
    }

    pub fn has_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum ReplacementChoice {
    Color,
    CreatureType { type_name: String },
    Unknown,
}
```

In `ability.rs`, change:

```rust
ReplacementEffect {
    when: ReplacementEvent,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    choices: Vec<ReplacementChoice>,
    effects: Vec<Effect>,
},
```

Add imports + helpers:

```rust
use crate::ir::replacement::{ReplacementChoice, ReplacementEvent};
use crate::ir::filter::ObjectRef; // if not already
use crate::ir::trigger_pred::EventSubject;

impl Ability {
    pub fn enters_tapped_replacement() -> Self {
        Self::ReplacementEffect {
            when: ReplacementEvent::enters_source(),
            choices: vec![],
            effects: vec![Effect::EntersTapped],
        }
    }

    pub fn enters_with_n_counters(counter: impl Into<String>, n: i64) -> Self {
        Self::ReplacementEffect {
            when: ReplacementEvent::enters_source(),
            choices: vec![],
            effects: vec![Effect::put_n_counters(counter, ObjectRef::source(), n)],
        }
    }
}
```

(`put_n_counters` — use the existing helper name in `effect.rs`; adjust if signature differs.)

Re-export from `mod.rs`:

```rust
mod replacement;
pub use replacement::{ReplacementChoice, ReplacementEvent};
```

Update every constructor that still uses `when: "enters".into()` so the crate compiles (peels + `tests_unit/decompile/wording.rs`). Prefer helpers:

```rust
Ability::enters_tapped_replacement()
// or
Ability::ReplacementEffect {
    when: ReplacementEvent::enters_source(),
    choices: vec![],
    effects: vec![...],
}
```

In `fixture_status.rs`, when walking `ReplacementEffect`, if `when.has_unknown()` push `"unknown"`; also `walk_event_subject` on `EntersBattlefield { who }`.

- [ ] **Step 4: PASS focused + lib subset**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml enters_battlefield_replacement_roundtrips -- --nocapture
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml replacement_choice_color_roundtrips -- --nocapture
```

Expected: both PASS.

- [ ] **Step 5: Commit**

```powershell
git add packages/rs/mtg-compiler/src/ir/replacement.rs packages/rs/mtg-compiler/src/ir/ability.rs packages/rs/mtg-compiler/src/ir/mod.rs packages/rs/mtg-compiler/src/fixture_status.rs packages/rs/mtg-compiler/tests_unit/ir/replacement.rs packages/rs/mtg-compiler/src/compile/patterns/enters_tapped.rs packages/rs/mtg-compiler/src/compile/patterns/enters_with_counters.rs packages/rs/mtg-compiler/tests_unit/decompile/wording.rs
git commit -m "feat(ir): ReplacementEvent + choices on ReplacementEffect"
```

(Include whatever other files you had to touch to compile.)

---

### Task 2: Compile peels — assert typed `when`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/enters_tapped.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/enters_with_counters.rs`
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/patterns/enters_tapped.rs`
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/patterns/enters_with_counters.rs` (create asserts if file only has soft checks)

**Interfaces:**
- Consumes: `Ability::enters_tapped_replacement()`, `ReplacementEvent::enters_source()`
- Peels must not write any string `"enters"`

- [ ] **Step 1: Failing / strengthen tests**

In `tests_unit/compile/patterns/enters_tapped.rs`, assert shape (adapt to existing harness):

```rust
#[test]
fn enters_tapped_uses_typed_replacement_event() {
    let abs = /* parse via existing try_parse / pattern harness for "This land enters tapped." */;
    match &abs[0] {
        Ability::ReplacementEffect { when, choices, effects } => {
            assert!(matches!(
                when,
                ReplacementEvent::EntersBattlefield {
                    who: EventSubject::Ref {
                        object: ObjectRef::Source
                    }
                }
            ));
            assert!(choices.is_empty());
            assert_eq!(effects.as_slice(), &[Effect::EntersTapped]);
        }
        other => panic!("{other:?}"),
    }
}
```

Mirror for enters-with-counters (Cap America–style phrase already covered by peel tests).

- [ ] **Step 2: Run — FAIL if peels still wrong**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml enters_tapped -- --nocapture
```

- [ ] **Step 3: Implement peels**

`enters_tapped.rs`:

```rust
Some(PatternMatch::abilities(
    "",
    vec![Ability::enters_tapped_replacement()],
))
```

`enters_with_counters.rs`:

```rust
Some(PatternMatch::abilities(
    "",
    vec![Ability::enters_with_n_counters(counter_kind, count)],
))
```

(Adjust helper args to match Task 1.)

- [ ] **Step 4: PASS**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml enters_tapped -- --nocapture
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml enters_with -- --nocapture
```

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(compile): typed ReplacementEvent in enters peels"
```

---

### Task 3: Emit — match typed `when`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/mod.rs`
- Modify: `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs`

**Interfaces:**
- Consumes: `ReplacementEvent::EntersBattlefield`
- Non-empty `choices` → emit `None` (honesty)
- `ReplacementEvent::Unknown` → emit `None`

- [ ] **Step 1: Update / add emit tests**

Replace any `when: "enters".into()` in `tests_unit/decompile/wording.rs` with typed `when`. Assert existing English still produced for tapped / counters.

Add:

```rust
#[test]
fn replacement_with_choices_does_not_emit() {
    let ab = Ability::ReplacementEffect {
        when: ReplacementEvent::enters_source(),
        choices: vec![ReplacementChoice::Color],
        effects: vec![Effect::EntersTapped],
    };
    // use existing emit_ability / wording helper
    assert!(emit_ability(&ab, &ctx).is_none());
}
```

- [ ] **Step 2: Run — FAIL on old `when == "enters"` match**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml -- decompile::wording -- --nocapture
```

- [ ] **Step 3: Implement emit arms**

Replace string guards with:

```rust
Ability::ReplacementEffect {
    when: ReplacementEvent::EntersBattlefield { .. },
    choices,
    effects,
    ..
} if choices.is_empty() && effects.as_slice() == [Effect::EntersTapped] => {
    let noun = source_noun(ctx);
    Some(format!("This {noun} enters tapped."))
}
Ability::ReplacementEffect {
    when: ReplacementEvent::EntersBattlefield { .. },
    choices,
    effects,
    ..
} if choices.is_empty() => emit_enters_with_counters(effects, ctx),
```

Do **not** emit when `choices` non-empty or `when` is `Unknown`.

- [ ] **Step 4: PASS decompile wording suite**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml -- decompile::wording -- --nocapture
```

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(decompile): emit typed ReplacementEvent enters patterns"
```

---

### Task 4: IR 0.8.0 + promote MSH + baseline + roadmap

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/game_line.rs` — `IR_VERSION = "0.8.0"`
- Modify: `schema/game-line.schema.json` — `"const": "0.8.0"`
- Modify: fixtures + `fixtures/corpora/baselines/msh.json` (via promote)
- Modify: `docs/superpowers/specs/2026-08-16-wave-d1-typed-replacements-design.md` — Status → Shipped
- Modify: `docs/superpowers/specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md` — D1 shipped notes

- [ ] **Step 1: Bump version** in `game_line.rs` + schema

- [ ] **Step 2: Release + promote + baseline**

```powershell
cargo build -p mtg-compiler-cli --release --bin mtg-compiler --manifest-path packages/rs/Cargo.toml
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- promote-set msh
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
```

Expected: `closedOk=113` `goldenCount=114` (or document drop). Spot-check one land golden: `when.kind == "enters_battlefield"`, no `"when": "enters"` string.

- [ ] **Step 3: Full lib tests**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
```

Expected: all PASS.

- [ ] **Step 4: Mark design Shipped; update roadmap D1 exit**

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(ir): 0.8.0 typed ReplacementEvent; promote MSH"
```

---

## Spec coverage

| Spec item | Task |
|-----------|------|
| `ReplacementEvent` + `Unknown` | 1 |
| `ReplacementChoice` (Color / CreatureType / Unknown) | 1 |
| `ReplacementEffect { when, choices, effects }` | 1 |
| Delete `when: String` | 1 |
| Peels enters_tapped / enters_with_counters | 2 |
| Emit typed enters patterns; choices → None | 3 |
| IR 0.8.0 + promote + baseline | 4 |
| No UseLine / modal / AddMana / Bullseye dealer | constraints |

## Out of scope reminders

- Do not change Bullseye activated `dealer: Filter {}`
- Do not implement 614.12 English peels
- Do not type UseLine or `Modal.choose`
- Do not expand `DelayedTrigger` beyond Wave C reflexive case
