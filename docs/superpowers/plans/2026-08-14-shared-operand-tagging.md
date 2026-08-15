# Shared Operand Tagging Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Break IR to 0.2.0 so tokens are `AsPermanent`, triggers use `TriggerEvent`, and all effects share `ObjectRef`/`Count`/`Restriction`; close Alien Invasion as the only golden.

**Architecture:** Shared operand types in `filter.rs` + `ability.rs`. `CreateToken.token_blueprint` is `Box<AsPermanent>` (serde-transparent) to break the `Effect → Ability → Effect` size cycle. `parse_effect_text` splits instructions outside quotes, then parses each chunk. No card-specific Alien Invasion pattern. Delete premature `game-line.json` files; recreate one golden.

**Tech Stack:** Rust `mtg-compiler`, JSON Schema `schema/`, catalogs `keywords-702.json` / `predefined-tokens.json`, Node tree renderer `packages/js/mtg-scryfall/lib/game-line-md.mjs`.

## Global Constraints

- Follow `docs/superpowers/specs/2026-08-14-shared-operand-tagging-design.md` verbatim.
- IR version `0.2.0`. Breaking JSON. No parallel `when` string, no `on: string`, no `TokenAbility`.
- Layer A: 100% of remaining `compileGolden: true` (only Alien Invasion).
- Do not run `write-golden --all`.
- Decompile keeps `oracleParagraph` / `create_token.text`. Do not change `typedRatio`.
- Do not commit unless the user asks (skip per-task commit steps).
- Out of scope: re-golden other cards, intervening-if parse, 607 `it` linking, `Effect::MustAttack`, damage→ObjectRef, envelope struct.

## File map

| File | Role |
|---|---|
| `packages/rs/mtg-compiler/src/ir/filter.rs` | `ObjectRef`, `Count`; `Quantity::ForEach { count }` |
| `packages/rs/mtg-compiler/src/ir/object.rs` | Drop `TokenBlueprint`/`TokenAbility`; `AsPermanentKind::TokenBlueprint`; optional `predefined`/`state` |
| `packages/rs/mtg-compiler/src/ir/ability.rs` | `Restriction`, `TriggerEvent`; `TriggeredAbility.when: Option<TriggerEvent>`; `restrictions` on trigger/static |
| `packages/rs/mtg-compiler/src/ir/effect.rs` | `PutCounters { on: ObjectRef, quantity: Quantity }`; `CreateToken.token_blueprint: Option<Box<AsPermanent>>` |
| `packages/rs/mtg-compiler/src/ir/game_line.rs` | `IR_VERSION = "0.2.0"` |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | Re-exports |
| `packages/rs/mtg-compiler/src/compile/keywords_702.rs` | `is_keyword(slug)` from catalog |
| `packages/rs/mtg-compiler/src/compile/effect_text.rs` | Quote-aware split; catalog `with`; put_counters ObjectRef/Count |
| `packages/rs/mtg-compiler/src/compile/patterns/*.rs` | `TriggerEvent` + new `PutCounters` |
| `packages/rs/mtg-compiler/src/compile/opaque.rs` | Walk nested token abilities; `restrictions` once_per_turn |
| `schema/game-line.schema.json` | `irVersion` 0.2.0 |
| `packages/js/mtg-scryfall/lib/game-line-md.mjs` | Tree labels |
| `fixtures/cards/*/game-line.json` | Delete all except new Alien Invasion |
| `fixtures/cards/alien-invasion/` | Sole golden |

---

### Task 1: IR 0.2.0 types

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/object.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/ability.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/game_line.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`
- Modify: `schema/game-line.schema.json` (`irVersion` const `0.2.0`)
- Modify: every `TriggeredAbility` / `PutCounters` / `CreateToken` / `Quantity::ForEach` literal so the crate compiles (patterns, `effect_text.rs`, `opaque.rs`)

**Interfaces:**
- Produces:
  - `ObjectRef::{It, This, You, Target { filter: ObjectFilter }, Filter { filter: ObjectFilter }}`
  - `Count::{Objects { filter }, Counters { counter: String, on: ObjectRef }}`
  - `Quantity::{Fixed { amount }, ForEach { count: Count }}`
  - `Restriction::{MustAttack, OncePerTurn}`
  - `TriggerEvent { event: String, player: Option<String>, filter: Option<ObjectFilter>, text: Option<String> }`
  - `AsPermanent { kind: AsPermanent \| TokenBlueprint, predefined: Option<String>, state: Option<ObjectState>, abilities: Vec<Ability> }`
  - `Effect::PutCounters { counter, on: ObjectRef, quantity: Quantity }`
  - `Effect::CreateToken { text, quantity, token_blueprint: Option<Box<AsPermanent>> }`
  - `Ability::TriggeredAbility { when: Option<TriggerEvent>, condition: Option<Condition>, restrictions: Vec<Restriction>, effects, modal, limits, oracle_paragraph }`
  - `Ability::StaticAbility { restrictions: Vec<Restriction>, ... }`
- Consumes: existing `ObjectFilter`, `Ability`, `Effect`

- [ ] **Step 1: Replace `Quantity` and add `ObjectRef`/`Count` in `filter.rs`**

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum ObjectRef {
    It,
    This,
    You,
    Target { filter: ObjectFilter },
    Filter { filter: ObjectFilter },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Count {
    Objects { filter: ObjectFilter },
    Counters { counter: String, on: ObjectRef },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Quantity {
    Fixed { amount: i64 },
    ForEach { count: Count },
}
```

Helpers: `ObjectRef::it()`, `this()`, `target_creature_you_control()` (`types=["creature"]`, `controller="you"`).

- [ ] **Step 2: `Restriction` + `TriggerEvent` in `ability.rs`; change `TriggeredAbility`/`StaticAbility`**

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Restriction {
    MustAttack,
    OncePerTurn,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TriggerEvent {
    pub event: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<ObjectFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl TriggerEvent {
    pub fn named(event: impl Into<String>) -> Self { /* event only */ }
    pub fn begin_combat_you() -> Self {
        Self { event: "begin_combat".into(), player: Some("you".into()), filter: None, text: None }
    }
    pub fn raw(text: impl Into<String>) -> Self {
        Self { event: "raw".into(), player: None, filter: None, text: Some(text.into()) }
    }
}
```

`TriggeredAbility.when: Option<TriggerEvent>`. Add `condition: Option<Condition>`, `restrictions: Vec<Restriction>` (`skip_serializing_if` empty/none). Remove using `limits.once_per_turn` in new emitters (field may remain on `AbilityLimits` unused). `StaticAbility.restrictions: Vec<Restriction>`, `effects` `skip_serializing_if` empty.

Keep `AbilityLimits.once_per_turn` on the struct (do not emit it).

- [ ] **Step 3: Unify `AsPermanent`; drop `TokenBlueprint`/`TokenAbility`**

`AsPermanentKind { AsPermanent, TokenBlueprint }`.

```rust
pub struct AsPermanent {
    pub kind: AsPermanentKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predefined: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<ObjectState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abilities: Vec<Ability>,
}
```

`AsPermanent::new` keeps `kind: AsPermanent` and `state: Some(state)` (play lines still have state). Add `AsPermanent::token(state, abilities)` and `AsPermanent::predefined_token(slug)`.

Play-line `AsPermanent::new` currently requires `ObjectState` not `Option` — wrap as `Some(state)`.

- [ ] **Step 4: Change `Effect::PutCounters` and `CreateToken`**

```rust
PutCounters {
    counter: String,
    on: ObjectRef,
    quantity: Quantity,
}
CreateToken {
    text: String,
    quantity: Option<Quantity>,
    token_blueprint: Option<Box<AsPermanent>>,
}
```

`create_token_opaque` sets `token_blueprint: None`. Import `AsPermanent` from `object`, not `TokenBlueprint`.

- [ ] **Step 5: `IR_VERSION = "0.2.0"`; schema `irVersion` const `"0.2.0"`; re-exports in `ir/mod.rs` (`ObjectRef`, `Count`, `Restriction`, `TriggerEvent`). Remove `TokenAbility`/`TokenBlueprint` exports.**

- [ ] **Step 6: Mechanical compile fixes** (crate must compile)

Every `Ability::TriggeredAbility { when: Some("slug".into()), ... }` → `when: Some(TriggerEvent::named("slug"))` except begin_combat → `TriggerEvent::begin_combat_you()`. Generic unknown → `TriggerEvent::raw(text)`. `when: None` stays `None`. Add `condition: None`, `restrictions: vec![]` on every trigger/static literal.

Every `PutCounters { counter, amount, on: "..." }` → `quantity: Quantity::Fixed { amount }`, `on:`:

| old `on` | new |
|---|---|
| `"self"` | `ObjectRef::This` |
| `"it"` (if any) | `ObjectRef::It` |
| `"target"` / `"target_creature_you_control"` | `ObjectRef::target_creature_you_control()` |
| `"each"` | `ObjectRef::Filter { filter: ObjectFilter { types: ["creature"], ..default } }` — keep as `This` if oracle was “this”; landfall/white-widow used `"each"` — use `ObjectRef::Filter { filter: ObjectFilter { text: Some("each".into()), .. } }` only if needed; prefer `target_creature_you_control` / `This` from the actual oracle in that file |
| `"other"` | `ObjectRef::Filter { filter: ObjectFilter { text: Some("other".into()), .. } }` |
| `"Colleen Wing"` | `ObjectRef::Filter { filter: ObjectFilter { text: Some("Colleen Wing".into()), .. } }` |

`Quantity::ForEach { filter }` → `Quantity::ForEach { count: Count::Objects { filter } }`.

`TokenBlueprint { predefined: Some(slug), .. }` → `Box::new(AsPermanent::predefined_token(slug))`.

Custom token blueprint → `Box::new(AsPermanent::token(state, vec![Ability::keyword(kw), ...]))`.

`bp.state` / `bp.predefined` in tests: `AsPermanent` fields (state is `Option`).

- [ ] **Step 7: `cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml`**

Expected: compiles. Golden test fails until Task 6 (no Alien Invasion yet, or `checked > 0` fails after deleting goldens — do not delete goldens until Task 6). This task does **not** delete fixtures.

---

### Task 2: Quote-aware split + token `with` + put_counters Count

**Files:**
- Create: `packages/rs/mtg-compiler/src/compile/keywords_702.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/mod.rs` (`mod keywords_702`)
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text.rs`

**Interfaces:**
- Consumes: `ObjectRef`, `Count`, `Quantity`, `AsPermanent`, `Restriction`, `Ability`, `keywords-702.json`
- Produces: `parse_effect_text` splits outside quotes; structured Alien Invasion chunks

- [ ] **Step 1: Failing tests in `effect_text.rs` `mod tests`**

```rust
#[test]
fn splits_quoted_create_then_put_counters() {
    let fx = parse_effect_text(
        r#"create a 1/1 red Alien creature token with haste and "This token attacks each combat if able." Put a +1/+1 counter on it for each invasion counter on this enchantment, then put an invasion counter on this enchantment"#,
    );
    assert_eq!(fx.len(), 3);
    match &fx[0] {
        Effect::CreateToken { token_blueprint: Some(bp), quantity: Some(Quantity::Fixed { amount: 1 }), .. } => {
            assert_eq!(bp.kind, AsPermanentKind::TokenBlueprint);
            let st = bp.state.as_ref().unwrap();
            assert_eq!(st.subtypes, ["Alien"]);
            assert_eq!(st.keywords, ["haste"]);
            assert!(bp.abilities.iter().any(|a| matches!(a, Ability::KeywordAbility { keyword } if keyword == "haste")));
            assert!(bp.abilities.iter().any(|a| matches!(a, Ability::StaticAbility { restrictions, .. } if restrictions == &[Restriction::MustAttack])));
        }
        other => panic!("{other:?}"),
    }
    match &fx[1] {
        Effect::PutCounters { counter, on: ObjectRef::It, quantity: Quantity::ForEach { count: Count::Counters { counter: c, on: ObjectRef::This } } } => {
            assert_eq!(counter, "+1/+1");
            assert_eq!(c, "invasion");
        }
        other => panic!("{other:?}"),
    }
    match &fx[2] {
        Effect::PutCounters { counter, on: ObjectRef::This, quantity: Quantity::Fixed { amount: 1 } } => {
            assert_eq!(counter, "invasion");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn with_non_keyword_stays_opaque() {
    let fx = parse_effect_text(r#"create a 1/1 red Alien creature token with haste and "unknown grant.""#);
    match &fx[0] {
        Effect::CreateToken { token_blueprint: None, .. } => {}
        other => panic!("{other:?}"),
    }
}
```

Update `create_predefined_treasure_for_each` to `Quantity::ForEach { count: Count::Objects { filter } }` and `bp.predefined` on `AsPermanent`. Custom villain test: `bp.state.as_ref()`.

- [ ] **Step 2: Run tests — expect FAIL** (wrong len / fake keywords / compile error on old ForEach)

Run: `cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml splits_quoted_create_then_put_counters -- --nocapture`

- [ ] **Step 3: `keywords_702.rs`**

Same `OnceLock` include pattern as `predefined_tokens.rs`, parse `{ "keywords": { "haste": ... } }`. `pub fn is_keyword(slug: &str) -> bool` (lowercase, hyphens→underscores: `first strike` not needed if we only get `haste`/`menace`).

- [ ] **Step 4: Quote-aware split in `parse_effect_text`**

```rust
pub fn parse_effect_text(text: &str) -> Vec<Effect> {
    let text = text.trim().trim_end_matches('.').trim();
    if text.is_empty() { return vec![]; }
    let parts = split_instructions(text);
    if parts.len() > 1 {
        return parts.into_iter().flat_map(|p| parse_effect_text(&p)).collect();
    }
    try_one(text).unwrap_or_else(|| vec![clause(text)])
}

fn split_instructions(text: &str) -> Vec<String> {
    // Walk chars; track in_quotes. Split on `. ` or `, then ` / ` then ` when not in quotes.
    // Keep quoted periods. Return 1-element vec if no split.
}
```

Do **not** try the full multi-sentence string as one `create` before splitting.

- [ ] **Step 5: `try_create_custom` `with` list**

Split `with` on `,` / ` and ` outside quotes. Bare token: `keywords_702::is_keyword` else `return None` (caller emits opaque create). Quoted: trim quotes/period; if lowercase equals `this token attacks each combat if able` → push `Ability::StaticAbility { restrictions: vec![Restriction::MustAttack], effects: vec![], oracle_paragraph: Some(trimmed), layer: None, condition: None }`. Else `return None`.

Blueprint: `Box::new(AsPermanent::token(state, abilities))`. `kind: TokenBlueprint`.

- [ ] **Step 6: `try_put_counters`**

Keep amount words (`a`/`an`/`two`/`three`). Counters: `+1/+1`, `plan`, `shield`, `lore`, **`invasion`**.

`on`:
- `on it` → `ObjectRef::It` (check **before** `on this`, because “on this” is different)
- `on this` → `ObjectRef::This`
- `on target creature you control` → `target_creature_you_control()`
- `on him`/`on her`/`on them` → `ObjectRef::This` (source creature nicknames)
- else `return None` (clause, not a string leftover)

`for each <name> counter on this` → `Quantity::ForEach { count: Count::Counters { counter: name, on: ObjectRef::This } }` with `amount` ignored in favor of that quantity (the “a +1/+1” is the counter type being put, quantity is for_each).

If `for each` present but not this template, `return None`.

- [ ] **Step 7: Treasure for_each uses `Count::Objects`**

- [ ] **Step 8: Run `cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml`**

Expected: effect_text tests pass. Other unit tests pass after Task 1 mechanical updates.

---

### Task 3: TriggerEvent on patterns + once_per_turn restriction

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/begin_combat.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs`
- Modify: remaining trigger patterns (`landfall`, `etb_*`, `draw_second`, `cast_targets`, `plan_threshold`, `modal_teamwork`, `connive`, `surveil`, `equipment_etb_attach`) — `TriggerEvent::named` for their existing event tokens (`etb`, `landfall`, `draw_second_card`, …). `cast_spell_targets_*` → `{ event: "cast", text: Some(filter) }` or `named` with a stable token `cast` + `filter` if easy; otherwise `raw`.
- Modify: `packages/rs/mtg-compiler/src/compile/opaque.rs`

**Interfaces:**
- Consumes: `TriggerEvent`, `Restriction::OncePerTurn`
- Produces: begin_combat `{ event: begin_combat, player: you }`; generic unknown `{ event: raw, text }`; once-per-turn on `restrictions`

- [ ] **Step 1: Failing test in `triggered_generic.rs`**

`once_per_turn_limit`: assert `restrictions` contains `OncePerTurn`, not `limits.once_per_turn`. `when` is `TriggerEvent` with `event == "raw"` or a named event — `w.contains("dealt")` becomes `when.as_ref().and_then(|w| w.text.as_deref()).map(|t| t.contains("dealt"))`.

Add test in `begin_combat.rs` (or effect_text+begin_combat): `when == TriggerEvent::begin_combat_you()`.

- [ ] **Step 2: Run — FAIL on limits.once_per_turn**

- [ ] **Step 3: Implement**

`triggered_generic`: delete `when_slug`. After when/whenever/at prefix, take chunk until `,` or `.` outside quotes. Map known prefixes if cheap (`this creature enters` → `etb`); else `TriggerEvent::raw(chunk)`. `restrictions: if once { vec![Restriction::OncePerTurn] } else { vec![] }`, `limits: None`.

`begin_combat`: `when: Some(TriggerEvent::begin_combat_you())`. Its `parse_put_p1p1_target` uses new `PutCounters` shape (already from Task 1).

`opaque.rs`: `once_ok` if `restrictions` contains `OncePerTurn` OR paragraph lacks the sentence. Walk `create_token` blueprint `abilities` recursively.

- [ ] **Step 4: `cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml`**

Expected: pass except golden (`checked > 0` still true until Task 4 deletes goldens).

---

### Task 4: Delete old goldens; add Alien Invasion

**Files:**
- Delete: every `fixtures/cards/*/game-line.json`
- Modify: every `fixtures/cards/*/meta.json` with `compileGolden: true` → `false`
- Create: `fixtures/cards/alien-invasion/oracle.json`, `meta.json`, `game-line.json`
- Modify: `packages/rs/mtg-compiler/src/lib.rs` (`validate_*` uses alien-invasion)
- Modify: `fixtures/harness-index.json` — add `effect.create_token` / `trigger.begin_combat` → `alien-invasion` if those keys exist; keep other harnessFor pointing at oracle-only cards

**Interfaces:**
- Consumes: compiler output shape from Tasks 1–3
- Produces: one golden fixture

- [ ] **Step 1: Author `oracle.json` from the MSH report** (name, mana `{1}{R}{R}{G}`, enchantment, full oracleText).

`meta.json`:

```json
{
  "id": "alien-invasion",
  "harnessFor": ["trigger.begin_combat", "effect.create_token", "effect.put_counters"],
  "patterns": [],
  "roundTrip": "strict",
  "compileGolden": true,
  "notes": "Shared operand tagging 0.2.0 — first re-golden."
}
```

- [ ] **Step 2: Write `game-line.json` matching spec §5** (full graph: playLine cast, asPermanent enchantment, one triggered_ability, three effects). Include `irVersion: "0.2.0"`. `create_token.text` is the first instruction only. `oracleParagraph` is the full paragraph.

- [ ] **Step 3: Delete other `game-line.json`; set their `compileGolden` false.** Keep `oracle.json`. `raw-gap-example` already false.

- [ ] **Step 4: Change `validate_captain_america_fixture` to `validate_alien_invasion_fixture` reading `alien-invasion/game-line.json`.**

- [ ] **Step 5: Run golden test — FAIL if compile ≠ fixture, then fix compiler or fixture until equal.**

Run: `cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml golden_harnesses_compile_equal_game_line -- --nocapture`

Expected: PASS, `checked == 1`.

- [ ] **Step 6: Full `cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml`**

Expected: all pass.

---

### Task 5: Tree markdown + opaque walk of nested tokens

**Files:**
- Modify: `packages/js/mtg-scryfall/lib/game-line-md.mjs`

- [ ] **Step 1: Labels**

`when`: if object, `when=${when.event}` plus `player=${when.player}` if set; if string leftover, keep old.

`restrictions`: `restrictions=must_attack` / `once_per_turn`.

`put_counters`: `put_counters ${counter} ${quantityLabel(quantity)} on=${objectRefLabel(on)}` and if for_each counters, `for_each counters=${count.counter} on=${objectRefLabel(count.on)}`.

`create_token`: if blueprint has `abilities`, nest `abilityNode` children under `token_blueprint` instead of a single leaf when abilities exist:

```
create_token ×1 Alien 1/1 R
  ├── keyword haste
  └── static_ability restrictions=must_attack
```

`createTokenLabel` still used as the parent label. `bp.state` may be missing for predefined.

- [ ] **Step 2: No JS unit suite required.** Manual: after rust tests, tree renderer must not crash on `when` object.

---

### Task 6: Verify

- [ ] **Step 1:** `cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml`

Expected: all pass.

- [ ] **Step 2:** Confirm `fixtures/cards/alien-invasion/game-line.json` exists and is the only `compileGolden: true`.

- [ ] **Step 3:** Confirm no `TokenAbility` / `when: "begin_combat_your_turn"` / `PutCounters.amount` remain in `packages/rs/mtg-compiler`.

---

## Spec coverage

| Spec § | Task |
|---|---|
| ObjectRef / Count / Quantity | 1, 2 |
| Restriction / TriggerEvent | 1, 3 |
| Token = AsPermanent + Box | 1 |
| Quote-aware split + with catalog | 2 |
| Put counters for_each invasion | 2 |
| begin_combat event | 3 |
| Fake keywords forbidden | 2 opaque create |
| Delete goldens / Alien Invasion | 4 |
| Tree labels | 5 |
| irVersion 0.2.0 | 1, 4 |
| No write-golden --all | constraint |
| Decompile / typedRatio | unchanged |
