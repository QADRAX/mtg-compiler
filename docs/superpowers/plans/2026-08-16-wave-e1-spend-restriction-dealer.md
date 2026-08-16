# Wave E1 — SpendRestriction + Empty Dealer Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace `AddMana` spend strings with typed `SpendRestriction` (C5) and remap empty damage `dealer: Filter {}` to `Source` (H5); bump IR to `0.9.0`.

**Architecture:** New `SpendRestriction` enum on `AddMana.spend_only` / `cant_spend_to`. Corpus-driven peel parser maps English restrictions to `CastSpell` / `ActivateAbility` / `Or` / `Unknown`. Emit reconstructs spend sentences from typed graphs. H5 extends existing `apply_source_refs` so activated abilities and modal mode effects also remapped empty dealers to `Source`.

**Tech Stack:** Rust `mtg-compiler`, serde JSON goldens, MSH `promote-set` / `check-baseline`.

**Specs:**
- [`docs/superpowers/specs/2026-08-16-wave-e1-spend-restriction-dealer-design.md`](../specs/2026-08-16-wave-e1-spend-restriction-dealer-design.md)
- [`docs/superpowers/specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md`](../specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md) — Wave E / E1

## Global Constraints

- Keep `AddMana.mana: String` — **no** mana AST (Wave F / M4)
- `SpendRestriction::Unknown` is a gap marker; emit returns `None` (honesty) — do **not** round-trip opaque English as success
- H5 remaps **only** empty `Filter {}` dealers — leave non-empty filters alone
- Do **not** fix H6 M.O.D.O.K., H3/H4, X2/X4, ability `ResolutionKind`, or ability-word→keyword pollution
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Release build before `promote-set`
- After promote: bump **every** fixture `irVersion` to `0.9.0` (D1 lesson)
- Pre-wave closedOk baseline **113** — document if drop
- IR bump **0.9.0** at end (Task 4)

---

## File map

| File | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/spend_restriction.rs` | **Create** — `SpendRestriction` enum + helpers |
| `packages/rs/mtg-compiler/src/ir/effect.rs` | `AddMana` fields → `Option<SpendRestriction>` |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | Re-export `SpendRestriction` |
| `packages/rs/mtg-compiler/src/compile/spend_restriction.rs` | **Create** — `parse_spend_restriction(&str) -> SpendRestriction` |
| `packages/rs/mtg-compiler/src/compile/mod.rs` | `mod spend_restriction` |
| `packages/rs/mtg-compiler/src/compile/patterns/mana_ability.rs` | Peel → typed restriction |
| `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` | `try_add_mana_effect` → typed |
| `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs` | Call source-ref remap on effects |
| `packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs` | Export/`pub(crate)` `apply_source_refs`; walk modal modes |
| `packages/rs/mtg-compiler/src/compile/patterns/modal_teamwork.rs` | Remap dealers on mode effects |
| `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` | `emit_add_mana` / `emit_spend_restriction` |
| `packages/rs/mtg-compiler/src/fixture_status.rs` | `SpendRestriction::Unknown` → honesty `unknown` |
| `packages/rs/mtg-compiler/src/ir/game_line.rs` | `IR_VERSION = "0.9.0"` (Task 4) |
| `schema/game-line.schema.json` | `irVersion` 0.9.0 |
| `packages/rs/mtg-compiler/tests_unit/ir/spend_restriction.rs` | Serde roundtrips |
| `packages/rs/mtg-compiler/tests_unit/compile/spend_restriction.rs` | Phrase → typed |
| `packages/rs/mtg-compiler/tests_unit/compile/patterns/mana_ability.rs` | Update assertions |
| `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs` (or new) | Emit spend English |
| `packages/rs/mtg-compiler/tests_unit/compile/patterns/activated_generic.rs` | Empty dealer → Source |
| `fixtures/cards/**/game-line.json` | Promote + full version bump |
| Design + roadmap | Status / E1 shipped notes |

---

### Task 1: IR `SpendRestriction` + compile peels (C5)

**Files:**
- Create: `packages/rs/mtg-compiler/src/ir/spend_restriction.rs`
- Create: `packages/rs/mtg-compiler/tests_unit/ir/spend_restriction.rs`
- Create: `packages/rs/mtg-compiler/src/compile/spend_restriction.rs`
- Create: `packages/rs/mtg-compiler/tests_unit/compile/spend_restriction.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs` — `AddMana` field types
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs` — re-export
- Modify: `packages/rs/mtg-compiler/src/compile/mod.rs` — `mod spend_restriction;`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/mana_ability.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` — `try_add_mana_effect`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs` — `AddMana { spend_only: None, … }` still compiles
- Modify: `packages/rs/mtg-compiler/src/fixture_status.rs` — walk `AddMana` restrictions for `Unknown`
- Update: `packages/rs/mtg-compiler/tests_unit/compile/patterns/mana_ability.rs`

**Interfaces:**
- Produces:
```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum SpendRestriction {
    CastSpell { filter: ObjectFilter },
    ActivateAbility {
        source_filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        keyword: Option<String>,
    },
    Or(Vec<SpendRestriction>),
    Unknown(String),
}

impl SpendRestriction {
    pub fn has_unknown(&self) -> bool { /* Unknown or any Or arm */ }
}

/// Peel body after “to ” (no leading “cast”/“activate” strip beyond map).
pub fn parse_spend_restriction(rest: &str) -> SpendRestriction;
```
- Filter helpers (inline in parse module is fine):
  - spell with subtype `Hero` / `Villain` / `Equipment`
  - spell with type `artifact`
  - spell with `not_types: ["artifact"]` (nonartifact)
  - source with type `creature` / subtype `Hero` / `Villain`
  - equip: `ActivateAbility { source_filter: Default::default(), keyword: Some("equip".into()) }`
- `split_mana_spend` / `try_add_mana_effect` return `Option<SpendRestriction>` via `parse_spend_restriction`

- [ ] **Step 1: Failing serde + parse tests**

`tests_unit/ir/spend_restriction.rs`:

```rust
use crate::ir::*;

#[test]
fn spend_restriction_or_roundtrips() {
    let r = SpendRestriction::Or(vec![
        SpendRestriction::CastSpell {
            filter: ObjectFilter {
                kind: ObjectKind::Spell,
                characteristics: Characteristics {
                    subtypes: vec!["Hero".into()],
                    ..Default::default()
                },
                ..Default::default()
            },
        },
        SpendRestriction::ActivateAbility {
            source_filter: ObjectFilter {
                kind: ObjectKind::Source,
                characteristics: Characteristics {
                    subtypes: vec!["Hero".into()],
                    ..Default::default()
                },
                ..Default::default()
            },
            keyword: None,
        },
    ]);
    let effect = Effect::AddMana {
        mana: "any".into(),
        spend_only: Some(r.clone()),
        cant_spend_to: None,
    };
    let v = serde_json::to_value(&effect).unwrap();
    assert_eq!(v["kind"], "add_mana");
    assert_eq!(v["spendOnly"]["kind"], "or");
    let back: Effect = serde_json::from_value(v).unwrap();
    assert_eq!(back, effect);
}
```

Wire `#[path]` from `spend_restriction.rs` (same pattern as `modal_choose.rs`).

`tests_unit/compile/spend_restriction.rs` (path from `compile/spend_restriction.rs`):

```rust
use super::parse_spend_restriction;
use crate::ir::*;

#[test]
fn parses_castle_doom_artifact_spell() {
    let r = parse_spend_restriction("cast an artifact spell");
    match r {
        SpendRestriction::CastSpell { filter } => {
            assert_eq!(filter.kind, ObjectKind::Spell);
            assert_eq!(filter.characteristics.types, vec!["artifact"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn parses_avengers_tower_or() {
    let r = parse_spend_restriction(
        "cast a Hero spell or to activate an ability of a Hero source",
    );
    match r {
        SpendRestriction::Or(parts) => assert_eq!(parts.len(), 2),
        other => panic!("{other:?}"),
    }
}

#[test]
fn parses_ronin_equip() {
    let r = parse_spend_restriction("cast Equipment spells or activate equip abilities");
    match r {
        SpendRestriction::Or(parts) => {
            assert!(matches!(
                &parts[1],
                SpendRestriction::ActivateAbility {
                    keyword: Some(k),
                    ..
                } if k == "equip"
            ));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn parses_hydraulic_cant_nonartifact() {
    let r = parse_spend_restriction("cast a nonartifact spell");
    match r {
        SpendRestriction::CastSpell { filter } => {
            assert_eq!(filter.characteristics.not_types, vec!["artifact"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn parses_shang_chi_activate_creature() {
    let r = parse_spend_restriction("activate abilities of creature sources");
    match r {
        SpendRestriction::ActivateAbility {
            source_filter,
            keyword: None,
        } => {
            assert_eq!(source_filter.kind, ObjectKind::Source);
            assert_eq!(source_filter.characteristics.types, vec!["creature"]);
        }
        other => panic!("{other:?}"),
    }
}
```

- [ ] **Step 2: Run — expect FAIL**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml spend_restriction -- --nocapture
```

Expected: compile error / missing type or FAIL.

- [ ] **Step 3: Implement types + parser + wire peels**

`ir/spend_restriction.rs` — enum as in Interfaces; `has_unknown`.

`compile/spend_restriction.rs` — normalize: lowercase, trim, strip trailing `.`; split on ` or to ` then ` or ` for `Or` (prefer ` or to ` first so Avengers Tower keeps two arms). Map each arm with ordered matchers:

1. `activate equip abilities` → ActivateAbility keyword equip  
2. `activate an ability of a <X> source` / `activate abilities of <X> sources` → ActivateAbility  
3. `cast (an?|a)? <filter> spell(s)?` → CastSpell  
4. else → `Unknown(original arm)`

For CastSpell filters: `nonartifact` → `not_types: artifact`; `artifact` → types; `Hero`/`Villain`/`Equipment` → subtypes; kind `Spell`.

For ActivateAbility source filters: `Hero`/`Villain` subtypes; `creature` type; kind `Source`.

`mana_ability.rs` — after extracting spend/cant strings, map:

```rust
let spend_only = spend.map(|s| crate::compile::spend_restriction::parse_spend_restriction(&s));
let cant_spend_to = cant.map(|s| crate::compile::spend_restriction::parse_spend_restriction(&s));
```

Same in `try_add_mana_effect` (also peel `cant` markers if present; today only spend — add cant markers mirroring `mana_ability::split_mana_spend` if missing).

`fixture_status.rs` — in `walk_effects` for `AddMana`:

```rust
Effect::AddMana {
    spend_only,
    cant_spend_to,
    ..
} => {
    if spend_only.as_ref().is_some_and(|r| r.has_unknown())
        || cant_spend_to.as_ref().is_some_and(|r| r.has_unknown())
    {
        push_unique(out, "unknown");
    }
}
```

Update `mana_ability` unit test `parses_any_color_restricted` to assert typed `CastSpell` Hero (not string equality).

**Temporary emit:** change `emit_add_mana` signature to accept `Option<&SpendRestriction>` and for now only emit core mana when both restrictions are `None`; if `Some(_)`, return `None` until Task 2 (crate stays honest). Update the `Effect::AddMana` match arm accordingly.

- [ ] **Step 4: Run — expect PASS**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml spend_restriction -- --nocapture
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml mana_ability -- --nocapture
```

- [ ] **Step 5: Commit**

```powershell
git add packages/rs/mtg-compiler/src/ir/spend_restriction.rs packages/rs/mtg-compiler/src/ir/effect.rs packages/rs/mtg-compiler/src/ir/mod.rs packages/rs/mtg-compiler/src/compile/spend_restriction.rs packages/rs/mtg-compiler/src/compile/mod.rs packages/rs/mtg-compiler/src/compile/patterns/mana_ability.rs packages/rs/mtg-compiler/src/compile/effect_text/mod.rs packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs packages/rs/mtg-compiler/src/fixture_status.rs packages/rs/mtg-compiler/src/decompile/wording/effects.rs packages/rs/mtg-compiler/tests_unit/ir/spend_restriction.rs packages/rs/mtg-compiler/tests_unit/compile/spend_restriction.rs packages/rs/mtg-compiler/tests_unit/compile/patterns/mana_ability.rs
git commit -m "feat(ir): SpendRestriction on AddMana; parse C5 peels"
```

---

### Task 2: Emit `SpendRestriction`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` — `emit_add_mana`, new `emit_spend_restriction`
- Modify: `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs` (or create `tests_unit/decompile/spend_restriction.rs` wired from effects module tests)

**Interfaces:**
- Consumes: `SpendRestriction` from Task 1
- Produces:
```rust
pub(crate) fn emit_spend_restriction(r: &SpendRestriction) -> Option<String>;
pub(crate) fn emit_add_mana(
    mana: &str,
    spend_only: Option<&SpendRestriction>,
    cant_spend_to: Option<&SpendRestriction>,
) -> Option<String>;
```

- [ ] **Step 1: Failing emit tests**

```rust
#[test]
fn emit_avengers_tower_spend() {
    let r = /* Or CastSpell Hero + ActivateAbility Hero source — same shape as Task 1 */;
    let s = emit_add_mana("any", Some(&r), None).unwrap();
    assert_eq!(
        s,
        "Add one mana of any color. Spend this mana only to cast a Hero spell or to activate an ability of a Hero source"
    );
}

#[test]
fn emit_ronin_spend() {
    let r = /* Or Equipment CastSpell + equip ActivateAbility */;
    let s = emit_add_mana("2 any_one", Some(&r), None).unwrap();
    assert!(s.contains("Spend this mana only to cast Equipment spells or activate equip abilities"));
}

#[test]
fn emit_hydraulic_cant() {
    let r = SpendRestriction::CastSpell {
        filter: ObjectFilter {
            kind: ObjectKind::Spell,
            characteristics: Characteristics {
                not_types: vec!["artifact".into()],
                ..Default::default()
            },
            ..Default::default()
        },
    };
    let s = emit_add_mana("{U}", None, Some(&r)).unwrap();
    assert_eq!(
        s,
        "Add {U}. This mana can't be spent to cast a nonartifact spell"
    );
}

#[test]
fn emit_unknown_spend_is_none() {
    let r = SpendRestriction::Unknown("cast a weird thing".into());
    assert!(emit_add_mana("any", Some(&r), None).is_none());
}
```

- [ ] **Step 2: Run — expect FAIL**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml emit_avengers_tower_spend -- --nocapture
```

- [ ] **Step 3: Implement emit**

```rust
fn emit_spend_restriction(r: &SpendRestriction) -> Option<String> {
    match r {
        SpendRestriction::Unknown(_) => None,
        SpendRestriction::Or(parts) => {
            let mut out = Vec::new();
            for (i, p) in parts.iter().enumerate() {
                let arm = emit_spend_arm(p)?;
                if i == 0 {
                    out.push(arm);
                } else if matches!(p, SpendRestriction::ActivateAbility { keyword: None, .. })
                    && arm.starts_with("activate an ability")
                {
                    // Avengers Tower / Hideout corpus: "or to activate…"
                    out.push(format!("to {arm}"));
                } else {
                    out.push(arm);
                }
            }
            Some(out.join(" or "))
        }
        other => emit_spend_arm(other),
    }
}

fn emit_spend_arm(r: &SpendRestriction) -> Option<String> {
    match r {
        SpendRestriction::CastSpell { filter } => {
            // Prefer dedicated templates for corpus fidelity; fall back to np emit if needed.
            // "cast a Hero spell", "cast an artifact spell", "cast Equipment spells",
            // "cast a nonartifact spell"
            …
        }
        SpendRestriction::ActivateAbility {
            source_filter,
            keyword: Some(k),
        } if k == "equip" => Some("activate equip abilities".into()),
        SpendRestriction::ActivateAbility {
            source_filter,
            keyword: None,
        } => {
            // "activate an ability of a Hero source" / "activate abilities of creature sources"
            …
        }
        SpendRestriction::Or(_) | SpendRestriction::Unknown(_) => None,
    }
}
```

Join into `emit_add_mana` exactly as today’s string version:

```rust
match (spend_only, cant_spend_to) {
    (Some(s), None) => Some(format!("{core}. Spend this mana only to {}", emit_spend_restriction(s)?)),
    (None, Some(s)) => Some(format!("{core}. This mana can't be spent to {}", emit_spend_restriction(s)?)),
    (None, None) => Some(core),
    (Some(_), Some(_)) => None,
}
```

- [ ] **Step 4: PASS**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml emit_avengers_tower_spend emit_ronin_spend emit_hydraulic_cant emit_unknown_spend_is_none -- --nocapture
```

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(emit): reconstruct SpendRestriction English"
```

---

### Task 3: H5 — empty dealer → `Source`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs` — `pub(crate) fn apply_source_refs`; also walk nested structures if any; **do not** need to walk `Ability::modal` here if Task steps call remap on mode effects explicitly
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs` — after `parse_effects` / connive fixup, `apply_source_refs(&mut effects)`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/modal_teamwork.rs` — after building each mode’s effects, `apply_source_refs(&mut mode.effects)` (or on all modes before wrapping `Modal`)
- Modify: tests in `tests_unit/compile/patterns/activated_generic.rs` and/or `triggered_generic.rs` / modal tests

**Root cause:** `apply_source_refs` already remaps empty `Filter` dealers → `Source`, but it runs only on triggered payoff effect vectors. Activated abilities and modal mode effect lists never call it — Bullseye activated + Hawkeye Explosive stay `Filter {}`.

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn activated_named_damage_dealer_becomes_source() {
    // Use a card-shaped ctx with name "Bullseye, Death-Dealer" if the peel
    // produces Filter via printed_ref; empty Filter after name remap path is OK.
    let text = "{3}{B}: Bullseye deals 2 damage to any target.";
    // parse via activated_generic::try_parse / parse_activated_line_with_name
    // Assert Damage.dealer == Some(ObjectRef::Source)
}

#[test]
fn modal_mode_damage_empty_dealer_becomes_source() {
    // Minimal choose-one bullet with "Hawkeye deals 2 damage to target player."
    // or effect_text that yields empty Filter dealer; after modal parse,
    // Explosive-equivalent mode has dealer Source.
}
```

Prefer the smallest oracle snippets that currently produce `dealer: Filter {}`. If named dealer remaps via `fix_connive_source_name_refs` / name match already, still assert final `Source`. If the empty Filter comes from `printed_ref` failing into empty filter, remap still applies via `is_empty_object_ref`.

- [ ] **Step 2: Run — expect FAIL** (dealer still Filter)

- [ ] **Step 3: Implement**

1. Change `fn apply_source_refs` → `pub(crate) fn apply_source_refs` in `triggered_generic.rs` (already remaps `Damage { dealer: Some(empty) }`).
2. In `activated_generic.rs` `parse_activated_line_with_name`, after effect parse + connive fixup:

```rust
super::triggered_generic::apply_source_refs(&mut effects);
```

3. In `modal_teamwork.rs` when building modes:

```rust
let mut effects = crate::compile::parse_effect_text(body);
crate::compile::patterns::triggered_generic::apply_source_refs(&mut effects);
let mut mode = Mode::with_effects(effects);
```

(If `Mode::with_effects` takes ownership, remap before wrap.)

4. Optional hardening: if triggered abilities set `modal: Some(m)` elsewhere without going through modal_teamwork, also remap those mode effects at that call site. MSH modals go through `modal_teamwork`.

- [ ] **Step 4: PASS**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml activated_named_damage_dealer_becomes_source modal_mode_damage_empty_dealer_becomes_source -- --nocapture
```

- [ ] **Step 5: Commit**

```powershell
git commit -m "fix(compile): remap empty damage dealers to Source on activate/modal"
```

---

### Task 4: IR 0.9.0 + promote MSH + full irVersion bump + docs

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/game_line.rs` — `IR_VERSION = "0.9.0"`
- Modify: `schema/game-line.schema.json` — const / description for `0.9.0`
- Fixtures via promote + mechanical bump of any leftover `0.8.1` (or older)
- Modify: `docs/superpowers/specs/2026-08-16-wave-e1-spend-restriction-dealer-design.md` — Status → Shipped
- Modify: `docs/superpowers/specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md` — note E1 shipped (C5+H5); E2+ remainder

- [ ] **Step 1: Bump version** in Rust + schema to `0.9.0`

- [ ] **Step 2: Full lib tests**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
```

Expected: all pass.

- [ ] **Step 3: Release + promote + baseline**

```powershell
cargo build -p mtg-compiler-cli --release --bin mtg-compiler --manifest-path packages/rs/Cargo.toml
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- promote-set msh
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
```

Expected: closedOk **113** (or document drop + cause in commit message / design note).

- [ ] **Step 4: Bump remaining fixtures**

Ensure **zero** files under `fixtures/cards/**/game-line.json` still say `"irVersion": "0.8.1"` (or older). Same approach as D1/D2 if promote skips non-honest/core.

Spot-check:
- Avengers Tower / Ronin / Hydraulic Helper: typed `spendOnly` / `cantSpendTo` objects (not strings)
- Bullseye activated damage + Hawkeye Explosive: `"dealer": { "kind": "source" }`
- Castle Doom / Shang-Chi / Villainous Hideout / Hideout siblings: typed restrictions

- [ ] **Step 5: Docs + commit**

```powershell
git add -A packages/rs/mtg-compiler/src/ir/game_line.rs schema/game-line.schema.json fixtures/cards docs/superpowers/specs/2026-08-16-wave-e1-spend-restriction-dealer-design.md docs/superpowers/specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md
git commit -m "feat(ir): 0.9.0 SpendRestriction + Source dealers; promote MSH"
```

Do **not** stage unrelated untracked specs/plans (objectref, gender, trigger-shell) unless the user asks.

---

## Spec coverage

| Spec item | Task |
|-----------|------|
| `SpendRestriction` + `AddMana` typed fields | 1 |
| Corpus phrase → typed map | 1 |
| Emit spend / can't-spend English | 2 |
| H5 empty Filter dealer → Source (activated + modal) | 3 |
| IR 0.9.0 + promote + full irVersion | 4 |
| Keep mana String; no H6/H3/H4/X2/X4/ability ResolutionKind | constraints |

## Out of scope reminders

- Do not migrate `mana: String` to an AST
- Do not fix M.O.D.O.K. static continuous (H6)
- Do not put `ResolutionKind` on abilities
- Do not invent prevention / link-group IR
- Do not commit unrelated docs under `docs/superpowers/{plans,specs}/` from other brainstorms
