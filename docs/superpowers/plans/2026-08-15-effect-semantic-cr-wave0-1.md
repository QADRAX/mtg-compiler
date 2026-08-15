# Effect semantic CR — Waves 0–1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Land shared CR infra (`Duration`, `XDef`) + opaque radar for bucket-A keep-text, then collapse `DrawFor` into typed `DrawCards`+`Quantity` and restructure `TeamworkInstead` to nested `effects[]` with structural emit where payoffs close.

**Architecture:** Approach B from the spec — building blocks in `ir/`, keep-text kinds either fill or collapse. Wave 0 is types + radar only (strip policy applies when shapes gain structure in wave 1). Compile stays in `effect_text` `try_*`; decompile emitters reconstruct English; honest strip clears recoverable text only when nested/typed fields are emit-complete.

**Tech Stack:** Rust `mtg-compiler`, serde camelCase JSON, existing `Quantity`/`Count`/`ObjectFilter`, CLI `write-golden <slug>` and `check-baseline msh` from `packages/rs`.

**Spec:** `docs/superpowers/specs/2026-08-15-effect-semantic-cr-design.md`

## Global Constraints

- MSH `honestOk` / `goldenCount` must not drop (`check-baseline msh`).
- No `write-golden --all`; rewrite only touched slugs.
- `text` residual only when structure cannot close; keep-text-only A nodes must emit `parse.opaque_effect`.
- Single NP path: reuse `np::{parse,emit}` — do not fork NP parsers.
- Out of this plan: waves 2–6 (`VariablePump`, `CopySpec`, `Becomes`, zone verbs, `GrantAbility` depth).
- Commit only if the user explicitly asks.
- Locked defaults from spec: `TeamworkInstead` wrapper + nested effects; `Count::DiscardedThisTurn` for Misty Knight; extend `DrawCards` with optional `quantity` (do not keep `DrawFor`).

## File map

| Path | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/duration.rs` | `Duration` enum (wave 0 scaffold) |
| `packages/rs/mtg-compiler/src/ir/x_def.rs` | `XDef` + `CharacteristicKey` (wave 0 scaffold) |
| `packages/rs/mtg-compiler/src/ir/filter.rs` | Add `Count::DiscardedThisTurn` |
| `packages/rs/mtg-compiler/src/ir/effect.rs` | `DrawCards.quantity`; reshape `TeamworkInstead`; remove `DrawFor` |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | Re-export new types |
| `packages/rs/mtg-compiler/src/compile/opaque.rs` | Flag keep-text-only bucket A |
| `packages/rs/mtg-compiler/src/fixture_status.rs` | Leftover `opaque_effect` / keep-text A |
| `packages/rs/mtg-compiler/src/honest.rs` | Strip rules for new shapes |
| `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` | `try_draw_for` → typed draw; `try_teamwork_instead` → nested |
| `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` | Emit draw-for-each + teamwork wrapper |
| `packages/rs/mtg-compiler/src/decompile/wording/joins.rs` | Keep teamwork join patterns on new shape |
| `fixtures/cards/sets/msh/misty-knight-hero-for-hire/game-line.json` | Anchor draw |
| `fixtures/cards/sets/msh/team-tactics/game-line.json` | Anchor teamwork |
| `fixtures/cards/sets/msh/cruel-alliance/game-line.json` | Anchor teamwork instead |
| `fixtures/cards/sets/msh/earth-s-mightiest-heroes/game-line.json` | Nested effects; residual OK if payoff opaque |

---

### Task 1: Wave 0 — `Duration` + `XDef` IR scaffolds

**Files:**
- Create: `packages/rs/mtg-compiler/src/ir/duration.rs`
- Create: `packages/rs/mtg-compiler/src/ir/x_def.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs` — `mod duration; mod x_def;` + `pub use`
- Test: `packages/rs/mtg-compiler/tests_unit/ir/duration_x_def.rs` (path via `#[path]` from `duration.rs` or a small `ir` test module)

**Interfaces:**
- Produces:

```rust
// ir/duration.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Duration {
    UntilEndOfTurn,
    UntilYourNextTurn,
    AsLongAs { condition: crate::ir::Condition },
}

// ir/x_def.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacteristicKey {
    Power,
    Toughness,
    ManaValue,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum XDef {
    Characteristic {
        of: crate::ir::ObjectRef,
        which: CharacteristicKey,
    },
    Count {
        count: crate::ir::Count,
    },
}
```

- Consumes: `Condition`, `ObjectRef`, `Count` (already in IR)
- Not wired into `Effect` yet (wave 2+)

- [ ] **Step 1: Write failing serde round-trip tests**

```rust
#[test]
fn duration_until_eot_json() {
    let d = Duration::UntilEndOfTurn;
    let v = serde_json::to_value(&d).unwrap();
    assert_eq!(v, serde_json::json!({ "kind": "until_end_of_turn" }));
    assert_eq!(serde_json::from_value::<Duration>(v).unwrap(), d);
}

#[test]
fn xdef_toughness_of_this() {
    let x = XDef::Characteristic {
        of: ObjectRef::this(),
        which: CharacteristicKey::Toughness,
    };
    let v = serde_json::to_value(&x).unwrap();
    assert_eq!(v["kind"], "characteristic");
    assert_eq!(v["which"], "toughness");
}
```

- [ ] **Step 2: Run** `cargo test -p mtg-compiler --test duration_x_def` or lib path used  
  Expected: FAIL (types missing)

- [ ] **Step 3: Add `duration.rs` / `x_def.rs` and re-export from `ir/mod.rs`**

- [ ] **Step 4: Re-run tests** — Expected: PASS

- [ ] **Step 5: Commit only if user asked**

---

### Task 2: Wave 0 — Opaque radar for bucket-A keep-text

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/opaque.rs` — extend `check_effect`
- Modify: `packages/rs/mtg-compiler/src/fixture_status.rs` — treat keep-text A as leftover even for single-sentence
- Test: `packages/rs/mtg-compiler/tests_unit/compile/opaque.rs`

**Interfaces:**
- Produces: `parse.opaque_effect` when effect is keep-text-only bucket A
- Helper (private in `opaque.rs` or shared):

```rust
fn is_bucket_a_keep_text(e: &Effect) -> Option<&str> {
    match e {
        Effect::TeamworkInstead { text, effects }
            if effects.is_empty() && !text.is_empty() => Some(text.as_str()),
        // After Task 4 TeamworkInstead shape: text: Option<String>, effects: Vec<Effect>
        // Wave 0 may still see text-only variant — implement against current IR, then adjust in Task 4.
        Effect::BecomesCopy { text }
        | Effect::Becomes { text }
        | Effect::VariablePump { text }
        | Effect::DrawFor { text }
        | Effect::Continuous { text }
        | Effect::LookOrReveal { text }
        | Effect::SearchLibrary { text }
        | Effect::Return { text }
        | Effect::Copy { text }
        | Effect::CounterSpell { text }
        | Effect::GrantAbility { text, .. } => Some(text.as_str()),
        _ => None,
    }
}
```

In `check_effect`, after existing CreateToken/Damage arms:

```rust
if let Some(snip) = is_bucket_a_keep_text(e) {
    out.push(Diagnostic::opaque_effect(oracle_key, path, snip));
}
```

Also recurse into `Effect::IfYouDo { effects, .. }` and (after Task 4) `TeamworkInstead { effects, .. }` with `check_effect` on children.

`fixture_status`: for the same kinds, `push_unique(out, "opaque_effect")` when keep-text payload present (do not require multi-instruction `swallowed`).

- [ ] **Step 1: Add unit test that compiling a synthetic/minimal card with `BecomesCopy { text }` (or parse_effect_text path that yields it) produces a diagnostic with code `parse.opaque_effect`**

Use existing opaque tests style in `tests_unit/compile/opaque.rs`.

- [ ] **Step 2: Run test — Expected: FAIL**

- [ ] **Step 3: Implement radar + fixture_status leftover**

- [ ] **Step 4: Run** `cargo test -p mtg-compiler opaque` and `fixture_status`  
  Expected: PASS  
  Note: more corpus cards may report `opaque_effect` leftovers; that must **not** fail baseline (baseline is honestOk/goldenCount only).

- [ ] **Step 5: Commit only if user asked**

---

### Task 3: Wave 1 — `Count::DiscardedThisTurn` + `DrawCards.quantity`; remove `DrawFor`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs` — new `Count` variant
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs` — extend `DrawCards`; delete `DrawFor`
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` — replace `try_draw_for`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` — emit for-each draw
- Modify: `packages/rs/mtg-compiler/src/honest.rs` — remove `DrawFor` arm
- Modify: `packages/rs/mtg-compiler/src/fixture_status.rs` / `opaque.rs` — remove `DrawFor` arms
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs` — `draw_for_each` assertion
- Modify: `fixtures/cards/sets/msh/misty-knight-hero-for-hire/game-line.json`

**Interfaces:**
- Produces:

```rust
// Count
DiscardedThisTurn, // “card(s) you've discarded this turn” (controller = you)

// DrawCards
DrawCards {
    amount: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    quantity: Option<Quantity>,
},
```

- Compile target for Misty Knight:

```rust
Effect::DrawCards {
    amount: 1,
    quantity: Some(Quantity::ForEach {
        count: Count::DiscardedThisTurn,
    }),
}
```

- Emit: `"draw a card for each card you've discarded this turn"` when `amount == 1` and that quantity; fixed amounts without quantity keep existing emit.

- [ ] **Step 1: Write failing unit test**

```rust
#[test]
fn draw_for_each_discarded_this_turn() {
    let fx = parse_effect_text("Draw a card for each card you've discarded this turn");
    assert_eq!(fx.len(), 1);
    match &fx[0] {
        Effect::DrawCards {
            amount: 1,
            quantity: Some(Quantity::ForEach {
                count: Count::DiscardedThisTurn,
            }),
        } => {}
        other => panic!("unexpected {other:?}"),
    }
}
```

Add emit unit test in `tests_unit/decompile/wording.rs`:

```rust
#[test]
fn emit_draw_for_each_discarded() {
    let e = Effect::DrawCards {
        amount: 1,
        quantity: Some(Quantity::ForEach {
            count: Count::DiscardedThisTurn,
        }),
    };
    assert_eq!(
        emit_effect(&e, &EmitCtx::default()).as_deref(),
        Some("draw a card for each card you've discarded this turn")
    );
}
```

(Use the real emit helper name/signature already used in that file.)

- [ ] **Step 2: Run tests — Expected: FAIL**

- [ ] **Step 3: Implement IR + `try_draw_for` → typed `DrawCards`; delete `DrawFor` variant; fix all match sites (compiler errors)**

Parser sketch:

```rust
fn try_draw_for(lower: &str, _text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    if lower == "draw a card for each card you've discarded this turn" {
        return Some(Effect::DrawCards {
            amount: 1,
            quantity: Some(Quantity::ForEach {
                count: Count::DiscardedThisTurn,
            }),
        });
    }
    // Other "draw … for each …" → None so Clause / later waves handle
    None
}
```

Rename call site from producing `DrawFor` to this function (keep dispatch order). Update every `Effect::DrawCards { amount }` construction to `quantity: None` (or `..` if using struct update — prefer explicit `quantity: None` for clarity at first, or `Default` if you add a constructor).

- [ ] **Step 4: Emitter — extend `Effect::DrawCards` arm**

```rust
Effect::DrawCards { amount, quantity: None } => { /* existing */ }
Effect::DrawCards {
    amount: 1,
    quantity: Some(Quantity::ForEach {
        count: Count::DiscardedThisTurn,
    }),
} => Some("draw a card for each card you've discarded this turn".into()),
Effect::DrawCards { quantity: Some(_), .. } => None, // unclosed for-each forms
```

- [ ] **Step 5: Run unit tests — Expected: PASS**

- [ ] **Step 6: Rewrite Misty Knight golden**

```bash
cargo run -q -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- write-golden misty-knight-hero-for-hire
```

Expected `game-line` effect:

```json
{
  "kind": "draw_cards",
  "amount": 1,
  "quantity": { "kind": "for_each", "count": { "kind": "discarded_this_turn" } }
}
```

No `text` field. No `draw_for` kind anywhere in fixtures (`rg '"kind": "draw_for"' fixtures` → empty).

- [ ] **Step 7:** `cargo test -p mtg-compiler --tests` + `cargo run -q -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- check-baseline msh`  
  Expected: tests green; baseline OK

- [ ] **Step 8: Commit only if user asked**

---

### Task 4: Wave 1 — `TeamworkInstead` nested `effects`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`

```rust
TeamworkInstead {
    effects: Vec<Effect>,
    /// Full-sentence residual when nested effects are not emit-complete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
},
```

- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` — `try_teamwork_instead`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` — structural emit
- Modify: `packages/rs/mtg-compiler/src/honest.rs` — strip nested; clear `text` when emit-complete
- Modify: `packages/rs/mtg-compiler/src/compile/opaque.rs` — opaque if `text.is_some()` or empty effects with no structure; recurse children
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/joins.rs` — match new shape (still `TeamworkInstead { .. }`)
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs`
- Rewrite goldens: `team-tactics`, `cruel-alliance`, `earth-s-mightiest-heroes`

**Interfaces:**
- Produces: nested payoff effects; optional residual `text`
- Compile algorithm:

```rust
fn try_teamwork_instead(lower: &str, text: &str) -> Option<Effect> {
    let lower = lower.trim().trim_end_matches('.');
    let prefix = "if this spell was cast using teamwork,";
    if !lower.starts_with(prefix) {
        return None;
    }
    let mut rest = text.trim().trim_end_matches('.');
    // strip prefix case-insensitively from `rest`
    let rest_lower = rest.to_ascii_lowercase();
    let after = rest_lower.strip_prefix(prefix)?.trim_start();
    // map length: find same offset on original `rest`
    let rest = /* original slice after prefix */.trim_start();
    let rest = rest
        .strip_prefix("instead ")
        .or_else(|| rest.strip_prefix("Instead "))
        .unwrap_or(rest)
        .trim();
    let effects = parse_effect_text(rest);
    let emit_complete = effects_emit_complete(&effects); // no Clause; no keep-text-only children
    Some(Effect::TeamworkInstead {
        effects,
        text: if emit_complete {
            None
        } else {
            Some(text.trim().trim_end_matches('.').to_string())
        },
    })
}
```

Implement `effects_emit_complete` conservatively: false if any `Clause`, or any bucket-A keep-text child, or empty vec.

**Anchor expectations:**

| Card | Nested effects | `text` |
|------|----------------|--------|
| Team Tactics | `GrantKeyword { keyword: trample, to: …, until_end_of_turn }` (match printed “that creature also gains trample…”) | `None` if emit round-trips |
| Cruel Alliance | `Exile` + `GainLife { 3 }` (and/or destroy path as printed) | `None` if emit round-trips |
| Earth’s Mightiest | likely `Clause` or keep-text look/put | `Some(full sentence)` OK |

Emitter:

```rust
Effect::TeamworkInstead { effects, text } => {
    if let Some(t) = text {
        if !t.is_empty() {
            return Some(t.trim().trim_end_matches('.').to_string());
        }
    }
    let body = emit_effect_list(effects, ctx)?; // existing join helper if any; else join with ", "
    Some(format!(
        "If this spell was cast using teamwork, {body}"
    ))
    // Cruel Alliance needs "instead " before body when replacement — detect via
    // whether first effect replaces prior instruction: for wave 1, if body starts
    // with exile/destroy matching “instead” templates, prefix "instead ".
}
```

For Team Tactics printed text includes “that creature also gains trample until end of turn” — prefer parsing/emitting that exact wording (may need a small grant pattern for “that creature also gains KEYWORD until end of turn”). If emit cannot match oracle, keep `text: Some(...)` so honest does not regress.

Honest strip:

```rust
Effect::TeamworkInstead { text, effects } => {
    strip_effects(effects);
    if text_should_clear(effects) {
        *text = None;
    }
}
```

`text_should_clear`: same predicate as `effects_emit_complete`.

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn teamwork_trample_nested() {
    let fx = parse_effect_text(
        "If this spell was cast using teamwork, that creature also gains trample until end of turn",
    );
    let Effect::TeamworkInstead { effects, text } = &fx[0] else {
        panic!("{:?}", fx);
    };
    assert!(text.is_none());
    assert!(matches!(
        &effects[0],
        Effect::GrantKeyword { keyword, .. } if keyword == "trample"
    ));
}

#[test]
fn teamwork_instead_exile_gain_life() {
    let fx = parse_effect_text(
        "If this spell was cast using teamwork, instead exile target creature and you gain 3 life",
    );
    let Effect::TeamworkInstead { effects, text } = &fx[0] else {
        panic!("{:?}", fx);
    };
    assert!(text.is_none());
    assert!(matches!(effects[0], Effect::Exile { .. }));
    assert!(matches!(effects[1], Effect::GainLife { amount: 3 }));
}
```

- [ ] **Step 2: Run — Expected: FAIL**

- [ ] **Step 3: Change IR shape; fix compile errors; implement parser + grant/exile patterns needed for anchors**

- [ ] **Step 4: Implement emitter + honest strip + opaque recurse**

- [ ] **Step 5: Unit tests PASS**

- [ ] **Step 6: Rewrite goldens**

```bash
cargo run -q -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- write-golden team-tactics
cargo run -q -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- write-golden cruel-alliance
cargo run -q -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- write-golden earth-s-mightiest-heroes
```

- [ ] **Step 7: Full verify**

```bash
cargo test -p mtg-compiler --tests
cargo run -q -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml -- check-baseline msh
```

Expected: PASS; baseline OK; zero `"kind": "draw_for"` in fixtures; teamwork anchors show `effects` arrays.

- [ ] **Step 8: Commit only if user asked**

---

### Task 5: Spec checklist + plan self-check note

**Files:**
- Modify: `docs/superpowers/specs/2026-08-15-effect-semantic-cr-design.md` — tick wave 0–1 success bullets that this plan closes

- [ ] **Step 1: Mark in the spec success criteria:**
  - Shared blocks `Duration`/`XDef` present
  - No `DrawFor`
  - Teamwork nested `effects`
  - Opaque radar covers keep-text A
- [ ] **Step 2: Leave waves 2–6 unchecked**
- [ ] **Step 3: Commit only if user asked**

---

## Plan self-review

**Spec coverage (waves 0–1 only):**
- Duration + XDef scaffolds → Task 1
- Opaque radar keep-text A → Task 2
- DrawFor collapse → Task 3
- TeamworkInstead nested → Task 4
- Success criteria ticks → Task 5
- Waves 2–6 explicitly out of plan (separate plans later)

**Placeholders:** None intentional; Team Tactics emit may keep residual `text` if “also gains” pattern needs a follow-up micro-fix inside Task 4 — allowed by honesty policy.

**Type consistency:** `DrawCards.quantity: Option<Quantity>`; `Count::DiscardedThisTurn`; `TeamworkInstead { effects, text: Option<String> }`; `Duration`/`XDef` unused by Effect until later waves.
