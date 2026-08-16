# Wave B — Cost IR Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace `ActivationCosts.extra` and stringy play-line cost fields with `CostAtom`/`CostCombo` (+ typed play-line `Costs`); ship `Action*` wrappers; bump IR to `0.6.0`.

**Architecture:** Unified Combo tree (All/Or/atoms). Activated abilities use `costs: CostCombo`. Play-line `Costs` gets tagged `Payment`, `Vec` additional/reductions, enum `PaymentMethod`. May* effects untouched (Wave C). Big-bang migration — no dual-read of `extra`.

**Tech Stack:** Rust `mtg-compiler`, serde JSON goldens, `schema/costs.schema.json`, MSH `promote-set` / `check-baseline`.

**Specs:**
- [`docs/superpowers/specs/2026-08-16-cost-ir-wave-b-design.md`](../specs/2026-08-16-cost-ir-wave-b-design.md)
- [`docs/superpowers/specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md`](../specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md) — Locked decisions

## Global Constraints

- Costs only — do **not** migrate `MaySacrificeOrDiscard` / `MayPay` / `IfYouDo`
- `CostAtom::Unknown` has **no** English payload
- Mana characteristic stays `Option<String>` (AST = Wave F)
- UseLine string costs untouched (Wave D)
- Bullseye activated `dealer: Filter {}` untouched (Wave E / H5)
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Release build before promote-set / corpus
- Pre-wave closedOk baseline **115** — document if Unknown forces a drop
- IR bump **0.6.0** at end (Task 5), not mid-wave unless needed for golden harness

---

## File map

| File | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/costs.rs` | Rewrite: `CostAtom`, `CostCombo`, `Action*`, play-line `Costs`/`Payment`/`PaymentMethod`; delete `ActivationCosts` |
| `packages/rs/mtg-compiler/src/ir/ability.rs` | `ActivatedAbility.costs: Option<CostCombo>` |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | Re-exports |
| `packages/rs/mtg-compiler/src/ir/game_line.rs` | `IR_VERSION = "0.6.0"` (Task 5) |
| `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs` | `parse_costs` → `CostCombo` |
| `packages/rs/mtg-compiler/src/compile/patterns/mana_ability.rs` | Build `CostCombo` |
| `packages/rs/mtg-compiler/src/compile/patterns/enchant_equip.rs` | `CostCombo::mana` |
| `packages/rs/mtg-compiler/src/compile/patterns/power_up.rs` | `CostCombo::mana` |
| `packages/rs/mtg-compiler/src/compile/patterns/cost_reduction.rs` | Typed `Condition` on reduction |
| `packages/rs/mtg-compiler/src/compile/spine.rs` | `Payment::Mana`/`LandPlay`; `PaymentMethod` enum |
| `packages/rs/mtg-compiler/src/decompile/wording/mod.rs` | `activation_prefix` / `emit_cost_reduction` / payment methods |
| `packages/rs/mtg-compiler/src/decompile/mod.rs` | Emit payment methods from enum |
| `schema/costs.schema.json` | Combo tree SSOT |
| `schema/game-line.schema.json` | `irVersion` 0.6.0 |
| `packages/rs/mtg-compiler/tests_unit/ir/costs.rs` | Serde + helpers (new) |
| `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs` | Emit Combo |
| `packages/rs/mtg-compiler/tests_unit/compile/activation.rs` | Parse costs |
| `fixtures/cards/**/game-line.json` | Migrate shapes; Task 5 bump version |

---

### Task 1: IR — `CostAtom` / `CostCombo` / `Action*` (+ serde tests)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/costs.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs` (exports)
- Create: `packages/rs/mtg-compiler/tests_unit/ir/costs.rs`
- Wire: `#[path = "../../tests_unit/ir/costs.rs"]` in `costs.rs`

**Interfaces:**
- Produces:
  - `CostAtom::{Mana{cost}, Tap, Sacrifice{filter}, Discard{filter}, PayLife{amount}, Exile{filter}, Unknown}`
  - `CostCombo::{Atom{atom}, All{parts}, Or{parts}}` — serde `tag = "kind"`, `rename_all = "snake_case"`
  - `ActionAtom(CostAtom)`, `ActionCombo(CostCombo)` — newtype wrappers
  - Helpers: `CostCombo::atom`, `CostCombo::mana`, `CostCombo::tap`, `CostCombo::mana_and_tap`, `CostCombo::all`, `CostCombo::or`
- Keep existing `Costs` / `ActivationCosts` **compiling** until Task 2–3 (add new types alongside; do not delete `ActivationCosts` yet)

- [ ] **Step 1: Failing tests** in `tests_unit/ir/costs.rs`

```rust
use super::*;
use crate::ir::{Characteristics, ObjectFilter, ObjectKind, ObjectMatch};

#[test]
fn cost_combo_mana_and_tap_roundtrips() {
    let c = CostCombo::mana_and_tap("{2}");
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["kind"], "all");
    assert_eq!(v["parts"][0]["kind"], "atom");
    assert_eq!(v["parts"][0]["atom"]["kind"], "mana");
    assert_eq!(v["parts"][0]["atom"]["cost"], "{2}");
    assert_eq!(v["parts"][1]["atom"]["kind"], "tap");
    let back: CostCombo = serde_json::from_value(v).unwrap();
    assert_eq!(back, c);
}

#[test]
fn cost_combo_or_sacrifice_discard_roundtrips() {
    let art = ObjectMatch {
        characteristics: Characteristics {
            types: vec!["artifact".into()],
            ..Default::default()
        },
        ..Default::default()
    };
    let card = ObjectMatch {
        kind: ObjectKind::Card,
        ..Default::default()
    };
    let c = CostCombo::or(vec![
        CostCombo::atom(CostAtom::Sacrifice { filter: art }),
        CostCombo::atom(CostAtom::Discard { filter: card }),
    ]);
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["kind"], "or");
    let back: CostCombo = serde_json::from_value(v).unwrap();
    assert_eq!(back, c);
}

#[test]
fn cost_atom_unknown_has_no_text_field() {
    let v = serde_json::to_value(&CostAtom::Unknown).unwrap();
    assert_eq!(v["kind"], "unknown");
    assert!(v.get("text").is_none());
}

#[test]
fn action_combo_wraps_cost_combo() {
    let inner = CostCombo::tap();
    let a = ActionCombo(inner.clone());
    assert_eq!(a.0, inner);
}
```

- [ ] **Step 2: Run tests — expect FAIL** (types missing)

```powershell
cargo test -p mtg-compiler --lib cost_combo_ --manifest-path packages/rs/Cargo.toml
```

- [ ] **Step 3: Implement types + helpers** at top of `costs.rs` (leave `ActivationCosts` in place)

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum CostAtom {
    Mana { cost: String },
    Tap,
    Sacrifice { filter: ObjectFilter },
    Discard { filter: ObjectFilter },
    PayLife { amount: i64 },
    Exile { filter: ObjectFilter },
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum CostCombo {
    Atom { atom: CostAtom },
    All { parts: Vec<CostCombo> },
    Or { parts: Vec<CostCombo> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionAtom(pub CostAtom);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionCombo(pub CostCombo);

impl CostCombo {
    pub fn atom(atom: CostAtom) -> Self { Self::Atom { atom } }
    pub fn mana(cost: impl Into<String>) -> Self {
        Self::atom(CostAtom::Mana { cost: cost.into() })
    }
    pub fn tap() -> Self { Self::atom(CostAtom::Tap) }
    pub fn mana_and_tap(cost: impl Into<String>) -> Self {
        Self::all(vec![Self::mana(cost), Self::tap()])
    }
    pub fn all(parts: Vec<CostCombo>) -> Self {
        match parts.len() {
            0 => Self::atom(CostAtom::Unknown),
            1 => parts.into_iter().next().unwrap(),
            _ => Self::All { parts },
        }
    }
    pub fn or(parts: Vec<CostCombo>) -> Self {
        match parts.len() {
            0 => Self::atom(CostAtom::Unknown),
            1 => parts.into_iter().next().unwrap(),
            _ => Self::Or { parts },
        }
    }
}
```

Import `ObjectFilter` from `crate::ir::filter`. Export new types from `ir/mod.rs`.

- [ ] **Step 4: PASS tests**

```powershell
cargo test -p mtg-compiler --lib cost_combo_ --manifest-path packages/rs/Cargo.toml
cargo test -p mtg-compiler --lib cost_atom_unknown --manifest-path packages/rs/Cargo.toml
cargo test -p mtg-compiler --lib action_combo_ --manifest-path packages/rs/Cargo.toml
```

- [ ] **Step 5: Commit**

```powershell
git add packages/rs/mtg-compiler/src/ir/costs.rs packages/rs/mtg-compiler/src/ir/mod.rs packages/rs/mtg-compiler/tests_unit/ir/costs.rs
git commit -m "feat(ir): add CostAtom, CostCombo, and Action wrappers"
```

---

### Task 2: Activated abilities — kill `ActivationCosts` / `extra`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/costs.rs` — delete `ActivationCosts`
- Modify: `packages/rs/mtg-compiler/src/ir/ability.rs` — `costs: Option<CostCombo>`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs` — parse → `CostCombo`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/mana_ability.rs`, `enchant_equip.rs`, `power_up.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/mod.rs` — `activation_prefix(&CostCombo)`
- Prefer new helper: `packages/rs/mtg-compiler/src/decompile/wording/costs.rs` (`emit_cost_combo`, `emit_cost_atom`)
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/activation.rs`, `tests_unit/decompile/wording.rs`
- Grep-fix all `ActivationCosts` call sites

**Interfaces:**
- Consumes: Task 1 `CostCombo` helpers
- Produces: `parse_costs(before: &str) -> Option<CostCombo>`
- Produces: `emit_cost_combo(c: &CostCombo, ctx: &EmitCtx<'_>) -> Option<String>`
- Mapping for comma parts:
  - `{T}` → `Tap`
  - mana chunk → `Mana`
  - `Pay N life` → `PayLife { amount: N }`
  - `Discard a card` → `Discard { Card }`
  - `Sacrifice this land|creature|artifact|…` → `Sacrifice` with `ObjectKind::Source`
  - `Sacrifice an artifact` / `a creature` → NP filter
  - `Sacrifice an artifact or discard a nonland card` → **whole part** is `Or` (detect ` or ` inside a comma segment)
  - `Sacrifice an artifact or creature` → dual-type filter if NP supports; else `Unknown`
  - Unparsed → `Unknown` (do not store the string)

- [ ] **Step 1: Grep inventory**

```powershell
rg "ActivationCosts|\.extra" packages/rs/mtg-compiler --glob "*.rs"
```

- [ ] **Step 2: Failing tests**

```rust
#[test]
fn parse_bullseye_activation_cost_is_combo() {
    let c = parse_costs("{3}, {T}, Sacrifice an artifact or discard a nonland card").unwrap();
    assert!(matches!(c, CostCombo::All { .. }));
}

#[test]
fn emit_mana_tap_discard_prefix() {
    let c = CostCombo::all(vec![
        CostCombo::mana("{2}"),
        CostCombo::tap(),
        CostCombo::atom(CostAtom::Discard {
            filter: ObjectMatch {
                kind: ObjectKind::Card,
                ..Default::default()
            },
        }),
    ]);
    // Use existing EmitCtx test helper from wording.rs
    assert_eq!(
        activation_prefix(&c, &minimal_emit_ctx()),
        "{2}, {T}, Discard a card: "
    );
}
```

- [ ] **Step 3: Implement parse + emit; switch `Ability::ActivatedAbility`; delete `ActivationCosts`**

- [ ] **Step 4: Fix all compile errors; PASS lib**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
```

**Fixtures:** Prefer leaving full golden rewrite for Task 5. If `golden_harnesses_compile_equal_game_line` fails on activated `costs`, update those fixtures' `costs` objects to Combo JSON in this task while keeping `irVersion` at `0.5.0`.

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(ir): activated costs use CostCombo; remove ActivationCosts.extra"
```

---

### Task 3: Play-line `Costs` rewrite

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/costs.rs` — `Payment`, `PaymentMethod`, vec fields, `CostReduction.condition: Option<Condition>`
- Modify: `packages/rs/mtg-compiler/src/compile/spine.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/cost_reduction.rs`
- Modify: `CostPatch` merge paths / `modal_teamwork.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/mod.rs`, `decompile/mod.rs`
- Modify: `packages/rs/mtg-compiler/src/lexicon/payment.rs` if mapping slug → enum
- Tests: land_play, convoke, teamwork vec, Truck Toss Controls

**Interfaces:**
- Produces:

```rust
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Payment {
    Mana,
    LandPlay,
    Free,
}

#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PaymentMethod {
    Convoke,
    Delve,
    Affinity,
    Improvise,
    Assist,
    Unknown,
}

pub struct Costs {
    pub mana_cost: Option<String>,
    pub mana_value: f64,
    pub payment: Payment,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub additional: Vec<AdditionalCost>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub payment_methods: Vec<PaymentMethod>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reductions: Vec<CostReduction>,
}

pub struct CostReduction {
    pub amount: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<Condition>,
}
```

- Kill: `Payment { mode: String }`, singular `additional` / `cost_reduction`, `payment_methods: Option<Vec<String>>`, string conditions
- Default cast payment: `Payment::Mana` (skip serializing if desired via helper)
- Land: `Payment::LandPlay`
- Unknown payment-method slug → `PaymentMethod::Unknown` (no string retained)

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn land_play_payment_is_tagged_enum() {
    let c = Costs::land_play(0.0);
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["payment"]["kind"], "land_play");
    assert!(v["payment"].get("mode").is_none());
}

#[test]
fn truck_toss_reduction_controls_vehicle() {
    let red = CostReduction {
        amount: "{2}".into(),
        condition: Some(Condition::atom(CondPred::Controls {
            filter: ObjectMatch {
                characteristics: Characteristics {
                    types: vec!["vehicle".into()],
                    ..Default::default()
                },
                context: MatchContext {
                    controller: Some(ControllerRef::You),
                    ..Default::default()
                },
                ..Default::default()
            },
        })),
    };
    let v = serde_json::to_value(&red).unwrap();
    assert_eq!(v["condition"]["kind"], "atom");
    assert_eq!(v["condition"]["pred"]["kind"], "controls");
}
```

- [ ] **Step 2: Implement IR + spine + cost_reduction + decompile emit for Controls**

- [ ] **Step 3: PASS lib**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
```

Update play-line fixture fields as needed for serde (or batch in Task 5 if harness allows).

- [ ] **Step 4: Commit**

```powershell
git commit -m "feat(ir): typed play-line Costs payment, methods, and reductions"
```

---

### Task 4: Schema alignment

**Files:**
- Modify: `schema/costs.schema.json` — `$defs.CostAtom`, `$defs.CostCombo`, tagged `Payment` / `PaymentMethod`, arrays; Combo tree is SSOT (do not leave flat `ActivationCost.components` as the only activation model)

- [ ] **Step 1: Rewrite schema `$defs` to match Rust**

- [ ] **Step 2: Commit**

```powershell
git commit -m "chore(schema): CostCombo tree and typed play-line costs"
```

---

### Task 5: IR 0.6.0 + promote MSH + baseline

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/game_line.rs` — `IR_VERSION = "0.6.0"`
- Modify: `schema/game-line.schema.json` — `"const": "0.6.0"`
- Modify: `fixtures/cards/**/game-line.json`
- Modify: `fixtures/corpora/baselines/msh.json`

**Corpus greps (must be clean for cost smells):**

```powershell
rg '"extra":' fixtures/cards --glob game-line.json
rg '"mode":\s*"land_play"' fixtures/cards --glob game-line.json
rg 'paymentMethods":\s*\[\s*"' fixtures/cards --glob game-line.json
```

Bullseye activated example shape:

```json
"costs": {
  "kind": "all",
  "parts": [
    { "kind": "atom", "atom": { "kind": "mana", "cost": "{3}" } },
    { "kind": "atom", "atom": { "kind": "tap" } },
    {
      "kind": "or",
      "parts": [
        {
          "kind": "atom",
          "atom": {
            "kind": "sacrifice",
            "filter": { "characteristics": { "types": ["artifact"] } }
          }
        },
        {
          "kind": "atom",
          "atom": {
            "kind": "discard",
            "filter": {
              "kind": "card",
              "characteristics": { "notTypes": ["land"] }
            }
          }
        }
      ]
    }
  ]
}
```

- [ ] **Step 1: Bump `IR_VERSION` + schema const**

- [ ] **Step 2: Release build + promote + baseline**

```powershell
cargo build -p mtg-compiler-cli --release --manifest-path packages/rs/Cargo.toml
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- promote-set msh
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
```

- [ ] **Step 3: Full lib tests**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
```

- [ ] **Step 4: If closedOk &lt; 115, document reason (e.g. Ronin Unknown) in commit message**

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(ir): 0.6.0 CostCombo wave; promote MSH goldens"
```

---

## Spec coverage

| Spec item | Task |
|-----------|------|
| CostAtom / CostCombo / helpers | 1 |
| ActionAtom / ActionCombo | 1 |
| Kill `ActivationCosts.extra` | 2 |
| Activated parse/emit | 2 |
| Play-line Payment / methods / additional[] / reductions | 3 |
| Truck Toss Controls | 3 |
| Schema Combo SSOT | 4 |
| IR 0.6.0 + promote + baseline | 5 |
| Bullseye activated Or cost | 2 + 5 |
| May* / UseLine / H5 / mana AST deferred | non-goals |

## Out of scope reminders

- Do not delete `Effect::MaySacrificeOrDiscard` / `MayPay`
- Do not change Bullseye activated `dealer`
- Do not type UseLine costs
