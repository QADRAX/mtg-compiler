# Effect semantic CR — Waves 3–4 (CopySpec / TypeChange) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Type `BecomesCopy`/`Copy` with `CopySpec`+`CopyExcept`, then type `Becomes` with `TypeChange`, so copy/type-change effects are queryable without keep-text; keep MSH baselines.

**Architecture:** Fill existing effect kinds (do not delete them). Nested `ir/copy_spec.rs` and `ir/type_change.rs`. `CopySpec` is only for “becomes a copy of”; spell/ability `Copy` uses `what: ObjectRef`. Residual `text` only on parse failure; honest strip clears `text` when emit-complete.

**Tech Stack:** Rust `mtg-compiler`, serde camelCase, CLI `write-golden <slug>` / `check-baseline msh` from `packages/rs`.

**Spec:** `docs/superpowers/specs/2026-08-15-effect-semantic-cr-wave3-4-design.md`

## Global Constraints

- MSH `honestOk` / `goldenCount` must not drop (`check-baseline msh`).
- No `write-golden --all`; rewrite only touched slugs.
- Out of this plan: waves 5–6 (zone verbs, nested GrantAbility AST); Frozen / Cosmic Awareness Continuous; inventing Condition beyond `RawCondition`.
- Commit only if the user explicitly asks.
- Locked: `CopySpec.source: ObjectRef`; typed `CopyExcept` (no residual except string on success); `ChooseNewTargets` stays sibling of `Copy`.
- Keep-text-only → `parse.keep_text_effect` (does not fail honest leftovers).
- Work from `packages/rs` for cargo/CLI commands.

## File map

| Path | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/copy_spec.rs` | **Create** `CopySpec`, `CopyExcept` |
| `packages/rs/mtg-compiler/src/ir/type_change.rs` | **Create** `TypeChange` |
| `packages/rs/mtg-compiler/src/ir/effect.rs` | Reshape `BecomesCopy`, `Copy`, `Becomes` |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | `mod` + re-exports |
| `packages/rs/mtg-compiler/src/ir/duration.rs` | Emit `until your next turn`; parse aura-leaves fragment |
| `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` | `try_becomes_copy`, except parser, `try_copy`, `try_becomes` |
| `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` | Structural emit |
| `packages/rs/mtg-compiler/src/honest.rs` / `opaque.rs` / `fixture_status.rs` | Optional `text` radar + strip |
| `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs` | Anchor unit tests |
| `packages/rs/mtg-compiler/tests_unit/compile/opaque.rs` | Keep-text-only still radiates |
| Goldens | Wave 3/4 anchor slugs listed per task |

---

### Task 1: IR — `CopySpec` / `CopyExcept`; reshape `BecomesCopy` + `Copy`

**Files:**
- Create: `packages/rs/mtg-compiler/src/ir/copy_spec.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/opaque.rs` (constructor shape)

**Interfaces:**
- Produces:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CopyExcept {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_legendary: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toughness: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtypes: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_addition_to_other_types: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abilities: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopySpec {
    pub source: ObjectRef,
    #[serde(default, skip_serializing_if = "CopyExcept::is_empty")]
    pub except: CopyExcept,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<Duration>,
}

impl CopyExcept {
    pub fn is_empty(&self) -> bool { /* all fields default */ }
}

// Effect::BecomesCopy {
//   subject: Option<ObjectRef>,
//   spec: CopySpec,
//   text: Option<String>,
// }
// Effect::Copy {
//   what: ObjectRef,
//   text: Option<String>,
// }
```

- [ ] **Step 1: Add `copy_spec.rs`** with `CopySpec`, `CopyExcept`, `is_empty`, serde skips matching other IR structs.

- [ ] **Step 2: Wire `mod copy_spec` + `pub use copy_spec::{CopyExcept, CopySpec}` in `ir/mod.rs`.**

- [ ] **Step 3: Reshape `Effect::BecomesCopy` and `Effect::Copy`** in `effect.rs` to the fields above (`use crate::ir::copy_spec::CopySpec`).

- [ ] **Step 4: Fix all construction sites** that still use `BecomesCopy { text: String }` / `Copy { text: String }` to temporary keep-text forms:

```rust
Effect::BecomesCopy {
    subject: None,
    spec: CopySpec {
        source: ObjectRef::filter_text(""),
        except: CopyExcept::default(),
        duration: None,
    },
    text: Some(full.into()),
}
// Prefer: leave compile broken until Task 3; only fix unit/opaque tests that construct IR directly.
```

Update opaque test:

```rust
Effect::BecomesCopy {
    subject: None,
    spec: CopySpec {
        source: ObjectRef::filter_text("target artifact"),
        except: Default::default(),
        duration: None,
    },
    text: Some("until your next turn, it becomes a copy of target artifact".into()),
}
```

Radar rule: keep-text-only means `text: Some(_)` **and** incomplete structure — for Task 1, opaque match should still fire when `text.is_some()` (same as Pump residual). Adjust `is_bucket_a_keep_text` in Task 5.

- [ ] **Step 5: `cargo check -p mtg-compiler`** — Expected: errors at `try_becomes_copy` / `copy ` arm / emit / fixture_status until Tasks 3–5.

- [ ] **Step 6: Commit only if user asked**

---

### Task 2: Duration — printed “until your next turn” + aura-leaves parse

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/duration.rs`
- Test: add unit tests in same file under `#[cfg(test)]` or `tests_unit` if that module already has duration tests

**Interfaces:**
- Produces:

```rust
impl Duration {
    pub fn parse_english(s: &str) -> Option<Self> {
        // existing UEOT / until your next turn
        // also: "until this aura leaves the battlefield" ->
        //   AsLongAs { condition: Condition::RawCondition {
        //     text: "this Aura leaves the battlefield".into() } }
    }
    pub fn emit_english(&self) -> Option<String> {
        // UntilYourNextTurn => "until your next turn"  // NOT "until the end of your next turn"
        // AsLongAs RawCondition for aura => "until this Aura leaves the battlefield"
    }
}
```

- [ ] **Step 1: Write failing tests** for parse/emit of `until your next turn` and `until this Aura leaves the battlefield`.

- [ ] **Step 2: Run tests** — Expected: FAIL (emit still wrong / parse missing).

- [ ] **Step 3: Implement parse/emit** as above. Keep accepting `"until the end of your next turn"` on parse for robustness.

- [ ] **Step 4: Run tests** — Expected: PASS.

- [ ] **Step 5: Commit only if user asked**

---

### Task 3: Compile — typed `try_becomes_copy` + `CopyExcept` parser

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs`
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs`

**Interfaces:**
- Consumes: `CopySpec`, `CopyExcept`, `Duration`, `ObjectRef::from_printed`
- Produces: `fn try_becomes_copy(lower: &str, text: &str) -> Option<Effect>`
- Produces: `fn parse_copy_except(except_lower: &str, except_orig: &str) -> Option<CopyExcept>`

```rust
fn try_becomes_copy(lower: &str, text: &str) -> Option<Effect> {
    // Require " becomes a copy of "
    // Optional leading duration phrase (Duration::parse_english on prefix before subject)
    // Split subject | source | optional "except …"
    // subject = ObjectRef::from_printed(subject)
    // source = if starts with "target" | "up to one target" | "a second target" {
    //   ObjectRef::Target { filter: np::parse(source_phrase) }
    // } else {
    //   ObjectRef::from_printed(source_phrase) // "that creature"
    // }
    // except: parse_copy_except or default
    // On full close: text: None; else None from try_ (fall through) OR BecomesCopy keep-text
    // Prefer: return None if cannot close (caller may Clause); OR return keep-text BecomesCopy
    // Spec: parse failure → keep-text BecomesCopy { text: Some(full) }
}
```

Except mapping (anchors):

| Printed fragment | Field |
|------------------|--------|
| `his/its name is NAME` | `name` |
| `it isn't legendary` | `set_legendary: Some(false)` |
| `he's a legendary …` / bare `legendary` in type phrase | `set_legendary: Some(true)` |
| `N/M` before types | `power`/`toughness` |
| type words (`creature`, `artifact`, …) | `types` |
| subtype words (Human, Villain, …) | `subtypes` |
| `in addition to his/its other types` | `in_addition_to_other_types` |
| `has/gains vigilance` (etc.) | `keywords` |
| `"quoted"` | `abilities` |

- [ ] **Step 1: Write failing unit tests**

```rust
#[test]
fn absorbing_man_becomes_copy_typed() {
    let fx = parse_effect_text(
        "until your next turn, Absorbing Man becomes a copy of up to one target artifact, non-Aura enchantment, or land, except his name is Absorbing Man, he's a legendary 4/4 Human Villain creature in addition to his other types, and he has vigilance",
    );
    let Effect::BecomesCopy { subject, spec, text } = &fx[0] else { panic!("{:?}", fx); };
    assert!(text.is_none());
    assert!(matches!(subject, Some(ObjectRef::Filter { .. })));
    assert!(matches!(spec.duration, Some(Duration::UntilYourNextTurn)));
    assert_eq!(spec.except.name.as_deref(), Some("Absorbing Man"));
    assert_eq!(spec.except.set_legendary, Some(true));
    assert_eq!(spec.except.power.as_deref(), Some("4"));
    assert_eq!(spec.except.toughness.as_deref(), Some("4"));
    assert!(spec.except.in_addition_to_other_types);
    assert!(spec.except.keywords.iter().any(|k| k == "vigilance"));
}

#[test]
fn shuri_becomes_copy_not_legendary() {
    let fx = parse_effect_text(
        "Target artifact you control becomes a copy of a second target artifact you control until end of turn, except it isn't legendary",
    );
    let Effect::BecomesCopy { spec, text, .. } = &fx[0] else { panic!("{:?}", fx); };
    assert!(text.is_none());
    assert_eq!(spec.except.set_legendary, Some(false));
    assert!(matches!(spec.duration, Some(Duration::UntilEndOfTurn)));
}

#[test]
fn secret_invasion_becomes_copy_aura_duration() {
    let fx = parse_effect_text(
        "Enchanted creature becomes a copy of that creature until this Aura leaves the battlefield",
    );
    let Effect::BecomesCopy { spec, text, .. } = &fx[0] else { panic!("{:?}", fx); };
    assert!(text.is_none());
    assert!(matches!(spec.duration, Some(Duration::AsLongAs { .. })));
    assert!(matches!(spec.source, ObjectRef::Filter { .. } | ObjectRef::It));
}
```

Also update `becomes_copy_is_typed` to assert `text.is_none()` and structured fields.

- [ ] **Step 2: Run** `cargo test -p mtg-compiler absorbing_man_becomes_copy` — Expected: FAIL / compile error.

- [ ] **Step 3: Implement `try_becomes_copy` + `parse_copy_except`.** On incomplete except → `Effect::BecomesCopy { …, text: Some(full) }` with whatever closed, **or** pure keep-text (`subject: None`, empty source filter text, `text: Some(full)`). Prefer pure keep-text if source cannot parse.

- [ ] **Step 4: Run unit tests** — Expected: PASS for the three anchors + Taskmaster variant if added.

- [ ] **Step 5: Commit only if user asked**

---

### Task 4: Compile — typed `Copy`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` (replace `starts_with("copy ")` arm)
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs`

**Interfaces:**

```rust
fn try_copy(lower: &str, text: &str) -> Option<Effect> {
    // "copy that spell" -> what = ObjectRef::filter_text("that spell")
    // "copy target …" -> ObjectRef::Target { filter: np::parse(rest) }
    // text: None on close; else Some(full)
}
```

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn fin_fang_copy_that_spell() {
    let fx = parse_effect_text("copy that spell");
    assert!(matches!(
        &fx[0],
        Effect::Copy { what: ObjectRef::Filter { filter }, text: None }
            if filter.text.as_deref() == Some("that spell")
    ));
}

#[test]
fn echo_copy_target_ability() {
    let fx = parse_effect_text(
        "Copy target activated or triggered ability you control from a creature source",
    );
    let Effect::Copy { what, text } = &fx[0] else { panic!("{:?}", fx); };
    assert!(text.is_none());
    assert!(matches!(what, ObjectRef::Target { .. } | ObjectRef::Filter { .. }));
}
```

- [ ] **Step 2: Implement `try_copy`; wire instead of bare `Copy { text }`.**

- [ ] **Step 3: Run tests** — Expected: PASS.

- [ ] **Step 4: Commit only if user asked**

---

### Task 5: Decompile + honest/opaque/fixture_status (wave 3)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs`
- Modify: `packages/rs/mtg-compiler/src/honest.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/opaque.rs`
- Modify: `packages/rs/mtg-compiler/src/fixture_status.rs`
- Modify: `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs` (optional emit test)

**Interfaces:**
- Emit `BecomesCopy`: if `text` Some → echo; else `duration? + subject + "becomes a copy of" + source + except phrase`.
- Emit except order: name → legendary → P/T+types/subtypes (+ in addition) → keywords → abilities.
- Emit `Copy`: `copy {what}` via `ObjectRef::emit_short` / NP emit for Target filters.
- Strip: clear `text` when emit-complete (duration present if required by axes? — for copy: subject optional, source present, except fields emit, duration optional).
- `is_bucket_a_keep_text`: `BecomesCopy { text: Some(t), .. }` / `Copy { text: Some(t), .. }` / `Becomes { text: Some(t), .. }` when non-empty.
- `fixture_status` swallowed: same optional text pattern as `Pump`.
- Teamwork completeness: treat `BecomesCopy { text: Some(_), .. }` as incomplete (like Pump).

- [ ] **Step 1: Implement emit helpers** `emit_copy_except`, `emit_object_ref_as_source` (Target → NP filter emit).

- [ ] **Step 2: Wire honest strip** for `BecomesCopy` / `Copy` clearing `text` when complete.

- [ ] **Step 3: Update opaque + fixture_status** for `text: Option<String>` shapes.

- [ ] **Step 4: `cargo test -p mtg-compiler --tests`** — Expected: unit PASS; golden harness may FAIL until Task 6.

- [ ] **Step 5: Commit only if user asked**

---

### Task 6: Wave 3 goldens + baseline

**Files:** rewrite via CLI:
- `absorbing-man`
- `taskmaster-mercenary-mimic`
- `shuri-wakandan-inventor`
- `secret-invasion`
- `fin-fang-foom`
- `echo-perceptive-prodigy`
- `scientist-supreme-of-a-i-m`

**Commands** (from `packages/rs`):

```bash
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden <slug>
```

- [ ] **Step 1: Batch `write-golden` for the seven slugs.**

- [ ] **Step 2: Assert** goldens show structured `becomes_copy` / `copy` (no sole `"text"` payload on anchors).

- [ ] **Step 3: Run**

```bash
cargo test -p mtg-compiler --tests
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- check-baseline msh
```

Expected: PASS; baseline unchanged or better. If honest drops, debug round-trip (except emit / duration wording) before proceeding.

- [ ] **Step 4: Tick wave 3 success notes** in `docs/superpowers/specs/2026-08-15-effect-semantic-cr-wave3-4-design.md`.

- [ ] **Step 5: Commit only if user asked**

---

### Task 7: IR — `TypeChange`; reshape `Becomes`

**Files:**
- Create: `packages/rs/mtg-compiler/src/ir/type_change.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`

**Interfaces:**

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TypeChange {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtypes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toughness: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abilities: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_addition_to_other_types: bool,
}

// Effect::Becomes {
//   subject: Option<ObjectRef>,
//   change: TypeChange,
//   duration: Option<Duration>,
//   text: Option<String>,
// }
```

- [ ] **Step 1: Add module + reshape `Becomes`.**

- [ ] **Step 2: `cargo check -p mtg-compiler`** — Expected: errors at `try_becomes` / emit.

- [ ] **Step 3: Commit only if user asked**

---

### Task 8: Compile + decompile `Becomes` (wave 4 anchors)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` (`try_becomes`)
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs`
- Modify: `packages/rs/mtg-compiler/src/honest.rs` / `opaque.rs` / `fixture_status.rs`
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs`

**Interfaces:**

```rust
fn try_becomes(lower: &str, text: &str) -> Option<Effect> {
    // Skip if " becomes a copy of "
    // Patterns:
    // 1) SUBJECT becomes a SUBTYPES... with base power and toughness N/M and gains KW… [duration]
    // 2) SUBJECT becomes a N/M TYPES... with KW and "quoted" [duration]
    // Map into TypeChange; duration via Duration::parse_english
    // Failure → Becomes { text: Some(full), change: Default, … }
}
```

- [ ] **Step 1: Failing tests** for Reptil + Iron Man Armor effect sentences (from oracle snippets).

```rust
#[test]
fn reptil_becomes_dinosaur_typed() {
    let fx = parse_effect_text(
        "Until end of turn, Reptil becomes a Dinosaur Hero with base power and toughness 3/5 and gains reach and vigilance",
    );
    let Effect::Becomes { subject, change, duration, text } = &fx[0] else { panic!("{:?}", fx); };
    assert!(text.is_none());
    assert!(matches!(duration, Some(Duration::UntilEndOfTurn)));
    assert_eq!(change.power.as_deref(), Some("3"));
    assert_eq!(change.toughness.as_deref(), Some("5"));
    assert!(change.subtypes.iter().any(|s| s == "Dinosaur"));
    assert!(change.keywords.iter().any(|k| k == "reach"));
}

#[test]
fn iron_man_armor_becomes_typed() {
    let fx = parse_effect_text(
        r#"it becomes a 0/0 Construct Hero artifact creature with flying and "This creature gets +1/+1 for each artifact you control" until end of turn"#,
    );
    let Effect::Becomes { change, duration, text, .. } = &fx[0] else { panic!("{:?}", fx); };
    assert!(text.is_none());
    assert!(matches!(duration, Some(Duration::UntilEndOfTurn)));
    assert_eq!(change.power.as_deref(), Some("0"));
    assert!(change.types.iter().any(|t| t == "artifact"));
    assert!(!change.abilities.is_empty());
}
```

- [ ] **Step 2: Implement parse + structural emit + strip.**

- [ ] **Step 3: Run unit tests** — Expected: PASS.

- [ ] **Step 4: Optional Continuous slice** — only if Storm Windrider’s continuous paragraph is exactly grant-flying UEOT and can become `GrantKeyword` without new IR; otherwise leave Continuous (document in report). Do **not** force Frozen / Cosmic Awareness.

- [ ] **Step 5: Commit only if user asked**

---

### Task 9: Wave 4 goldens + baseline + spec tick

**Files:** rewrite:
- `reptil-dinomorpher`
- `iron-man-armor`
- plus Storm Windrider **only if** Task 8 migrated it

**Commands:** same `write-golden` / `check-baseline msh` as Task 6.

- [ ] **Step 1: `write-golden` touched slugs.**

- [ ] **Step 2: `cargo test -p mtg-compiler --tests` + `check-baseline msh`** — Expected: PASS.

- [ ] **Step 3: Tick wave 3–4 success criteria** in design + parent `effect-semantic-cr-design.md` analytics line (becomes-copy queryable).

- [ ] **Step 4: Commit only if user asked**

---

## Plan self-review

**Spec coverage:** Wave 3 CopySpec/CopyExcept/Copy → Tasks 1–6; Duration notes → Task 2; Wave 4 TypeChange/Becomes → Tasks 7–9; Continuous optional → Task 8 step 4; honesty/opaque → Tasks 5 & 8.

**Placeholders:** None; anchors and field tables concrete.

**Type consistency:** `CopySpec.{source,except,duration}`; `CopyExcept` fields as spec; `Copy.{what,text}`; `Becomes.{subject,change,duration,text}`; `TypeChange` mirrors CopyExcept type payload without `set_legendary`/`name` (name/legendary are copy-except only).
