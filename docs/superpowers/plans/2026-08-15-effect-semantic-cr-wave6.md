# Effect semantic CR — Wave 6 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Type MSH GrantAbility, Continuous mods, and dig payoffs so anchor cards compile without keep-text on those nodes.

**Architecture:** Reshape IR (`GrantAbility`, `Continuous`+`ContinuousMod`, dig payoff kinds, `Reveal.count`, optional `Damage.x`); add focused compile modules; structural emit + joins; pin MSH baseline to live.

**Tech Stack:** Rust `mtg-compiler`, serde camelCase goldens, CLI `write-golden` / `check-baseline msh` from `packages/rs`.

**Spec:** `docs/superpowers/specs/2026-08-15-effect-semantic-cr-wave6-design.md`

## Global Constraints

- Honesty > golden pins; baseline may move.
- Do **not** make `keep_text_effect` fail honesty (radar C deferred).
- Clause triage out of scope; Cosmic MV pred may residual only on `MayCastFromAmong.text`.
- EMH teamwork `IfCast` may keep-text; dig payoffs must still type.
- No `write-golden --all`; only listed slugs (+ accidental breakages).
- Commits only when the user asks; skip commit steps otherwise.
- PowerShell: never `Set-Content` Rust sources (UTF-8 corruption); use ApplyPatch / Write.

## File map

| Path | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/effect.rs` | IR reshape + `ContinuousMod` |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | Export `ContinuousMod` |
| `packages/rs/mtg-compiler/src/compile/effect_text/continuous_effect.rs` | **Create** Continuous peels |
| `packages/rs/mtg-compiler/src/compile/effect_text/dig_payoff.rs` | **Create** MayCast / PutFromAmong / PutRest / PutOntoBattlefield |
| `packages/rs/mtg-compiler/src/compile/effect_text/zone_effect.rs` | `Reveal` top-N dig |
| `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` | Wire parsers; GrantAbility quote → abilities |
| `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs` | Reuse cost/effect parse for grant quotes |
| `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` | Structural emit |
| `packages/rs/mtg-compiler/src/decompile/wording/joins.rs` | Dig chains with new kinds |
| `packages/rs/mtg-compiler/src/compile/opaque.rs` | Bucket-A keep-text for Option text |
| `packages/rs/mtg-compiler/src/honest.rs` / `fixture_status.rs` | Walk new fields; stop swallowing Continuous always |
| `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs` | Unit tests |
| Anchor `fixtures/cards/sets/msh/*/game-line.json` | rewrite via write-golden |
| `fixtures/corpora/baselines/msh.json` | pin live |
| Spec success checkboxes | tick when done |

---

### Task 1: IR reshape

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`
- Fix all construction sites that break (`effect_text/mod.rs`, `opaque.rs`, `honest.rs`, `fixture_status.rs`, `decompile/wording/effects.rs`, `joins.rs`)

**Interfaces — Produces:**

```rust
pub enum ContinuousMod {
    LoseAllAbilities { on: ObjectRef },
    CantBecomeUntapped { on: ObjectRef },
    CantAttackYou { who: ObjectFilter },
    CantBlockCreaturesYouControl { who: ObjectFilter },
    CastAsThoughFlash,
}

// Effect::GrantAbility {
//   to: EffectTo,
//   abilities: Vec<Ability>,
//   duration: Option<Duration>,
//   text: Option<String>,
// }
// delete until_end_of_turn

// Effect::Continuous {
//   mods: Vec<ContinuousMod>,
//   duration: Option<Duration>,
//   condition: Option<Condition>,
//   text: Option<String>,
// }

// Effect::Damage { amount: i64, x: Option<XDef>, targets, recipients, dealer }
// Effect::Reveal { … existing …, count: Option<i64> }  // Some(n) = dig top N library

// Effect::MayCastFromAmong {
//   optional: bool, without_paying_mana_cost: bool,
//   filter: ObjectFilter, text: Option<String>,
// }
// Effect::PutFromAmong {
//   filter: ObjectFilter, zone: Zone, optional: bool,
//   quantity: Option<QuantitySpec>,
// }
// Effect::PutRest { zone: Zone }
// Effect::PutOntoBattlefield {
//   filter: ObjectFilter, from: Zone, optional: bool, tapped: bool,
// }
```

Need `use` of `Ability`, `Condition`, `QuantitySpec` in `effect.rs` (Ability creates a cycle risk — today `ability.rs` already imports `Effect`. Prefer `Vec<crate::ir::Ability>` or move ContinuousMod only; if cycle, put `ContinuousMod` in `effect.rs` and grant `abilities` as `Vec<Ability>` with existing module cycle already present).

Temporary migration at every old construction site:

```rust
Effect::GrantAbility {
    to,
    abilities: vec![],
    duration: Some(Duration::UntilEndOfTurn),
    text: Some(old_text),
}
Effect::Continuous {
    mods: vec![],
    duration: None,
    condition: None,
    text: Some(old_text),
}
```

- [ ] **Step 1: Apply IR changes + temporary migrations until `cargo check -p mtg-compiler` passes**

```bash
cd packages/rs
cargo check -p mtg-compiler
```

Expected: PASS (may warn; no errors).

- [ ] **Step 2: Commit only if user asked**

---

### Task 2: GrantAbility compile + Damage.x + emit + Iron Fist

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` (`try_gains_keywords` quoted arm)
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs` (export `try_parse_activated_line` or reuse internals)
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` (GrantAbility + Damage emit)
- Modify: `packages/rs/mtg-compiler/src/compile/opaque.rs` / `honest.rs` as needed for `text: Option`
- Test: `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs`
- Golden: `fixtures/cards/sets/msh/iron-fist-living-weapon/`

**Interfaces:**
- Consumes: Task 1 IR; `activated_generic` cost/effect parse
- Produces: quoted grant → `abilities: [ActivatedAbility{costs:tap, effects:[Damage{x: Characteristic{Power}}]}]` with `text: None`

- [ ] **Step 1: Write failing unit test**

```rust
#[test]
fn grant_quoted_tap_damage_equal_power() {
    use crate::ir::{CharacteristicKey, Duration, EffectTo, ObjectRef, XDef};
    let fx = parse_effect_text(
        "Iron Fist gains \"{T}: Iron Fist deals damage equal to his power to any other target\" until end of turn.",
    );
    match &fx[0] {
        Effect::GrantAbility {
            text: None,
            duration: Some(Duration::UntilEndOfTurn),
            abilities,
            ..
        } => {
            assert_eq!(abilities.len(), 1);
            match &abilities[0] {
                crate::ir::Ability::ActivatedAbility {
                    costs: Some(c),
                    effects: Some(eff),
                    ..
                } => {
                    assert_eq!(c.tap, Some(true));
                    assert!(matches!(
                        &eff[0],
                        Effect::Damage {
                            x: Some(XDef::Characteristic {
                                which: CharacteristicKey::Power,
                                ..
                            }),
                            ..
                        }
                    ));
                }
                other => panic!("{other:?}"),
            }
        }
        other => panic!("{other:?}"),
    }
}
```

- [ ] **Step 2: Run — expect FAIL**

```bash
cd packages/rs
cargo test -p mtg-compiler --test effect_text grant_quoted_tap_damage_equal_power -- --nocapture
```

(Adjust test binary name if `effect_text` is under `tests_unit` integration — use whatever `cargo test -p mtg-compiler grant_quoted` finds.)

- [ ] **Step 3: Implement**

1. On `Damage`, add `x: Option<XDef>` (skip serialize if None). When `x` is `Some`, emit ignores fixed `amount` (use `amount: 0` at compile).
2. In damage parsers / grant body: match `deals damage equal to (his|its|their) power` → `XDef::Characteristic { of: ObjectRef::from_printed(dealer), which: Power }`.
3. Quoted grant arm: parse inner with activated pattern → `abilities`; set `duration: Some(UntilEndOfTurn)`; `text: None` if abilities non-empty and body effects closed (or only nested residual inside ability, never GrantAbility.text).
4. Emit GrantAbility: rebuild `gains "{…}" until end of turn` from emitted ability line(s); if `text: Some`, use that.

- [ ] **Step 4: Re-run unit test — PASS**

- [ ] **Step 5: Rewrite Iron Fist golden**

```bash
cd packages/rs
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden iron-fist-living-weapon
```

Assert golden has `abilities` and no `grant_ability.text`. Name→This strip may leave `to: filter` with name — OK per non-goals.

- [ ] **Step 6: Commit only if user asked**

---

### Task 3: Continuous mods ×3

**Files:**
- Create: `packages/rs/mtg-compiler/src/compile/effect_text/continuous_effect.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` (mod + call `try_continuous` instead of keep-text)
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs`
- Modify: `packages/rs/mtg-compiler/src/fixture_status.rs` (only mark Continuous residual `text`)
- Test: `tests_unit/compile/effect_text.rs`
- Goldens: `frozen-in-ice`, `storm-windrider`, `captain-mar-vell-space-born`

**Produces:**

```rust
// Frozen:
Continuous {
  mods: [
    LoseAllAbilities { on: EnchantedCreature },
    CantBecomeUntapped { on: EnchantedCreature },
  ],
  text: None, ..
}

// Storm:
Continuous {
  mods: [
    CantAttackYou { who: creatures+flying },
    CantBlockCreaturesYouControl { who: same },
  ],
  text: None, ..
}

// Mar-Vell:
Continuous {
  mods: [CastAsThoughFlash],
  condition: Some(RawCondition { text: "an opponent has cast a spell this turn" }),
  text: None, ..
}
```

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn continuous_frozen_in_ice() {
    let fx = parse_effect_text(
        "Enchanted creature loses all abilities and can't become untapped.",
    );
    match &fx[0] {
        Effect::Continuous { mods, text: None, .. } => {
            assert_eq!(mods.len(), 2);
            assert!(matches!(mods[0], ContinuousMod::LoseAllAbilities { .. }));
            assert!(matches!(mods[1], ContinuousMod::CantBecomeUntapped { .. }));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn continuous_storm_flying() {
    let fx = parse_effect_text(
        "Creatures with flying can't attack you or block creatures you control.",
    );
    match &fx[0] {
        Effect::Continuous { mods, text: None, .. } => assert_eq!(mods.len(), 2),
        other => panic!("{other:?}"),
    }
}

#[test]
fn continuous_mar_vell_flash() {
    let fx = parse_effect_text(
        "As long as an opponent has cast a spell this turn, you may cast spells as though they had flash.",
    );
    match &fx[0] {
        Effect::Continuous {
            mods,
            condition: Some(_),
            text: None,
            ..
        } => assert!(matches!(mods[0], ContinuousMod::CastAsThoughFlash)),
        other => panic!("{other:?}"),
    }
}
```

- [ ] **Step 2: Run — FAIL**

```bash
cd packages/rs
cargo test -p mtg-compiler continuous_frozen_in_ice continuous_storm_flying continuous_mar_vell_flash -- --nocapture
```

- [ ] **Step 3: Implement peels + emit**

Exact lower templates (trim trailing `.`):

| Template | Mods |
|----------|------|
| `enchanted creature loses all abilities and can't become untapped` | LoseAll + CantBecomeUntapped on `ObjectRef::EnchantedCreature` (or equivalent printed ref used elsewhere) |
| `creatures with flying can't attack you or block creatures you control` | both cant-* with `np::parse("creatures with flying")` |
| `as long as …, you may cast spells as though they had flash` | peel condition between `as long as ` and `, you may cast…` → RawCondition; mod CastAsThoughFlash |

Emit concatenates known English; if `text: Some`, prefer text.

- [ ] **Step 4: Tests PASS; write goldens for three slugs**

```bash
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden frozen-in-ice
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden storm-windrider
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden captain-mar-vell-space-born
```

- [ ] **Step 5: Commit only if user asked**

---

### Task 4: Dig payoffs + Reveal top-N + HERBIE put

**Files:**
- Create: `packages/rs/mtg-compiler/src/compile/effect_text/dig_payoff.rs`
- Modify: `zone_effect.rs` (`try_reveal_top_n`)
- Modify: `effect_text/mod.rs` (wire; stop routing HERBIE put through Look keep-text)
- Modify: `decompile/wording/effects.rs` + `joins.rs`
- Test: `tests_unit/compile/effect_text.rs`
- Goldens: `cosmic-cube`, `earth-s-mightiest-heroes`, `h-e-r-b-i-e-scout-unit`

**Produces parsers:**

| English | Kind |
|---------|------|
| `Reveal the top eight cards of your library` | `Reveal { count: Some(8), filter: default, text: None, … }` |
| `You may cast a spell from among them … without paying its mana cost` | `MayCastFromAmong { optional: true, without_paying_mana_cost: true, filter: spell (+ MV residual text if needed), … }` |
| `You may put a creature card from among them onto the battlefield` | `PutFromAmong { filter: creature card, zone: Battlefield, optional: true, quantity: None }` |
| `Put the rest into your graveyard` | `PutRest { zone: Graveyard }` |
| `you may put a land card from your hand onto the battlefield tapped` | `PutOntoBattlefield { filter: land card, from: Hand, optional: true, tapped: true }` |

Cosmic MV clause: if not closable with `NumPred::Lte` (fixed only today), set `MayCastFromAmong.text` to the MV constraint fragment only — **not** full sentence on `Look`.

Joins (`joins.rs`): treat as dig-chain siblings:

```rust
[Look|Reveal, MayCastFromAmong, PutRestOnBottom]
[Reveal {count}, PutFromAmong, PutRest]
[Reveal {count}, PutFromAmong, IfCast, PutRest]
[DrawCards, PutOntoBattlefield]  // HERBIE
```

- [ ] **Step 1: Failing tests** (one per parser above; Cosmic may assert `text: Some` only on MayCastFromAmong for MV)

- [ ] **Step 2: Run — FAIL**

```bash
cd packages/rs
cargo test -p mtg-compiler may_cast_from_among put_from_among put_rest_graveyard put_land_from_hand reveal_top_eight -- --nocapture
```

- [ ] **Step 3: Implement parsers + emit + joins**

- [ ] **Step 4: Tests PASS; write three goldens**

```bash
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden cosmic-cube
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden earth-s-mightiest-heroes
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden h-e-r-b-i-e-scout-unit
```

Success checks on JSON:
- Cosmic: no `look` with `text`; may_cast_from_among present
- EMH: first effect `reveal` with `count: 8`, no reveal/look payoff text on put/rest
- HERBIE: `put_onto_battlefield`, no look

- [ ] **Step 5: Commit only if user asked**

---

### Task 5: Opaque/honest/fixture + suite + baseline + spec tick

**Files:**
- `compile/opaque.rs` — `GrantAbility`/`Continuous`/`MayCastFromAmong` keep-text only when `text: Some(nonempty)`; walk nested `abilities` / `mods`
- `honest.rs` — Continuous not automatically opaque if `mods` non-empty and `text` none
- `fixture_status.rs` — swallow only residual Continuous/Grant/MayCast text
- Spec: tick success criteria in wave6 design + companion row if needed
- Baseline: `fixtures/corpora/baselines/msh.json`

- [ ] **Step 1: Align opaque/honest/fixture_status with Option text + new kinds**

- [ ] **Step 2: Full package tests**

```bash
cd packages/rs
cargo test -p mtg-compiler
```

Expected: PASS. Fix any golden churn from IR serde field renames on unrelated cards (write-golden those slugs only).

- [ ] **Step 3: Pin baseline**

```bash
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- check-baseline msh
```

If counts moved, update `fixtures/corpora/baselines/msh.json` to live values (honesty must not lie).

- [ ] **Step 4: Tick spec success criteria** in `docs/superpowers/specs/2026-08-15-effect-semantic-cr-wave6-design.md`

- [ ] **Step 5: Commit only if user asked**

---

## Spec coverage (self-review)

| Spec item | Task |
|-----------|------|
| GrantAbility abilities + duration | 1–2 |
| Damage equal to power | 2 (`Damage.x`) |
| ContinuousMod ×5 + three anchors | 1, 3 |
| MayCastFromAmong / PutFromAmong / PutRest / PutOntoBattlefield | 1, 4 |
| Reveal dig for EMH | 1 (`count`), 4 |
| Joins dig | 4 |
| Strip/honest; no radar C | 5 |
| Baseline pin | 5 |
| Iron Fist / Frozen / Storm / Mar-Vell / Cosmic / EMH / HERBIE | 2–4 |
| Clause / radar C out | constrained globally |

No TBD placeholders. Types consistent across tasks (`ContinuousMod`, `QuantitySpec`, `Duration`, `XDef`).
