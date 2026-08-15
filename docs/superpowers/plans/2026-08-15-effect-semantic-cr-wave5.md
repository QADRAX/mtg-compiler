# Effect semantic CR — Wave 5 (zone verbs) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace keep-text zone verbs with typed `Look`/`Reveal`/`Search`/`CounterSpell`, absorb `LookAtTop`, delete `LookOrReveal`/`SearchLibrary`/`Return`; keep MSH baselines.

**Architecture:** Approach A — separate verb kinds; chains are multiple effects; reuse `PutRestOnBottom` and typed returns. Residual `text` only on parse failure.

**Tech Stack:** Rust `mtg-compiler`, serde camelCase, CLI from `packages/rs`.

**Spec:** `docs/superpowers/specs/2026-08-15-effect-semantic-cr-wave5-design.md`

## Global Constraints

- MSH `honestOk` / `goldenCount` must not drop.
- No `write-golden --all`; only touched slugs.
- Cosmic Cube may-cast payoff may stay `Clause` / residual.
- Commit only if the user asks.
- Work from `packages/rs` for cargo/CLI.

## File map

| Path | Role |
|------|------|
| `ir/effect.rs` | Add `Look`, `Reveal`, `Search`, `SearchPut`; reshape `CounterSpell`; tip `ReturnToBattlefield.what`; delete keep-text kinds + `LookAtTop` |
| `compile/effect_text/zone_effect.rs` | **Create** parsers |
| `compile/effect_text/mod.rs` | Wire parsers; remove keep-text arms |
| `compile/patterns/look_at_top.rs` | Emit `Look` |
| `decompile/wording/effects.rs` + `joins.rs` | Structural emit + join updates |
| `honest.rs` / `opaque.rs` / `fixture_status.rs` | Optional text strip/radar |
| Tests + goldens | Anchors listed in Task 5 |

---

### Task 1: IR reshape

**Files:** `ir/effect.rs`, any `ReturnToBattlefield` construction sites

**Produces:**

```rust
Look { zone: Zone, count: Option<i64>, anytime: bool, text: Option<String> }
Reveal { filter: ObjectFilter, to_hand: bool, optional: bool, text: Option<String> }
SearchPut::Battlefield { tapped: bool } | Hand
Search { zone: Zone, filter: ObjectFilter, put: SearchPut, shuffle: bool, text: Option<String> }
CounterSpell { filter: ObjectFilter, text: Option<String> }
ReturnToBattlefield { what: ObjectRef, tapped: bool, at_next_end_step: bool }
// delete LookOrReveal, SearchLibrary, Return, LookAtTop
```

- [x] **Step 1:** Apply IR changes; fix compile errors at construction sites with temporary keep-text `Look`/`Search`/`CounterSpell` where needed.
- [x] **Step 2:** `cargo check -p mtg-compiler`
- [ ] **Step 3:** Commit only if user asked

---

### Task 2: Compile zone parsers

**Files:** Create `compile/effect_text/zone_effect.rs`; modify `mod.rs`; `look_at_top.rs`

**Produces:**
- `try_look_top_n` → `Look { count: Some(n), zone: Library, … }`
- `try_reveal_from_among` → `Reveal`
- Replace `SearchLibrary` arm → `try_search`
- Replace `CounterSpell` text arm → `CounterSpell { filter }`
- `LookAtTop` pattern → `Look { count: None, anytime: true, zone: Library }`
- Split multi-sentence look/reveal/bottom in `parse_effect_text` / instruction split as needed

**Tests (failing first):**

```rust
#[test]
fn look_top_three() {
    let fx = parse_effect_text("Look at the top three cards of your library");
    assert!(matches!(&fx[0], Effect::Look { count: Some(3), zone: Zone::Library, anytime: false, text: None }));
}

#[test]
fn search_evolving_wilds() {
    let fx = parse_effect_text(
        "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle",
    );
    assert!(matches!(&fx[0], Effect::Search { shuffle: true, put: SearchPut::Battlefield { tapped: true }, text: None, .. }));
}

#[test]
fn counter_target_spell() {
    let fx = parse_effect_text("Counter target spell");
    assert!(matches!(&fx[0], Effect::CounterSpell { text: None, .. }));
}
```

- [x] **Step 1–4:** TDD each parser; `cargo test -p mtg-compiler look_top_three` etc.
- [ ] **Step 5:** Commit only if user asked

---

### Task 3: Decompile + honest/opaque/joins

**Files:** `decompile/wording/effects.rs`, `joins.rs`, `honest.rs`, `opaque.rs`, `fixture_status.rs`

- Emit Look / Reveal / Search / CounterSpell structurally.
- Joins: `LookOrReveal` → `Look`/`Reveal`.
- Strip clears `text` when emit-complete; radar on `text: Some`.

- [x] **Step 1–3:** Implement + `cargo test -p mtg-compiler --tests` (goldens may fail until Task 4)
- [ ] **Step 4:** Commit only if user asked

---

### Task 4: Goldens + baseline + spec tick

**Slugs:** `avengers-tower`, `h-e-r-b-i-e-scout-unit`, `cosmic-cube`, `chord-of-calling`, `evolving-wilds`, `we-say-thee-nay`, plus any still on `look_at_top` / `look_or_reveal` / `search_library` / text `return` / `counter_spell` text-only (discover with rg).

```bash
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden <slug>
cargo test -p mtg-compiler --tests
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- check-baseline msh
```

- [x] **Step 1:** Batch write-golden
- [x] **Step 2:** Assert old kinds gone in those files
- [x] **Step 3:** Tests + baseline PASS
- [x] **Step 4:** Tick success criteria in wave5 + parent design
- [ ] **Step 5:** Commit only if user asked

---

## Plan self-review

**Spec coverage:** Look/Reveal/Search/Counter/LookAtTop migration/Return collapse → Tasks 1–4; Cosmic residual documented out.

**Type consistency:** `SearchPut`, `Look.count: Option<i64>`, `Reveal.{to_hand,optional}`, `CounterSpell.filter`, `ReturnToBattlefield.what: ObjectRef`.
