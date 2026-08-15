# Activation Instructions (602.1b) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add typed `ActivationInstructions` on `ActivatedAbility` (timing / only-if / frequency) so wave-1 `Activate only…` Oracle no longer collapses to `Ability::Unknown`.

**Architecture:** New `ir/activation.rs` owns timing + frequency. `Condition` becomes compositional (`Atom|Or|And|Unknown`) like `EventExpr`, reusing `ObjectFilter` / `ObjectRef`. Compile parses trailing activate-only into `activation`; decompile emits it after the effect (602.1). Mana stays `ActivatedAbility` + `AddMana`.

**Tech Stack:** Rust `mtg-compiler`, serde JSON IR (stay `0.3.0` if Condition migration is dual-compatible; otherwise bump and rewrite goldens in Task 2), existing `Speed` / `StepOrPhase` / `TurnWhose`.

**Spec:** [`docs/superpowers/specs/2026-08-15-activation-instructions-design.md`](../specs/2026-08-15-activation-instructions-design.md)

## Global Constraints

- No English on activation / condition / frequency nodes (typed-only)
- Reuse `Speed`, `StepOrPhase`, `TurnWhose` — no parallel clock enums
- Instructions never stored inside `effects[]` or `AddMana.mana`
- Partial unknown → `Unknown` on that arm only; keep typed costs/effects
- Do not migrate `Restriction::OncePerTurn` this wave (share `Frequency` type only)
- Windows PowerShell: use `git commit -m "message"` (no bash heredoc)

---

## File map

| File | Role |
|------|------|
| `src/ir/activation.rs` | `ActivationTiming`, `Frequency`, `FreqWindow`, `ActivationInstructions` |
| `src/ir/condition.rs` | Compositional `Condition` + `CondPred` |
| `src/ir/filter.rs` | Add `Characteristics.supertypes` |
| `src/ir/ability.rs` | `ActivatedAbility.activation` |
| `src/ir/mod.rs` | Re-exports |
| `src/compile/activation.rs` (new) | Parse / emit English for wave-1 activate-only |
| `src/compile/patterns/mana_ability.rs` | Attach `activation` instead of Unknown |
| `src/compile/patterns/activated_generic.rs` | Same |
| `src/compile/patterns/transform_self.rs` | Same for `Activate only as a sorcery` |
| `src/decompile/wording/mod.rs` | Append activation wording after effect |
| `src/decompile/wording/static_grant.rs` + `game_time.rs` | Match new `Condition` shape |
| `tests_unit/ir/activation.rs`, `condition.rs` | Serde / helpers |
| `tests_unit/compile/patterns/mana_ability.rs` | Land template |
| Fixtures `sets/msh/*` goldens | Condition nest + closed lands |

---

### Task 1: IR — `activation.rs` + `ActivatedAbility.activation`

**Files:**
- Create: `packages/rs/mtg-compiler/src/ir/activation.rs`
- Create: `packages/rs/mtg-compiler/tests_unit/ir/activation.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/ability.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`

**Interfaces:**
- Produces: `ActivationTiming`, `FreqWindow`, `Frequency`, `ActivationInstructions`; field `ActivatedAbility.activation: Option<ActivationInstructions>`
- Consumes: `Speed`, `StepOrPhase`, `TurnWhose`, `Condition` (Task 2 may still be flat — use `Option<Condition>` placeholder; Task 2 rewrites Condition)

- [ ] **Step 1: Write failing serde tests**

Create `tests_unit/ir/activation.rs`:

```rust
use crate::ir::activation::{
    ActivationInstructions, ActivationTiming, FreqWindow, Frequency,
};
use crate::ir::{Speed, StepOrPhase, TurnWhose};

#[test]
fn as_sorcery_timing_roundtrips() {
    let a = ActivationInstructions {
        timing: Some(ActivationTiming::AsSpeed {
            speed: Speed::Sorcery,
        }),
        only_if: None,
        frequency: None,
    };
    let v = serde_json::to_value(&a).unwrap();
    assert_eq!(v["timing"]["kind"], "as_speed");
    assert_eq!(v["timing"]["speed"], "sorcery");
    let back: ActivationInstructions = serde_json::from_value(v).unwrap();
    assert_eq!(back, a);
}

#[test]
fn once_each_turn_frequency_roundtrips() {
    let f = Frequency::AtMost {
        n: 1,
        per: FreqWindow::Each {
            step: StepOrPhase::Turn,
            whose: TurnWhose::Active,
        },
    };
    let v = serde_json::to_value(&f).unwrap();
    assert_eq!(v["kind"], "at_most");
    assert_eq!(v["n"], 1);
    let back: Frequency = serde_json::from_value(v).unwrap();
    assert_eq!(back, f);
}

#[test]
fn during_your_turn_timing_roundtrips() {
    let t = ActivationTiming::During {
        step: StepOrPhase::Turn,
        whose: TurnWhose::You,
    };
    let v = serde_json::to_value(&t).unwrap();
    assert_eq!(v["kind"], "during");
    assert_eq!(v["whose"], "you");
    let back: ActivationTiming = serde_json::from_value(v).unwrap();
    assert_eq!(back, t);
}
```

Wire with `#[cfg(test)] #[path = "../../tests_unit/ir/activation.rs"]` at bottom of `activation.rs`.

- [ ] **Step 2: Run tests — expect compile/link failure**

Run: `cd packages/rs; cargo test -p mtg-compiler --lib activation -- --nocapture`  
Expected: FAIL (module / types missing)

- [ ] **Step 3: Implement types**

`src/ir/activation.rs`:

```rust
//! CR 602.1b activation instructions (not part of the effect).

use serde::{Deserialize, Serialize};

use crate::ir::condition::Condition;
use crate::ir::game_time::{StepOrPhase, TurnWhose};
use crate::ir::kinds::Speed;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivationInstructions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timing: Option<ActivationTiming>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_if: Option<Condition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frequency: Option<Frequency>,
}

impl ActivationInstructions {
    pub fn has_unknown(&self) -> bool {
        matches!(self.timing, Some(ActivationTiming::Unknown))
            || self.only_if.as_ref().is_some_and(|c| c.has_unknown())
            || self.frequency.as_ref().is_some_and(|f| f.has_unknown())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum ActivationTiming {
    AsSpeed { speed: Speed },
    During { step: StepOrPhase, whose: TurnWhose },
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Frequency {
    AtMost { n: u32, per: FreqWindow },
    And { parts: Vec<Frequency> },
    Unknown,
}

impl Frequency {
    pub fn once_each_turn() -> Self {
        Self::AtMost {
            n: 1,
            per: FreqWindow::Each {
                step: StepOrPhase::Turn,
                whose: TurnWhose::Active,
            },
        }
    }

    pub fn has_unknown(&self) -> bool {
        match self {
            Self::Unknown => true,
            Self::AtMost { per, .. } => per.has_unknown(),
            Self::And { parts } => parts.iter().any(|p| p.has_unknown()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum FreqWindow {
    Each { step: StepOrPhase, whose: TurnWhose },
    Game,
    ObjectLifetime,
    Unknown,
}

impl FreqWindow {
    pub fn has_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
            || matches!(
                self,
                Self::Each {
                    step: StepOrPhase::Unknown,
                    ..
                }
            )
    }
}
```

Add to `ActivatedAbility`:

```rust
#[serde(default, skip_serializing_if = "Option::is_none")]
pub activation: Option<crate::ir::activation::ActivationInstructions>,
```

Update every `Ability::ActivatedAbility { … }` construction site to include `activation: None` (compile will list them).

Export from `ir/mod.rs`.

- [ ] **Step 4: Run tests — expect PASS for activation serde**

Run: `cd packages/rs; cargo test -p mtg-compiler --lib activation -- --nocapture`  
Expected: PASS (full `--lib` may still fail until Task 2 if `Condition::has_unknown` missing — add stub `has_unknown() -> false` on current flat Condition in this task if needed)

- [ ] **Step 5: Commit**

```bash
git add packages/rs/mtg-compiler/src/ir/activation.rs packages/rs/mtg-compiler/src/ir/ability.rs packages/rs/mtg-compiler/src/ir/mod.rs packages/rs/mtg-compiler/tests_unit/ir/activation.rs packages/rs/mtg-compiler/src
git commit -m "feat(ir): ActivationInstructions on ActivatedAbility"
```

---

### Task 2: Compositional `Condition` + `Characteristics.supertypes`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/condition.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs` (`Characteristics.supertypes: Vec<String>`)
- Modify: all match sites listed in Interfaces
- Modify: goldens that embed flat conditions (e.g. `fixtures/cards/sets/msh/captain-america-super-soldier/game-line.json`)
- Create: `packages/rs/mtg-compiler/tests_unit/ir/condition.rs`

**Interfaces:**
- Consumes: `ObjectRef`, `ObjectFilter` / `ObjectMatch`
- Produces:
  - `Condition::{Atom, Or, And, Unknown}`
  - `CondPred::{EnteredThisTurn, Controls, HasCounter, OnBattlefield, LeavesBattlefield, HasCastThisTurn, Unknown}`
  - Helpers: `Condition::atom(pred)`, `Condition::or(parts)`, `has_unknown()`
  - `Characteristics.supertypes` (skip if empty)
  - **Delete** IR kinds: `ThisAuraLeavesBattlefield`, `ThisEnchantmentLeavesBattlefield`, `OpponentHasCastSpellThisTurn`

**Migration rule:** Prefer **breaking update of in-repo goldens** in this task (few Condition JSON sites). Keep `IR_VERSION` at `0.3.0` unless external consumers exist — document in commit body. Update every Rust match arm from flat `Condition::HasCounter { .. }` / aura/opponent shortcuts to `Condition::Atom { pred: CondPred::… }`. Map:
- “until this Aura/enchantment leaves…” → `LeavesBattlefield { This }` (emit noun from characteristics: subtype Aura before type enchantment — not CondPred forks)
- “opponent has cast a spell this turn” → `HasCastThisTurn { who: Opponent, spell: default }`
- `HasCounter.on: String` → `ObjectRef` (`This` for former `"self"`)

- [ ] **Step 1: Failing tests for Or / Controls / EnteredThisTurn**

```rust
use crate::ir::condition::{CondPred, Condition};
use crate::ir::filter::{Characteristics, ControllerRef, MatchContext, ObjectMatch};
use crate::ir::ObjectRef;

#[test]
fn or_entered_or_controls_basic_land() {
    let c = Condition::or(vec![
        Condition::atom(CondPred::EnteredThisTurn {
            who: ObjectRef::This,
        }),
        Condition::atom(CondPred::Controls {
            filter: ObjectMatch {
                characteristics: Characteristics {
                    types: vec!["land".into()],
                    supertypes: vec!["Basic".into()],
                    ..Default::default()
                },
                context: MatchContext {
                    controller: Some(ControllerRef::You),
                    ..Default::default()
                },
                ..Default::default()
            },
        }),
    ]);
    assert!(matches!(c, Condition::Or { .. }));
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["kind"], "or");
    assert_eq!(v["parts"][0]["kind"], "atom");
}
```

- [ ] **Step 2: Run — FAIL**

Run: `cd packages/rs; cargo test -p mtg-compiler --lib condition -- --nocapture`

- [ ] **Step 3: Implement Condition + CondPred; add `supertypes` to Characteristics; fix call sites**

`condition.rs` shape:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Condition {
    Atom { pred: CondPred },
    Or { parts: Vec<Condition> },
    And { parts: Vec<Condition> },
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum CondPred {
    EnteredThisTurn { who: ObjectRef },
    Controls { filter: ObjectFilter },
    HasCounter { counter: String, on: ObjectRef },
    OnBattlefield { who: ObjectRef },
    LeavesBattlefield { who: ObjectRef },
    HasCastThisTurn {
        who: PlayerSubject,
        #[serde(default)]
        spell: ObjectFilter,
    },
    Unknown,
}
```

Helpers (optional): `Condition::leaves_battlefield_this()`, `Condition::opponent_has_cast_spell_this_turn()` as thin wrappers over atoms — **not** separate serde kinds.

Update:
- `compile/patterns/static_as_long_as.rs` → `LeavesBattlefield` / `HasCastThisTurn`
- `compile/patterns/static_grant.rs`
- `compile/effect_text/continuous_effect.rs`
- `decompile/wording/static_grant.rs` — emit Leaves via `source_noun` (“this Aura” / “this enchantment”); HasCast via player subject
- `decompile/wording/effects.rs`
- `ir/game_time.rs` Span parse/emit AsLongAs arms
- `tests_unit/ir/game_time.rs`
- Fixture JSON: nest under `"kind":"atom","pred":{…}` with generic preds only

In `Characteristics`, add:

```rust
#[serde(default, skip_serializing_if = "Vec::is_empty")]
pub supertypes: Vec<String>,
```

and include in `is_empty()`.

- [ ] **Step 4: Run lib tests**

Run: `cd packages/rs; cargo test -p mtg-compiler --lib -- --nocapture`  
Expected: PASS (or only pre-existing failures unrelated — fix Condition breaks)

- [ ] **Step 5: Commit**

```bash
git commit -m "feat(ir): compositional Condition and Characteristics.supertypes"
```

---

### Task 3: Parse / emit activation English (shared module)

**Files:**
- Create: `packages/rs/mtg-compiler/src/compile/activation.rs`
- Create: `packages/rs/mtg-compiler/tests_unit/compile/activation.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/mod.rs` (`pub(crate) mod activation`)

**Interfaces:**
- Produces:
  - `parse_activate_only(text: &str) -> Option<ActivationInstructions>`
  - `emit_activate_only(act: &ActivationInstructions) -> Option<String>` (no leading period; starts with `Activate only…`)
- Consumes: Task 1–2 types; NP/`ObjectMatch` only as needed for Controls filters

Wave-1 strings (exact lower match after trim / trailing `.` strip):

| Input (after `Activate only`) | Output |
|-------------------------------|--------|
| `as a sorcery` | `timing: AsSpeed { Sorcery }` |
| `as an instant` | `timing: AsSpeed { Instant }` |
| `during your turn` | `timing: During { Turn, You }` |
| `once each turn` | `frequency: once_each_turn()` |
| `if this land entered this turn or if you control a basic land` | `only_if: Or[EnteredThisTurn{This}, Controls{basic land you}]` |
| `if you control a creature with toughness 4 or greater` | `only_if: Controls{creature toughness≥4 you}` |
| anything else | `None` from parse **or** instructions with `Unknown` arm — prefer **return `None`** so caller keeps prior Unknown behavior for unscoped templates; document in module docs |

Also support combined: `during your turn and only once each turn` → fill both timing + frequency (split on ` and only `).

- [ ] **Step 1: Failing unit tests** for each wave-1 row above (parse + emit round-trip for land Or and as-sorcery)

- [ ] **Step 2: Run — FAIL**

Run: `cd packages/rs; cargo test -p mtg-compiler --lib compile::activation -- --nocapture`

- [ ] **Step 3: Implement parse/emit**

Keep parsers small and literal; reuse `NumPred::Gte { n: 4 }` for Baxter.

Emit must produce:
- `Activate only as a sorcery`
- `Activate only if this land entered this turn or if you control a basic land.`
  (match Oracle capitalization; land phrase uses “this land”)

- [ ] **Step 4: Tests PASS**

- [ ] **Step 5: Commit**

```bash
git commit -m "feat(compile): parse/emit wave-1 Activate only instructions"
```

---

### Task 4: Wire `mana_ability` + `activated_generic` + transform

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/mana_ability.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/transform_self.rs`
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/patterns/mana_ability.rs`

**Interfaces:**
- Consumes: `compile::activation::parse_activate_only`
- Produces: `ActivatedAbility { …, activation: Some(…) }` when parse succeeds; if activate-only present but parse fails → keep `Ability::Unknown` (current behavior)

- [ ] **Step 1: Rewrite failing test** `parses_or_mana_with_activate_only` to expect `ActivatedAbility` with `AddMana` and `activation.only_if` Or (not Unknown)

```rust
#[test]
fn parses_or_mana_with_activate_only() {
    let text = "{T}: Add {B} or {R}. Activate only if this land entered this turn or if you control a basic land.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::ActivatedAbility {
            effects: Some(fx),
            activation: Some(act),
            ..
        } => {
            assert!(matches!(fx[0], Effect::AddMana { .. }));
            assert!(matches!(act.only_if, Some(Condition::Or { .. })));
        }
        other => panic!("expected activated with activation: {other:?}"),
    }
}
```

- [ ] **Step 2: Run — FAIL** (still Unknown)

- [ ] **Step 3: Implement**

In `mana_ability::try_parse`: when `timing` string present, call `parse_activate_only(&timing)`; on `Some(act)` set `activation: Some(act)` and return ActivatedAbility; on `None` keep Unknown.

In `activated_generic::parse_activated_line`: same — replace `if timing.is_some() { return Unknown }` with parse attach.

In `transform_self`: for `{cost}: Transform …. Activate only as a sorcery` path — parse effect TransformPermanent + activation AsSpeed instead of blanket Unknown when only the activate-only clause was the blocker (if transform effect itself still untyped, leave as-is; at minimum as-sorcery alone must not force Unknown when effect is `TransformPermanent`).

- [ ] **Step 4: Run pattern tests**

Run: `cd packages/rs; cargo test -p mtg-compiler --lib mana_ability activated_generic -- --nocapture`

- [ ] **Step 5: Commit**

```bash
git commit -m "feat(compile): attach ActivationInstructions instead of Unknown"
```

---

### Task 5: Decompile emit + `can_emit_ability`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/mod.rs` (ActivatedAbility arm)
- Modify: optional thin re-export of emit from `compile/activation.rs` or duplicate emit in `decompile/wording/activation.rs` — **prefer** move emit to `decompile/wording/activation.rs` and keep parse in compile, **or** put both in `ir`-adjacent `activation_wording` under compile and call from decompile (follow repo habit: decompile owns emit). Recommended: `decompile/wording/activation.rs` with emit; compile module calls shared helpers in `compile/activation.rs` that decompile also uses via `crate::compile::activation::emit_activate_only` if already public to crate — simplest path: **one** `crate::compile::activation` with `parse` + `emit`, used by decompile (same as other compile helpers already used for round-trip).

- [ ] **Step 1: Failing decompile test** — activated AddMana + only_if Or emits full land sentence

- [ ] **Step 2: Implement** — after `emit_effects_sentence`, if `activation` present, append `. {emit_activate_only}?` without double periods

Update `can_emit_activated` / `can_emit_ability` so `activation.has_unknown()` ⇒ cannot emit (collapse to Unknown at compile gate already handles leftovers).

- [ ] **Step 3: Tests PASS**

- [ ] **Step 4: Commit**

```bash
git commit -m "feat(decompile): emit Activate only instructions after effects"
```

---

### Task 6: Fixtures + closed gate check for MSH lands

**Files:**
- `fixtures/cards/sets/msh/dark-fortress/` (and sibling lands)
- `fixtures/cards/sets/msh/baxter-building/` (only_if arm; other abilities may still fail closed)
- Baseline `fixtures/corpora/baselines/msh.json` only if closedOk rises

- [ ] **Step 1:** Compile Dark Fortress via CLI; confirm restricted mana line is typed ActivatedAbility with `activation`, not Unknown

```bash
packages/rs/target/debug/mtg-compiler.exe compile fixtures/cards/sets/msh/dark-fortress/oracle.json
```

- [ ] **Step 2:** Update `game-line.json` goldens for the five lands if the repo stores them; run package tests / corpus check used by the project (`node packages/js/mtg-scryfall/scripts/…` or existing `cargo test`)

- [ ] **Step 3:** If Dark Fortress closes fully (all lines typed + emit match), expect `closedOk: true`. If `{T}: Add {C}.` already closes and only the restricted line was blocking, closedOk should flip.

- [ ] **Step 4:** Commit goldens + any baseline bump

```bash
git commit -m "test(msh): goldens for restricted mana activation instructions"
```

---

### Task 7: Verification

- [ ] **Step 1:** `cd packages/rs; cargo test -p mtg-compiler --lib`

- [ ] **Step 2:** Spot-check transform / Villainous Hideout `Activate only as a sorcery` no longer Unknown solely due to timing

- [ ] **Step 3:** Confirm success criteria from spec checklist

---

## Spec coverage (self-review)

| Spec item | Task |
|-----------|------|
| `ActivatedAbility.activation` | 1 |
| `ActivationTiming` / `Frequency` / `FreqWindow` | 1 |
| Compositional `Condition` + Controls / EnteredThisTurn | 2 |
| `Characteristics.supertypes` | 2 |
| Wave-1 parse/emit templates | 3 |
| mana / activated_generic / transform wire-up | 4 |
| Decompile after effect | 5 |
| MSH lands closed / goldens | 6–7 |
| No ManaAbility kind; no OncePerTurn migration | honored (non-goals) |

## Placeholder scan

None intentional — wave-1 string table is explicit in Task 3.
