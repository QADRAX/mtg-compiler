# MSH Honest Wave 2 (Reminders + Clause Families) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Strip parenthetical reminders from `KeywordLine` IR, emit already-typed destroy/exile/pump/grant/cant-attack/sacrifice-self effects, tipar discard/sacrifice/return subsets that today become `Effect::Clause`, then promote and ratchet MSH baseline.

**Architecture:** Keep the honest gate unchanged. Fix KeywordLine storage to use `strip_reminders` output. Expand `parse_effect_text` / `try_one` so fewer sentences become `Clause`, and extend `wording.rs` emitters so `can_emit_ability` stops stamping recoverable paragraphs for those families.

**Tech Stack:** Rust (`mtg-compiler`, `mtg-compiler-cli`), fixtures under `fixtures/cards/sets/msh/`, baseline `fixtures/corpora/baselines/msh.json`.

## Global Constraints

- Follow [docs/superpowers/specs/2026-08-15-msh-honest-wave2-design.md](../specs/2026-08-15-msh-honest-wave2-design.md).
- Never promote on `roundTripOk` alone; never re-enable `write-golden --all`.
- Do not commit unless the user explicitly asks.
- No opaque named-create / sourced-damage / teamwork-if work in this plan.
- `promote-set` must keep skipping slugs that already exist under `core/`.
- Alien Invasion and wave-1 goldens must stay green.

## File map

| Path | Role |
|---|---|
| `packages/rs/mtg-compiler/src/compile/patterns/mod.rs` | KeywordLine stores stripped text |
| `packages/rs/mtg-compiler/src/compile/mod.rs` | Sidecar KeywordLine stripped |
| `packages/rs/mtg-compiler/src/compile/paragraph.rs` | Existing `strip_reminders` |
| `packages/rs/mtg-compiler/src/compile/effect_text.rs` | Discard / sacrifice / return / grant parsers |
| `packages/rs/mtg-compiler/src/ir/effect.rs` | Optional `Discard` / `Sacrifice` variants |
| `packages/rs/mtg-compiler/src/decompile/wording.rs` | Emitters |
| `packages/rs/mtg-compiler/tests_unit/…` | Unit tests |
| `fixtures/cards/sets/msh/agent-of-atlas/` | Re-promote after reminder fix |
| `fixtures/corpora/baselines/msh.json` | Ratchet |

---

### Task 0: KeywordLine without reminders

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/mod.rs` (~143–145)
- Modify: `packages/rs/mtg-compiler/src/compile/mod.rs` (~88–95)
- Test: `packages/rs/mtg-compiler/tests_unit/compile/patterns/keyword_line_reminders.rs` (wire from `patterns/mod.rs` or new `#[cfg(test)]` path)
- Re-promote: `agent-of-atlas` (and any golden whose KeywordLine still has `(`)

**Interfaces:**
- Consumes: `strip_reminders` / existing `match_text` in `try_match_paragraph`
- Change: `Ability::KeywordLine { text }` must equal reminder-stripped keyword line (e.g. `"Prowess"`), never `"Prowess (…)"`.

- [ ] **Step 1: Failing test**

```rust
#[test]
fn keyword_line_drops_reminder() {
    let card = CardOracle {
        oracle_key: "Agent of Atlas".into(),
        name: "Agent of Atlas".into(),
        mana_cost: Some("{1}{W}".into()),
        cmc: Some(2.0),
        type_line: Some("Creature — Human Spy Hero".into()),
        oracle_text: Some(
            "Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)"
                .into(),
        ),
        colors: Some(vec!["W".into()]),
        color_identity: vec!["W".into()],
        keywords: vec!["Prowess".into()],
        power: Some("2".into()),
        toughness: Some("2".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    };
    let r = crate::compile(&card).unwrap();
    let abs = r.graph.play_lines[0].ability_slice();
    let line = abs.iter().find_map(|a| match a {
        Ability::KeywordLine { text } => Some(text.as_str()),
        _ => None,
    });
    // After fix: either no KeywordLine (KeywordAbility prowess emits) or text == "Prowess"
    if let Some(t) = line {
        assert_eq!(t, "Prowess");
        assert!(!t.contains('('));
    }
}
```

- [ ] **Step 2: Implement**

```rust
// patterns/mod.rs — keyword-only branch:
Ability::KeywordLine {
    text: match_text.clone(), // NOT paragraph.trim()
}

// compile/mod.rs — sidecar:
Ability::KeywordLine {
    text: crate::compile::paragraph::strip_reminders(para),
}
```

If `strip_reminders(para)` is empty (reminder-only paragraph), skip inserting sidecar KeywordLine.

- [ ] **Step 3: Run** `cargo test -p mtg-compiler keyword_line_drops_reminder` — PASS

- [ ] **Step 4: Re-promote Agent of Atlas**

```bash
cargo run -p mtg-compiler-cli --bin mtg-compiler -- promote-golden agent-of-atlas
```

Confirm `game-line.json` KeywordLine (if any) has no `(`.

- [ ] **Step 5: Commit** (only if user asked)

---

### Task 1: Emit Destroy / Exile / Pump / GrantKeyword / CantAttackOrBlock / SacrificeSelf

**Files:**
- Modify: `packages/rs/mtg-compiler/src/decompile/wording.rs` (`emit_effect`)
- Test: `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs`

**Interfaces:**
- Consumes existing IR:

```rust
Effect::Destroy { filter }
Effect::Exile { filter }
Effect::Pump { power, toughness, filter, until_end_of_turn }
Effect::GrantKeyword { keyword, to }
Effect::CantAttackOrBlock { to }
Effect::SacrificeSelf
```

- Emit shapes (lowercase fragments; sentence path capitalizes):

```text
destroy {filter}
exile {filter}
{filter} gets {+|-}N/{+|-}M until end of turn   // when until_end_of_turn
{filter} gets {+|-}N/{+|-}M                     // otherwise
// GrantKeyword / CantAttackOrBlock: match EffectTo variants already used by aura_equip_grant
sacrifice this creature   // or "sacrifice it" / "sacrifice this enchantment" via EmitCtx.source_types when obvious; prefer "Sacrifice this {noun}" for SacrificeSelf
```

Inspect `EffectTo` in `ir/target.rs` and emit only variants you can phrase; return `None` for unknown `to`.

- [ ] **Step 1: Failing tests** — destroy target creature; pump +2/+2 UEOT; sacrifice self on creature.

- [ ] **Step 2: Implement `emit_effect` arms**

- [ ] **Step 3: `cargo test -p mtg-compiler wording` + full `cargo test -p mtg-compiler`** — PASS  
  Re-promote goldens that drop `oracleParagraph` because `can_emit` became true (same as wave 1 mana lands).

- [ ] **Step 4: Commit** (only if user asked)

---

### Task 2: Discard subset

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs` — add:

```rust
Discard {
    /// 0 = entire hand (`discard your hand`); else N cards (`1` = "a card").
    amount: i64,
    /// When true, amount is ignored and phrase is "discard your hand".
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    your_hand: bool,
}
```

- Modify: `packages/rs/mtg-compiler/src/compile/effect_text.rs` — in `try_one`, before falling through to `None`:

```rust
if let Some(fx) = try_discard(&lower) { return Some(vec![fx]); }
```

```rust
fn try_discard(lower: &str) -> Option<Effect> {
    if lower == "discard your hand" {
        return Some(Effect::Discard { amount: 0, your_hand: true });
    }
    if lower == "discard a card" {
        return Some(Effect::Discard { amount: 1, your_hand: false });
    }
    if let Some(rest) = lower.strip_prefix("discard ") {
        if let Some(n) = number_word_or_digit(rest.strip_suffix(" cards")?) {
            return Some(Effect::Discard { amount: n, your_hand: false });
        }
    }
    None
}
```

Reuse existing number helpers if present; otherwise add a tiny `number_word_or_digit` for `two`/`2`/….

- Modify: `wording.rs` emit:

```text
discard a card | discard N cards | discard your hand
```

- Update `fixture_status` / `honest` strip only if new fields need clearing (none).

- Test: `tests_unit/compile/effect_text.rs` + wording tests.

- [ ] **Step 1: Failing parse + emit tests**

- [ ] **Step 2: IR + parse + emit**

- [ ] **Step 3: `cargo test -p mtg-compiler`** — PASS

- [ ] **Step 4: Commit** (only if user asked)

---

### Task 3: Sacrifice non-self subset

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`:

```rust
Sacrifice {
    filter: String, // e.g. "a creature", "an artifact"
}
```

Keep `SacrificeSelf` for `sacrifice this` / `sacrifice it`.

- Modify: `effect_text.rs`:

```rust
// after SacrificeSelf checks:
if let Some(rest) = lower.strip_prefix("sacrifice ") {
    if rest.starts_with("this") || rest == "it" {
        // already handled
    } else {
        return Some(vec![Effect::Sacrifice {
            filter: text["sacrifice ".len()..].trim().to_string(),
        }]);
    }
}
```

Only accept short filters (no commas / “unless” / “if”) — if `rest.contains(" unless") || rest.contains(',')` → leave as Clause (`None` from try path).

- Emit: `sacrifice {filter}`

- [ ] **Step 1–3:** TDD as Task 2

- [ ] **Step 4: Commit** (only if user asked)

---

### Task 4: Return subset (GY → hand)

**Files:**
- Modify: `ir/effect.rs` — prefer replacing opaque text form for the subset:

```rust
ReturnToHand {
    filter: String, // "target creature card" etc.
    from: String,   // "graveyard" for this oleada
}
```

Or narrow existing `Return { text }` usage: when parse matches the canonical sentence, emit `ReturnToHand` instead of `Return { text }`.

Canonical parse (lowercase):

```text
return target creature card from your graveyard to your hand
return target card from your graveyard to your hand
```

- `fixture_status`: `Return { text }` stays swallowed; `ReturnToHand` is clean (no leftover).
- Emit: `Return {filter} from your {from} to your hand`

- [ ] **Step 1–3:** TDD

- [ ] **Step 4: Commit** (only if user asked)

---

### Task 5: Grant keyword until EOT (effect_text)

**Files:**
- Modify: `effect_text.rs` — detect:

```text
{subject} gains {keyword} until end of turn
{subject} gains {keyword1} and {keyword2} until end of turn  // optional: only single keyword in wave 2
```

Map subject `this creature` / `it` / target phrases to `EffectTo` variants already used by `aura_equip_grant` / `static_grant`. If subject cannot map → Clause.

- Emit already handled in Task 1 for `GrantKeyword`.

- [ ] **Step 1: Failing test** — `this creature gains flying until end of turn` → `GrantKeyword`, not `Clause`.

- [ ] **Step 2: Implement**

- [ ] **Step 3: Tests PASS**

- [ ] **Step 4: Commit** (only if user asked)

---

### Task 6: Measure, promote, baseline

**Steps:**

- [ ] **Step 1:** `cargo test -p mtg-compiler` — all PASS

- [ ] **Step 2:**

```bash
cargo run -q -p mtg-compiler-cli --bin honest_hist -- msh
```

Expect: `honestOk` > baseline pin; `leftover:clause` ≤ previous (~166).

- [ ] **Step 3:**

```bash
cargo run -p mtg-compiler-cli --bin mtg-compiler -- promote-set msh --dry-run
cargo run -p mtg-compiler-cli --bin mtg-compiler -- promote-set msh
cargo run -p mtg-compiler-cli --bin mtg-compiler -- check-baseline msh
```

- [ ] **Step 4:** Re-promote any stale goldens failing `golden_harnesses_compile_equal_game_line`.

- [ ] **Step 5: Commit** (only if user asked)

---

## Spec coverage

| Spec item | Task |
|---|---|
| KeywordLine without reminders | 0 |
| Emit Destroy/Exile/Pump/Grant/CantAttack/SacrificeSelf | 1 |
| Discard subset | 2 |
| Sacrifice non-self | 3 |
| Return subset | 4 |
| Gains keyword UEOT | 5 |
| Promote + baseline | 6 |
| Skip core slugs | (existing promote-set; verify in 6) |
| No opaques | (out) |

## Self-review

- No TBD placeholders; IR field names for Discard/Sacrifice/ReturnToHand are fixed above — implementers must use these names consistently in parse, emit, and tests.
- Task 1 may unlock honest cards before Tasks 2–5; that is expected.
- If `number_word_or_digit` already exists under another name in `effect_text.rs`, reuse it instead of duplicating.
