# Typed Effect Depth Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Type `create_token` (blueprint + quantity), non-targeted damage `recipients`, and trigger `limits.oncePerTurn`, with goldens as the 100% gate and corpus `parse.opaque_effect` as the radar.

**Architecture:** Additive IR on existing `Effect` / `Ability` enums. `parse_effect_text` closes token and `each` damage payloads only when the parse fully succeeds; otherwise keep today’s `{ kind, text }` / `filter.text` shape. A compile post-pass walks the graph and emits `parse.opaque_effect`. No card-specific patterns. `tokenBlueprint.abilities` this oleada is keyword-only (`TokenAbility`) to avoid an `Effect → Ability → Effect` module cycle.

**Tech Stack:** Rust `mtg-compiler` / `mtg-compiler-cli`, Node corpus `packages/js/mtg-scryfall`, JSON Schema under `schema/`, catalogs under `catalogs/`.

## Global Constraints

- Follow `docs/superpowers/specs/2026-08-14-typed-effect-depth-design.md` verbatim.
- Additive IR only (`skip_serializing_if` empty/none). Do not rename existing fields.
- Layer A `compileGolden` must stay 100% green. If a generic parser changes another golden, update that fixture in the same task.
- Round-trip corpus is not a depth gate. Do not change `typedRatio` math.
- Decompile keeps using `create_token.text` / `oracleParagraph`. No new wording emitters.
- Do not commit unless the user asks (skip per-task commit steps).
- Out of scope: Food-or-Treasure, intervening-if, named/legendary tokens, copies, emblems, expanding 111.10 reminders, global zero-opaque CI.

## File map

| File | Role |
|---|---|
| `packages/rs/mtg-compiler/src/ir/filter.rs` | `ObjectFilter`, `Quantity`, `Recipient` |
| `packages/rs/mtg-compiler/src/ir/object.rs` | `TokenBlueprint`, `TokenAbility` |
| `packages/rs/mtg-compiler/src/ir/effect.rs` | `CreateToken` quantity/blueprint; `Damage.recipients` |
| `packages/rs/mtg-compiler/src/ir/ability.rs` | `AbilityLimits.once_per_turn`; `TriggeredAbility.limits` |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | re-exports |
| `packages/rs/mtg-compiler/src/ir/diagnostic.rs` | `Diagnostic::opaque_effect` |
| `packages/rs/mtg-compiler/src/compile/effect_text.rs` | structured create + damage-each |
| `packages/rs/mtg-compiler/src/compile/predefined_tokens.rs` | load `catalogs/predefined-tokens.json` |
| `packages/rs/mtg-compiler/src/compile/opaque.rs` | post-pass walker |
| `packages/rs/mtg-compiler/src/compile/mod.rs` | run post-pass before returning |
| `packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs` | strip once-per-turn; set limits |
| `packages/rs/mtg-compiler/src/decompile/mod.rs` | `CreateToken { text, .. }` |
| `catalogs/predefined-tokens.json` | 111.10 slugs (treasure required) |
| `schema/diagnostics.schema.json` | `parse.opaque_effect` |
| `schema/game-line.schema.json` | `quantity`, `recipients`, `oncePerTurn` |
| `packages/js/mtg-scryfall/lib/game-line-md.mjs` | render blueprint/recipients/limits; flag `opaque` |
| `packages/js/mtg-scryfall/scripts/corpus.mjs` | `withOpaqueEffect` + gaps-topk |
| `fixtures/cards/avengers-under-siege/` | upgraded golden |
| `fixtures/cards/ant-man-colony-commander/` | new golden |
| `fixtures/cards/black-panther-vanguard/game-line.json` | Soldier 1/1 blueprint (parser will close it) |
| `fixtures/cards/stark-industries-executive/game-line.json` | Treasure predefined (parser will close it) |

---

### Task 1: IR types + catalog + schema

**Files:**
- Create: `packages/rs/mtg-compiler/src/ir/filter.rs`
- Create: `catalogs/predefined-tokens.json`
- Modify: `packages/rs/mtg-compiler/src/ir/object.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/ability.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/mod.rs`
- Modify: `schema/game-line.schema.json`
- Modify: `schema/diagnostics.schema.json`
- Modify: every `Ability::TriggeredAbility { ... }` literal in `packages/rs/mtg-compiler/src/compile/patterns/*.rs` — add `limits: None`

**Interfaces:**
- Produces:
  - `ObjectFilter { types, subtypes, not_subtypes, controller: Option<String>, players: Option<String>, text: Option<String> }`
  - `Quantity::Fixed { amount: i64 } | Quantity::ForEach { filter: ObjectFilter }`
  - `Recipient::Each { filter: ObjectFilter }`
  - `TokenAbility::KeywordAbility { keyword: String }`
  - `TokenBlueprint { kind: TokenBlueprintKind::TokenBlueprint, predefined: Option<String>, state: Option<ObjectState>, abilities: Vec<TokenAbility> }`
  - `Effect::CreateToken { text, quantity: Option<Quantity>, token_blueprint: Option<TokenBlueprint> }`
  - `Effect::Damage { amount, targets, recipients: Vec<Recipient> }`
  - `AbilityLimits.once_per_turn: Option<bool>`
  - `TriggeredAbility.limits: Option<AbilityLimits>`
  - `Effect::create_token_opaque(text) -> Effect`
- Consumes: existing `ObjectState`, `Target`

**Why `TokenAbility` not `Vec<Ability>`:** `object.rs` already imports `Ability`; `ability.rs` imports `Effect`. Putting `Ability` on a blueprint inside `Effect` is a module cycle. This oleada only needs `keyword_ability` on tokens (`with menace`).

- [ ] **Step 1: Write `catalogs/predefined-tokens.json`**

```json
{
  "tokens": {
    "treasure": {
      "name": "Treasure",
      "types": ["artifact"],
      "subtypes": ["Treasure"]
    }
  }
}
```

- [ ] **Step 2: Add `filter.rs`**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ObjectFilter {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtypes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_subtypes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub players: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Quantity {
    Fixed { amount: i64 },
    ForEach { filter: ObjectFilter },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Recipient {
    Each { filter: ObjectFilter },
}
```

- [ ] **Step 3: Add `TokenBlueprint` / `TokenAbility` to `object.rs`** (do not import `Ability` for these)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenBlueprintKind {
    TokenBlueprint,
}

impl Default for TokenBlueprintKind {
    fn default() -> Self {
        Self::TokenBlueprint
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum TokenAbility {
    KeywordAbility { keyword: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenBlueprint {
    #[serde(default)]
    pub kind: TokenBlueprintKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predefined: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<ObjectState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abilities: Vec<TokenAbility>,
}
```

- [ ] **Step 4: Change `Effect::CreateToken` and `Effect::Damage`**

```rust
CreateToken {
    text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    quantity: Option<Quantity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    token_blueprint: Option<TokenBlueprint>,
},
Damage {
    amount: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    targets: Vec<Target>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    recipients: Vec<Recipient>,
},
```

Add helper on `Effect`:

```rust
pub fn create_token_opaque(text: impl Into<String>) -> Self {
    Self::CreateToken {
        text: text.into(),
        quantity: None,
        token_blueprint: None,
    }
}
```

Update `effect_text.rs` `CreateToken { text: ... }` to `Effect::create_token_opaque(...)`.
Update `try_damage` to `recipients: vec![]`.
Update `decompile/mod.rs` to `Effect::CreateToken { text, .. }`.

- [ ] **Step 5: `AbilityLimits.once_per_turn` + `TriggeredAbility.limits`**

```rust
pub struct AbilityLimits {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub once: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_up: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub once_per_turn: Option<bool>,
}
```

On `TriggeredAbility` add:

```rust
#[serde(default, skip_serializing_if = "Option::is_none")]
limits: Option<AbilityLimits>,
```

Add `limits: None` to every `TriggeredAbility { ... }` struct literal under `compile/patterns/` (etb_gain_life, surveil, connive, draw_second, begin_combat, equipment_etb_attach, landfall, cast_targets, plan_threshold, transform_self, modal_teamwork, triggered_generic).

Update `Ability::with_oracle_paragraph` / `oracle_paragraph` match arms if they destructure `TriggeredAbility` — keep `..`.

- [ ] **Step 6: Re-export from `ir/mod.rs`**

```rust
pub use filter::{ObjectFilter, Quantity, Recipient};
pub use object::{AsPermanent, AsSpell, ObjectState, TokenAbility, TokenBlueprint};
```

- [ ] **Step 7: Schema**

In `schema/diagnostics.schema.json` `code.enum`, add `"parse.opaque_effect"`.

In `schema/game-line.schema.json` `$defs.Effect.properties`, add:

```json
"quantity": { "type": "object", "additionalProperties": true },
"recipients": { "type": "array", "items": { "type": "object", "additionalProperties": true } },
"oncePerTurn": { "type": "boolean" }
```

(`tokenBlueprint` already exists on Effect.)

- [ ] **Step 8: Run tests**

```
cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml
```

Expected: PASS (compile still emits old JSON shapes; goldens unchanged). Fix compile errors only.

---

### Task 2: Structured `create_token` (TDD)

**Files:**
- Create: `packages/rs/mtg-compiler/src/compile/predefined_tokens.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/mod.rs` (add `mod predefined_tokens`)
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text.rs`
- Test: `effect_text.rs` `#[cfg(test)]`

**Interfaces:**
- Consumes: `Quantity`, `TokenBlueprint`, `TokenAbility`, `ObjectState`, `ObjectFilter`, catalog
- Produces: `parse_effect_text("Create two 2/1 black Villain…")` → structured `CreateToken`; unmatched create still opaque

Word table for quantity: `a`/`an`/`one` → 1, `two` → 2, `three` → 3, `four` → 4. Anything else → do not emit structured (opaque).

Color words → letters: white W, blue U, black B, red R, green G. One color only this oleada (no “blue and red”).

Custom template (must consume the whole string after `create `):

```
<qty> <P/T> <color> <Subtype> creature token(s) [with <keyword>[, <keyword>…]]
```

Subtype is a single capitalized token (`Villain`, `Insect`, `Soldier`). `state.name` = that subtype. `types = ["creature"]`. Optional `with menace` → `state.keywords = ["menace"]` and `abilities = [TokenAbility::KeywordAbility { keyword: "menace" }]`. Keyword slug lowercase.

Predefined template:

```
<qty> <Name> token [for each <Subtype> you control]
```

`<Name>` must match a catalog key case-insensitively (`Treasure` → `predefined: "treasure"`). `for each Villain you control` → `Quantity::ForEach { filter: ObjectFilter { types: ["creature"], subtypes: ["Villain"], controller: Some("you") } }`. If no `for each`, `Quantity::Fixed { amount }` from `<qty>`.

If either template does not consume the full rest (e.g. `or a Treasure token`), return opaque `create_token_opaque`.

- [ ] **Step 1: Failing tests in `effect_text.rs`**

Replace `types_create_and_draw`’s create assertion with these tests (keep the draw assertion in `types_create_and_draw` or split):

```rust
#[test]
fn create_custom_villain_with_menace() {
    let fx = parse_effect_text(
        "Create two 2/1 black Villain creature tokens with menace",
    );
    match &fx[0] {
        Effect::CreateToken {
            quantity: Some(Quantity::Fixed { amount: 2 }),
            token_blueprint: Some(bp),
            ..
        } => {
            let st = bp.state.as_ref().unwrap();
            assert_eq!(st.name, "Villain");
            assert_eq!(st.power.as_deref(), Some("2"));
            assert_eq!(st.toughness.as_deref(), Some("1"));
            assert_eq!(st.colors.as_deref(), Some(&["B".into()][..]));
            assert_eq!(st.subtypes, ["Villain"]);
            assert_eq!(st.types, ["creature"]);
            assert_eq!(st.keywords, ["menace"]);
            assert!(bp.predefined.is_none());
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn create_predefined_treasure_for_each() {
    let fx = parse_effect_text(
        "Create a Treasure token for each Villain you control",
    );
    match &fx[0] {
        Effect::CreateToken {
            quantity: Some(Quantity::ForEach { filter }),
            token_blueprint: Some(bp),
            ..
        } => {
            assert_eq!(bp.predefined.as_deref(), Some("treasure"));
            assert_eq!(filter.subtypes, ["Villain"]);
            assert_eq!(filter.controller.as_deref(), Some("you"));
            assert_eq!(filter.types, ["creature"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn create_choice_stays_opaque() {
    let fx = parse_effect_text(
        "Create a Food token or a Treasure token",
    );
    match &fx[0] {
        Effect::CreateToken {
            token_blueprint: None,
            quantity: None,
            ..
        } => {}
        other => panic!("{other:?}"),
    }
}
```

- [ ] **Step 2: Run to verify fail**

```
cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml create_custom_villain -- --nocapture
```

Expected: FAIL (quantity/blueprint None).

- [ ] **Step 3: `predefined_tokens.rs`**

Load catalog via `include_str!` from repo-relative path. `CARGO_MANIFEST_DIR` is `packages/rs/mtg-compiler`, so:

```rust
const RAW: &str = include_str!("../../../../catalogs/predefined-tokens.json");
```

Parse once with `OnceLock`. `pub fn is_predefined(name: &str) -> Option<String>` returns lowercase slug if `tokens` map has that key (compare case-insensitive).

- [ ] **Step 4: Implement `try_create` in `effect_text.rs`**

Replace the `lower.starts_with("create ")` branch: call `try_create(text)`. If `None`, `create_token_opaque(text)`.

Parse P/T with existing `parse_pt`. Implement `try_create` in the same file (keep it local; do not invent a second pattern module).

- [ ] **Step 5: Run unit tests**

```
cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml create_
```

Expected: the three new tests PASS. `cargo test -p mtg-compiler` goldens for `avengers-under-siege`, `black-panther-vanguard`, `stark-industries-executive` will FAIL until Task 6 — that is expected if you run the full suite now. Prefer running the `create_` filter until Task 6.

---

### Task 3: Damage `recipients` (TDD)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text.rs` (`try_damage`)

**Interfaces:**
- Consumes: `Recipient::Each`, `ObjectFilter`
- Produces: `deals N damage to each A and each B` → `recipients` two entries, **empty `targets`**
- Shock path unchanged: `to any target` → `targets: [anyTarget]`, `recipients: []`

Filter phrases this oleada:

| Phrase (after `each`, trimmed) | ObjectFilter |
|---|---|
| `non-Villain creature` / `non-villain creature` | `types: ["creature"]`, `not_subtypes: ["Villain"]` |
| `opponent` / `opponents` | `players: Some("opponents")` |

If the string is `deals N damage to each X and each Y` and both X and Y parse, return structured. If only amount parses but not `each`, keep today’s `targets[0].filter.text = full sentence`.

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn damage_each_creature_and_opponents() {
    let fx = parse_effect_text(
        "This Saga deals 2 damage to each non-Villain creature and each opponent",
    );
    match &fx[0] {
        Effect::Damage {
            amount: 2,
            targets,
            recipients,
        } => {
            assert!(targets.is_empty());
            assert_eq!(recipients.len(), 2);
            match &recipients[0] {
                Recipient::Each { filter } => {
                    assert_eq!(filter.types, ["creature"]);
                    assert_eq!(filter.not_subtypes, ["Villain"]);
                }
            }
            match &recipients[1] {
                Recipient::Each { filter } => {
                    assert_eq!(filter.players.as_deref(), Some("opponents"));
                }
            }
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn damage_any_target_unchanged() {
    let fx = parse_effect_text("Shock deals 2 damage to any target");
    match &fx[0] {
        Effect::Damage {
            amount: 2,
            targets,
            recipients,
        } => {
            assert!(recipients.is_empty());
            assert_eq!(targets.len(), 1);
        }
        other => panic!("{other:?}"),
    }
}
```

- [ ] **Step 2: Run to verify fail**

```
cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml damage_each -- --nocapture
```

Expected: FAIL (`targets` still filled).

- [ ] **Step 3: Implement in `try_damage`**

After parsing `amount`, if `lower.contains("to any target")` keep current any-target branch.

Else if `lower.contains(" to each ")`:
- split the substring after `to each ` on ` and each `
- parse each chunk with a small `parse_each_filter(chunk) -> Option<ObjectFilter>`
- if all chunks parse and there is at least one, return `Damage { amount, targets: vec![], recipients }`

Else keep opaque `targets: [{ filter.text: full text }]`.

- [ ] **Step 4: Run**

```
cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml damage_
```

Expected: PASS. Shock golden still PASS (`spell.damage_any_target` / `parse_effect_text` any-target).

---

### Task 4: `limits.oncePerTurn` (TDD)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs`

**Interfaces:**
- Produces: `strip_once_per_turn(s) -> (String, bool)` — removes a trailing/sentence `This ability triggers only once each turn` (optional leading period/space, case-insensitive). If found, `TriggeredAbility.limits = Some(AbilityLimits { once_per_turn: Some(true), once: None, power_up: None })`.
- Apply **before** `payoff_effects` so the restriction is not parsed as a second `clause`.
- Other trigger patterns (etb_gain_life, …) do not need this unless they contain the phrase (they don’t in current fixtures).

- [ ] **Step 1: Failing test in `triggered_generic.rs`**

```rust
#[test]
fn once_per_turn_limit() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "Whenever you put a +1/+1 counter on a creature, create a 1/1 green Insect creature token. This ability triggers only once each turn.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::TriggeredAbility { limits, effects, .. } => {
            assert_eq!(
                limits.as_ref().and_then(|l| l.once_per_turn),
                Some(true)
            );
            assert_eq!(effects.len(), 1);
            assert!(matches!(
                &effects[0],
                Effect::CreateToken { token_blueprint: Some(_), .. }
            ));
        }
        other => panic!("{other:?}"),
    }
}
```

This test also requires Task 2’s Insect 1/1 parser (`Create a 1/1 green Insect creature token`).

- [ ] **Step 2: Run to verify fail**

```
cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml once_per_turn -- --nocapture
```

Expected: FAIL (`limits` None and/or two effects).

- [ ] **Step 3: Implement**

```rust
fn strip_once_per_turn(s: &str) -> (String, bool) {
    let lower = s.to_ascii_lowercase();
    const PHRASE: &str = "this ability triggers only once each turn";
    if let Some(idx) = lower.rfind(PHRASE) {
        let mut head = s[..idx].trim().trim_end_matches('.').trim().to_string();
        (head, true)
    } else {
        (s.to_string(), false)
    }
}
```

In `try_parse`, run `strip_once_per_turn` on `body` (after ability-word strip). Parse `when` from the stripped string. `payoff_effects` on stripped string. Set `limits` when the bool is true.

- [ ] **Step 4: Run**

```
cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml once_per_turn
```

Expected: PASS.

---

### Task 5: Opaque post-pass

**Files:**
- Create: `packages/rs/mtg-compiler/src/compile/opaque.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/mod.rs` — after abilities are assembled, `diagnostics.extend(collect_opaque(&graph, &card.oracle_key))` (walk the `PlayLine` before or after wrapping `GameLine`; easiest: walk `play_line` then attach)
- Modify: `packages/rs/mtg-compiler/src/ir/diagnostic.rs`

**Interfaces:**
- Produces: `pub fn collect_opaque(play_line: &PlayLine, oracle_key: &str) -> Vec<Diagnostic>`
- `Diagnostic::opaque_effect(oracle_key, path, snippet)`
  - `code: "parse.opaque_effect"`
  - `severity: "warning"`
  - `message: "Effect kind tagged but payload not typed"`

Rules (walk `asPermanent`/`asSpell` abilities, including `modal.modes[].effects`):

| Node | Opaque when | snippet |
|---|---|---|
| `CreateToken { token_blueprint: None, text }` | always | `text` truncated 80 |
| `Damage` | `recipients` empty AND not (`targets` len 1 and `any_target == Some(true)`) | first target `filter.text` or `"damage"` |
| `TriggeredAbility` | `oracle_paragraph` (or joined effect text) contains `triggers only once each turn` AND `limits.once_per_turn` is not `Some(true)` | that phrase |
| `Clause` | **do not** emit `parse.opaque_effect` | — |

Path examples: `playLines[0].asPermanent.abilities[2].effects[0]`.

Also walk `compile_multiface` the same way (each face’s play line).

- [ ] **Step 1: Unit test in `opaque.rs`**

Build a tiny `PlayLine::Cast` with one opaque `CreateToken` and assert one diagnostic with code `parse.opaque_effect`. Build Shock-like damage any-target and assert zero. Build Avengers-II-shaped damage with empty recipients + `filter.text` and assert one.

Use existing `PlayLine` / `AsPermanent` constructors (`AsPermanent::new`).

- [ ] **Step 2: Run to verify fail** (module missing)

```
cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml opaque -- --nocapture
```

- [ ] **Step 3: Implement walker + hook in `compile_face` / `compile_multiface`** after `play_line` exists, before `CompileResult` return. Append to `diagnostics`. If `diagnostics` non-empty, set `graph.diagnostics`.

- [ ] **Step 4: Run**

```
cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml opaque
```

Expected: PASS. Goldens still ignore diagnostics.

---

### Task 6: Goldens (quality gate)

**Files:**
- Modify: `fixtures/cards/avengers-under-siege/game-line.json`
- Modify: `fixtures/cards/avengers-under-siege/meta.json`
- Modify: `fixtures/cards/black-panther-vanguard/game-line.json`
- Modify: `fixtures/cards/stark-industries-executive/game-line.json`
- Create: `fixtures/cards/ant-man-colony-commander/oracle.json`
- Create: `fixtures/cards/ant-man-colony-commander/meta.json`
- Create: `fixtures/cards/ant-man-colony-commander/game-line.json`
- Modify: `fixtures/harness-index.json` (or run `mtg-compiler harness-index`)

**Interfaces:**
- `canonicalize(compile(oracle))` ≡ each `game-line.json` for `compileGolden: true`

Author trees by running compile and checking JSON, then hand-aligning to the spec (do not leave opaque create on these four if the parser closed them).

- [ ] **Step 1: Avengers chapters**

Chapter I `create_token`: `quantity.fixed.amount = 2`, blueprint Villain 2/1 B menace as in spec §1.4. Keep `text` and `oracleParagraph`.

Chapter II `damage`: `amount: 2`, `recipients` two `each` filters, **no `targets` key** (empty skip). Keep `oracleParagraph`.

Chapter III: Treasure `for_each` Villain you control as spec.

`meta.json` `harnessFor` add `"effect.damage_each"`. `crRefs` add `"111.10"`, `"115"`.

- [ ] **Step 2: Black Panther Soldier**

Replace

```json
{ "kind": "create_token", "text": "Create a 1/1 white Soldier creature token" }
```

with structured `fixed 1`, blueprint name Soldier, types creature, subtypes Soldier, power/toughness `"1"`, colors `["W"]`, no abilities. Keep `text`.

- [ ] **Step 3: Stark Treasure**

Replace opaque create with `quantity.fixed.amount = 1`, `tokenBlueprint.predefined = "treasure"`. Keep `text`.

- [ ] **Step 4: Ant-Man fixture**

`oracle.json`:

```json
{
  "oracleKey": "Ant-Man, Colony Commander",
  "name": "Ant-Man, Colony Commander",
  "manaCost": "{1}{G}{U}",
  "cmc": 3,
  "typeLine": "Legendary Creature — Human Rogue Hero",
  "oracleText": "Whenever Ant-Man attacks, you may pay {1}. When you do, put a +1/+1 counter on target creature.\nWhenever you put a +1/+1 counter on a creature, create a 1/1 green Insect creature token. This ability triggers only once each turn.",
  "colors": ["G", "U"],
  "colorIdentity": ["G", "U"],
  "keywords": [],
  "power": "2",
  "toughness": "2",
  "loyalty": null,
  "defense": null,
  "layout": "normal",
  "faces": null
}
```

`meta.json`:

```json
{
  "id": "ant-man-colony-commander",
  "harnessFor": [
    "effect.create_token",
    "ability.trigger_once_per_turn"
  ],
  "patterns": ["trigger.generic"],
  "scryfallId": null,
  "crRefs": ["603", "111"],
  "notes": "Insect token blueprint + oncePerTurn. First trigger may remain clause.",
  "roundTrip": "strict",
  "compileGolden": true
}
```

`game-line.json`: compile output, then require:

- Second ability: `triggered_ability` with `limits.oncePerTurn: true`
- Its effect: Insect 1/1 G `tokenBlueprint` (`types: ["creature"]`, `subtypes: ["Insect"]`, `name: "Insect"`, colors `["G"]`)
- First trigger: `clause` payloads are OK (out of scope)

Run:

```
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- write-golden ant-man-colony-commander
```

only **after** oracle+meta exist, then **edit** the written `game-line.json` if write-golden is missing limits/blueprint (should not be if Tasks 2–4 work). Prefer: write oracle+meta, run compile via a small test, paste canonical JSON.

- [ ] **Step 5: Refresh harness index**

```
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- harness-index
```

- [ ] **Step 6: Full golden suite**

```
cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml
```

Expected: PASS 100%. If any other `compileGolden` fails, update **that** `game-line.json` in this task (same rules: structured if parser closed it). Shock must remain unchanged.

---

### Task 7: Corpus radar + tree markdown

**Files:**
- Modify: `packages/js/mtg-scryfall/lib/game-line-md.mjs`
- Modify: `packages/js/mtg-scryfall/scripts/corpus.mjs`
- Modify: `schema/coverage-report.schema.json` — add optional `withOpaqueEffect` on `totals`

**Interfaces:**
- Tree flag `opaque` when `graph.diagnostics` contains `code === "parse.opaque_effect"` (corpus also passes `hasOpaqueEffect` in meta).
- `create_token` tree line: `create_token qty=… blueprint=Villain 2/1 B` (keep `text` in a child if useful).
- `damage` tree line: if `recipients.length`, `damage N → each …` not the fake target text.
- `triggered_ability`: append `limits=oncePerTurn` when set.
- Corpus totals `withOpaqueEffect`; `gaps-topk.md` new section **opaque effect snippets** ranked by diagnostic `snippet` (same 8-token prefix style as raw_clause).

- [ ] **Step 1: Renderer**

`coverageLine` / flags array: add `meta.hasOpaqueEffect ? "opaque" : null`.

`effectNode` `create_token`: if `e.tokenBlueprint`, show predefined or `state` P/T subtype; else `create_token ${q(e.text)}` as today.

`effectNode` `damage`: if `e.recipients?.length`, join `each ${filterLabel(r.filter)}`; else keep `targetsLabel`.

`abilityNode`: if `ab.limits?.oncePerTurn`, add `limits=oncePerTurn` to the label.

- [ ] **Step 2: corpus.mjs**

After compile, `const hasOpaque = (result.diagnostics ?? graph.diagnostics ?? []).some((d) => d.code === "parse.opaque_effect")`. Count `withOpaqueEffect`. Push snippets into a `opaqueGapCounts` map. Pass `hasOpaqueEffect: hasOpaque` into `renderGameLineMd`. Add totals field. `gaps-topk.md` section after raw_effect:

```
## opaque effect snippets (`parse.opaque_effect`)
| count | sample |
```

- [ ] **Step 3: `coverage-report.schema.json`**

Add `"withOpaqueEffect": { "type": "integer", "minimum": 0 }` under `totals.properties` (optional; not required).

- [ ] **Step 4: Sanity on one card** (optional if compiler bin exists)

```
node packages/js/mtg-scryfall/scripts/tree.mjs fixtures/cards/avengers-under-siege/oracle.json
```

Expected: markdown shows quantity/blueprint/recipients, not only `create_token "Create two…"`.

---

### Task 8: Verify

- [ ] **Step 1:**

```
cargo test -p mtg-compiler --manifest-path packages/rs/Cargo.toml
```

Expected: all PASS.

- [ ] **Step 2:** Re-run MSH corpus only if the user wants a new report:

```
node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh --out reports/msh-1786724724182
```

Expected: `summary.md` includes `withOpaqueEffect`; Avengers tree is structured; Ant-Man’s Army Food-or-Treasure still `opaque` + `create_token` text-only.

Do not edit `docs/superpowers/reports/msh-baseline.md` unless the user asks (typedRatio must stay comparable; this oleada does not claim a new round-trip %).

---

## Spec coverage (self-review)

| Spec section | Task |
|---|---|
| §1.1–1.3 ObjectFilter, Quantity, tokenBlueprint, catalog | 1 |
| §1.4 CreateToken structured | 2, 6 |
| §1.5 recipients vs targets | 3, 6 |
| §1.6 oncePerTurn | 4, 6 |
| §2 opaque diagnostic post-pass | 5 |
| §3 goldens Avengers + Ant-Man + Shock untouched | 6 |
| Other goldens that close (Black Panther, Stark) | 6 |
| §4 parse_effect_text / triggered_generic | 2, 3, 4 |
| §5 corpus radar | 7 |
| §6 out of scope (Food or Treasure stays opaque) | 2 test `create_choice_stays_opaque` + Task 8 |
| Decompile via text | 1 (`CreateToken { text, .. }`) |
| `typedRatio` unchanged | no task changes coverage math |

No placeholders. `tokenBlueprint` JSON field (serde `token_blueprint`) matches schema. `TokenAbility` is an explicit oleada constraint documented in Task 1.
