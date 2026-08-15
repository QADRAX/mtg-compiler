# ObjectMatch CR layers (wave 1) — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Reshape `ObjectFilter` into nested CR-aligned `ObjectMatch` and teach `np::{parse,emit}` wave-1 grammar (`card`/`spell`, type OR, opponent / defending-player controllers) so MSH goldens stop using opaque `text` for those NPs.

**Architecture:** One breaking IR reshape (nested JSON, no dual fields). Keep `pub type ObjectFilter = ObjectMatch` as a short alias so call-site type names stay stable while field paths move under `characteristics` / `context` / `selection`. Extend existing `np` only — no second NP brain. Leave `ReturnToHand.from` as-is (wave 3). Leave quantities / NumPred / distributed `noncreature … or …` for later waves.

**Tech Stack:** Rust (`mtg-compiler`), `serde` camelCase JSON, `np::{parse,emit}`, CLI `write-golden` / `check-baseline msh` from `packages/rs`.

**Spec:** `docs/superpowers/specs/2026-08-15-object-match-cr-design.md`

## Global Constraints

- Nested layers: `kind`/`zone`, `characteristics`, `context`, `selection`, residual `text`.
- No dual serialization / flat+nested compat fields.
- `ControllerRef` enum — no free-string controllers for new values (`you` / `opponent` / `defending_player`).
- Wave 1 grammar only: trailing `card`/`spell`; type OR; `an opponent controls`; `defending player controls`.
- Out of scope this plan: `QuantitySpec` beyond today’s `one_or_more` string migrate; `NumPred`; collapsing `from`; boolean AST; Guerrilla Gorilla distributed `noncreature`.
- MSH baseline: `honestOk` and `goldenCount` must not drop.
- Work from `packages/rs`. Commit only if the user explicitly asks.
- Do **not** rewrite UTF-8 oracle/source files with PowerShell `Set-Content` (use Rust/`\u{…}` or Node).

## File map

| File | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/filter.rs` | `ObjectMatch` + nested types; `ObjectFilter` alias; helpers on `ObjectRef` |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | Re-export new types |
| `packages/rs/mtg-compiler/src/np/{mod,parse,emit}.rs` | Field-path updates + wave-1 grammar |
| `packages/rs/mtg-compiler/src/compile/**`, `decompile/**`, `tests_unit/**` | All `ObjectFilter { … }` / field accesses |
| `fixtures/cards/**/game-line.json` | Batch rewrite via `write-golden` |

---

### Task 1: IR — nested `ObjectMatch` + compile inventory

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`
- Touch every `ObjectFilter {` / `.types` / `.controller` / `.targeted` / … site until `cargo check` is clean (compiler is the inventory)

**Interfaces:**
- Produces:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ObjectMatch {
    #[serde(default, skip_serializing_if = "ObjectKind::is_permanent")]
    pub kind: ObjectKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<Zone>,
    #[serde(default, skip_serializing_if = "Characteristics::is_empty")]
    pub characteristics: Characteristics,
    #[serde(default, skip_serializing_if = "MatchContext::is_empty")]
    pub context: MatchContext,
    #[serde(default, skip_serializing_if = "Selection::is_empty")]
    pub selection: Selection,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

pub type ObjectFilter = ObjectMatch;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ObjectKind {
    #[default]
    Permanent,
    Card,
    Spell,
    Source,
    Player,
    AnyTarget,
}

impl ObjectKind {
    pub fn is_permanent(&self) -> bool {
        matches!(self, Self::Permanent)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    Battlefield,
    Graveyard,
    Hand,
    Library,
    Exile,
    Stack,
    Command,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Characteristics {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_types: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtypes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_subtypes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MatchContext {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller: Option<ControllerRef>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub another: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nontoken: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub status: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub you_and_other: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bare_plural: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControllerRef {
    You,
    Opponent,
    EachOpponent,
    DefendingPlayer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub targeted: bool,
    /// Wave 1: keep string `"one_or_more"` (typed `QuantitySpec` is wave 2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<String>,
}
```

Implement `Characteristics::is_empty`, `MatchContext::is_empty`, `Selection::is_empty` as private helpers (all default / empty collections / false flags).

Update `ObjectRef` helpers:

```rust
pub fn target_creature() -> Self {
    Self::Target {
        filter: ObjectMatch {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            ..Default::default()
        },
    }
}

pub fn target_creature_you_control() -> Self {
    Self::Target {
        filter: ObjectMatch {
            characteristics: Characteristics {
                types: vec!["creature".into()],
                ..Default::default()
            },
            context: MatchContext {
                controller: Some(ControllerRef::You),
                ..Default::default()
            },
            ..Default::default()
        },
    }
}
```

Drop unused flat fields `players` (if nothing reads it after grep — if still used, move under `context.players: Option<String>` temporarily; prefer deleting if dead).

- [ ] **Step 1: Replace `ObjectFilter` struct body with nested types above; keep `pub type ObjectFilter = ObjectMatch`**

- [ ] **Step 2: Re-export from `ir/mod.rs`:**

```rust
pub use filter::{
    Characteristics, ControllerRef, Count, MatchContext, ObjectFilter, ObjectKind,
    ObjectMatch, ObjectRef, Quantity, Recipient, Selection, Zone,
};
```

- [ ] **Step 3: `cargo check -p mtg-compiler 2>&1`** — expect many field errors; fix every site by remapping:

| Old | New |
|-----|-----|
| `f.types` | `f.characteristics.types` |
| `f.not_types` | `f.characteristics.not_types` |
| `f.subtypes` | `f.characteristics.subtypes` |
| `f.not_subtypes` | `f.characteristics.not_subtypes` |
| `f.keywords` | `f.characteristics.keywords` |
| `f.controller = Some("you".into())` | `f.context.controller = Some(ControllerRef::You)` |
| `f.controller.as_deref() == Some("you")` | `f.context.controller == Some(ControllerRef::You)` |
| `f.another` / `nontoken` / `status` / `you_and_other` / `bare_plural` | under `f.context.*` |
| `f.targeted` / `f.quantity` | under `f.selection.*` |
| `f.text` | stays top-level |

Struct literals:

```rust
// before
ObjectFilter {
    types: vec!["creature".into()],
    controller: Some("you".into()),
    targeted: true,
    ..Default::default()
}

// after
ObjectMatch {
    characteristics: Characteristics {
        types: vec!["creature".into()],
        ..Default::default()
    },
    context: MatchContext {
        controller: Some(ControllerRef::You),
        ..Default::default()
    },
    selection: Selection {
        targeted: true,
        ..Default::default()
    },
    ..Default::default()
}
```

Update `np::filter_text` to set only `text`.

- [ ] **Step 4: Run** `cargo test -p mtg-compiler --lib`  
  Expected: PASS (unit tests updated). Fixture JSON still flat — do **not** run golden/baseline yet (Task 3).

- [ ] **Step 5: Commit only if user asked**

---

### Task 2: `np` wave-1 grammar — tests first, then parse/emit

**Files:**
- Modify: `packages/rs/mtg-compiler/src/np/parse.rs`
- Modify: `packages/rs/mtg-compiler/src/np/emit.rs`
- Modify: existing `#[cfg(test)]` modules in those files

**Interfaces:**
- Consumes: nested `ObjectMatch`
- Produces: parse/emit round-trips for wave-1 NPs below

- [ ] **Step 1: Write failing tests in `np/parse.rs`**

```rust
#[test]
fn parse_target_artifact_or_enchantment_card() {
    let f = parse("target artifact or enchantment card");
    assert_eq!(f.kind, ObjectKind::Card);
    assert_eq!(f.characteristics.types, vec!["artifact", "enchantment"]);
    assert!(f.selection.targeted);
    assert!(f.text.is_none());
}

#[test]
fn parse_target_villain_card() {
    let f = parse("target Villain card");
    assert_eq!(f.kind, ObjectKind::Card);
    assert_eq!(f.characteristics.subtypes, vec!["Villain"]);
    assert!(f.selection.targeted);
    assert!(f.text.is_none());
}

#[test]
fn parse_target_creature_an_opponent_controls() {
    let f = parse("target creature an opponent controls");
    assert_eq!(f.characteristics.types, vec!["creature"]);
    assert_eq!(f.context.controller, Some(ControllerRef::Opponent));
    assert!(f.selection.targeted);
    assert!(f.text.is_none());
}

#[test]
fn parse_target_creature_defending_player_controls() {
    let f = parse("target creature defending player controls");
    assert_eq!(f.characteristics.types, vec!["creature"]);
    assert_eq!(f.context.controller, Some(ControllerRef::DefendingPlayer));
    assert!(f.selection.targeted);
    assert!(f.text.is_none());
}

#[test]
fn parse_target_creature_you_control_still_works() {
    let f = parse("target creature you control");
    assert_eq!(f.characteristics.types, vec!["creature"]);
    assert_eq!(f.context.controller, Some(ControllerRef::You));
    assert!(f.selection.targeted);
}
```

- [ ] **Step 2: Write failing emit tests in `np/emit.rs`**

```rust
#[test]
fn emit_artifact_or_enchantment_card_targeted() {
    let f = ObjectMatch {
        kind: ObjectKind::Card,
        characteristics: Characteristics {
            types: vec!["artifact".into(), "enchantment".into()],
            ..Default::default()
        },
        selection: Selection {
            targeted: true,
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(
        emit(&f, VerbNumber::Singular).as_deref(),
        Some("target artifact or enchantment card")
    );
}

#[test]
fn emit_creature_opponent_controls_targeted() {
    let f = ObjectMatch {
        characteristics: Characteristics {
            types: vec!["creature".into()],
            ..Default::default()
        },
        context: MatchContext {
            controller: Some(ControllerRef::Opponent),
            ..Default::default()
        },
        selection: Selection {
            targeted: true,
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(
        emit(&f, VerbNumber::Singular).as_deref(),
        Some("target creature an opponent controls")
    );
}

#[test]
fn emit_defending_player_controls() {
    let f = ObjectMatch {
        characteristics: Characteristics {
            types: vec!["creature".into()],
            ..Default::default()
        },
        context: MatchContext {
            controller: Some(ControllerRef::DefendingPlayer),
            ..Default::default()
        },
        selection: Selection {
            targeted: true,
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(
        emit(&f, VerbNumber::Singular).as_deref(),
        Some("target creature defending player controls")
    );
}
```

- [ ] **Step 3: Run** `cargo test -p mtg-compiler --lib np::`  
  Expected: FAIL on new tests

- [ ] **Step 4: Implement parse (inside `parse_core`, after article/status/with stripping, before head resolve)**

Controller suffixes (order matters — longer first):

```rust
if let Some(r) = s.strip_suffix(" defending player controls") {
    f.context.controller = Some(ControllerRef::DefendingPlayer);
    s = r.trim();
    // mirror strip on `o`
} else if let Some(r) = s.strip_suffix(" an opponent controls") {
    f.context.controller = Some(ControllerRef::Opponent);
    s = r.trim();
} else if let Some(r) = s.strip_suffix(" you control") {
    f.context.controller = Some(ControllerRef::You);
    s = r.trim();
}
```

Kind suffixes (after controller strip, before `or` / single-token head):

```rust
if let Some(r) = s.strip_suffix(" card") {
    f.kind = ObjectKind::Card;
    s = r.trim();
} else if let Some(r) = s.strip_suffix(" spell") {
    f.kind = ObjectKind::Spell;
    s = r.trim();
}
```

Keep existing type-OR branch (`parts.len() == 2 && all is_card_type`). After kind strip, `"artifact or enchantment"` must hit that branch. For `"Villain card"` → kind Card + subtype Villain via existing single-token path.

Do **not** set `zone` from NP in wave 1 (effect `from` remains source of truth).

- [ ] **Step 5: Implement emit**

Extend `filter_head_singular` (already joins `types` with `" or "`).

After head assembly, append kind word:

```rust
if matches!(filter.kind, ObjectKind::Card) {
    head = format!("{head} card");
} else if matches!(filter.kind, ObjectKind::Spell) {
    head = format!("{head} spell");
}
```

Controller phrases (replace `"you control"`-only branches):

```rust
fn controller_phrase(c: ControllerRef) -> &'static str {
    match c {
        ControllerRef::You => "you control",
        ControllerRef::Opponent => "an opponent controls",
        ControllerRef::EachOpponent => "each opponent controls",
        ControllerRef::DefendingPlayer => "defending player controls",
    }
}
```

Use for both targeted and non-targeted paths when `context.controller` is `Some`.

- [ ] **Step 6: Run** `cargo test -p mtg-compiler --lib np::`  
  Expected: PASS

- [ ] **Step 7: Run** `cargo test -p mtg-compiler --tests`  
  Expected: many golden JSON shape failures (nested vs flat) and/or improved typed filters — proceed to Task 3

- [ ] **Step 8: Commit only if user asked**

---

### Task 3: Rewrite goldens + verify wave-1 `text` cleared + baseline

**Files:**
- Rewrite: `fixtures/cards/**/game-line.json` via CLI (not hand-edit)
- Verify specifically:
  - `fixtures/cards/sets/msh/white-widow-free-agent/game-line.json` — GY mode filter typed (counters mode may still be `text` until wave 2)
  - `fixtures/cards/sets/msh/decoy-ploy/game-line.json`
  - `fixtures/cards/sets/msh/go-nuts/game-line.json`
  - `fixtures/cards/sets/msh/captain-america-s-shield/game-line.json` (defending player)

**Still allowed `text` after wave 1 (do not block):**
- `each of up to two target creatures` (wave 2)
- `target noncreature artifact or noncreature enchantment` (wave 4)
- `… until this enchantment leaves the battlefield` duration glued into filter (separate duration IR)
- Red Guardian long relative clause

- [ ] **Step 1: From `packages/rs`, rewrite goldens**

```bash
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden --all
```

(If CLI flag differs, use the same invocation used in the prior ObjectFilter NP wave.)

- [ ] **Step 2: Spot-check expected shapes**

White Widow GY mode:

```json
"filter": {
  "kind": "card",
  "characteristics": { "types": ["artifact", "enchantment"] },
  "selection": { "targeted": true }
}
```

(`from: "graveyard"` may remain on the effect.)

Go Nuts fight filter:

```json
"filter": {
  "characteristics": { "types": ["creature"] },
  "context": { "controller": "opponent" },
  "selection": { "targeted": true }
}
```

Decoy Ploy:

```json
"filter": {
  "kind": "card",
  "characteristics": { "subtypes": ["Villain"] },
  "selection": { "targeted": true }
}
```

- [ ] **Step 3: Run full tests**

```bash
cargo test -p mtg-compiler --tests
```

Expected: PASS

- [ ] **Step 4: Baseline**

```bash
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- check-baseline msh
```

Expected: ok; `honestOk` / `goldenCount` ≥ pinned (`160` / `159` at plan time — must not drop).

Optional sanity:

```bash
cargo run -q -p mtg-compiler-cli --bin honest_hist -- msh
```

- [ ] **Step 5: Commit only if user asked**

---

## Self-review (plan vs spec)

| Spec requirement | Task |
|------------------|------|
| Nested ObjectMatch layers | Task 1 |
| Rename + optional alias | Task 1 (`ObjectFilter = ObjectMatch`) |
| ControllerRef enum | Task 1 |
| Wave-1 parse/emit: card/spell, type OR, opponent, defending player | Task 2 |
| Migrate White Widow / Decoy / Go Nuts (+ defending player) | Task 3 |
| `from` collapse deferred | Explicit non-goal |
| Quantities / NumPred / boolean AST deferred | Explicit non-goal |
| Baseline hold | Task 3 |
| Single `np` path | Task 2 only extends `np` |

**Defaults locked:** nested JSON; alias kept; `from` stays until wave 3; wave-1 `selection.quantity` remains `Option<String>` (`"one_or_more"`).
