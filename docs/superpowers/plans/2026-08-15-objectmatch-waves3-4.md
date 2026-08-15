# ObjectMatch Waves 3–4 (MSH-shaped) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Type MSH anchor NPs without `filter.text`, and replace `Selection.quantity` strings with `QuantitySpec`.

**Architecture:** Extend `ObjectMatch` / `np::{parse,emit}` only — no parallel NP parsers in `effect_text`. Selection (targeted + quantity) stays on `any_of` parents; children are predicate-only. Honesty leftover `filter_text` remains; baseline pin may drop.

**Tech Stack:** Rust (`mtg-compiler`), serde JSON goldens under `fixtures/cards`, CLI `write-golden` / `check-baseline msh`.

## Global Constraints

- Spec: `docs/superpowers/specs/2026-08-15-objectmatch-waves3-4-design.md`
- Single NP path: `packages/rs/mtg-compiler/src/np/{parse,emit}.rs`
- Do **not** type names / `he`/`she` / ability-as-source / Effect wave 6 / keep-text honesty radar
- `Quantity` (effect Fixed/ForEach) ≠ `QuantitySpec` (selection) — do not conflate
- Commits: only when the user explicitly asks (user rule); otherwise skip commit steps
- PowerShell: do not `Set-Content` Rust sources (UTF-8 corruption); use ApplyPatch / Write tools

## File map

| File | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/filter.rs` | `QuantitySpec`, `NumPred`, `any_of`, `other_than`; `Selection.quantity` type change; re-export |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | Export `QuantitySpec`, `NumPred` |
| `packages/rs/mtg-compiler/src/np/parse.rs` | Peel quantity enum, negations, and/or, zone suffixes, `any_of`, `other_than` |
| `packages/rs/mtg-compiler/src/np/emit.rs` | Emit quantity / notTypes / and-or / any_of / other_than |
| `packages/rs/mtg-compiler/src/decompile/wording/trigger.rs` | Compare `QuantitySpec::OneOrMore` instead of string |
| `packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs` | Set `QuantitySpec::OneOrMore` |
| `packages/rs/mtg-compiler/src/compile/effect_text/*` | Only if Secret Invasion duration must split off the filter NP |
| Anchor `fixtures/cards/sets/msh/*/game-line.json` | Rewrite via `write-golden` |
| `fixtures/corpora/baselines/msh.json` | Pin live honestOk/goldenCount |
| Spec success checkboxes | Tick when done |

---

### Task 1: `QuantitySpec` IR + parse/emit migration

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`
- Modify: `packages/rs/mtg-compiler/src/np/parse.rs`
- Modify: `packages/rs/mtg-compiler/src/np/emit.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/trigger.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs`
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/patterns/triggered_generic.rs`
- Test: unit tests inside `np/parse.rs` / `np/emit.rs` (existing `#[cfg(test)]` modules)

**Interfaces:**
- Consumes: current `Selection { targeted, quantity: Option<String> }`
- Produces:
  ```rust
  pub enum QuantitySpec {
      OneOrMore,
      Exactly { n: i64 },
      UpTo { n: i64 },
      EachOfUpTo { n: i64 },
  }
  // Selection.quantity: Option<QuantitySpec>
  // serde: tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase"
  ```

- [ ] **Step 1: Write failing tests for typed quantity**

In `np/parse.rs` tests, replace string assertions:

```rust
assert_eq!(f.selection.quantity, Some(QuantitySpec::UpTo { n: 1 }));
```

Add:

```rust
#[test]
fn parse_each_of_up_to_two_target_creatures() {
    let f = parse("each of up to two target creatures");
    assert_eq!(f.characteristics.types, vec!["creature"]);
    assert!(f.selection.targeted);
    assert_eq!(f.selection.quantity, Some(QuantitySpec::EachOfUpTo { n: 2 }));
    assert!(f.text.is_none());
}
```

In `np/emit.rs` tests, construct with `QuantitySpec::UpTo { n: 1 }` and expect `"up to one target creature card"`.

- [ ] **Step 2: Run tests — expect compile/type errors or FAIL**

```bash
cd packages/rs
cargo test -p mtg-compiler --lib parse_up_to_ -- --nocapture
cargo test -p mtg-compiler --lib emit_up_to_ -- --nocapture
```

Expected: FAIL (type mismatch or assertion) until IR + parse updated.

- [ ] **Step 3: Add `QuantitySpec` and switch `Selection.quantity`**

In `filter.rs`, above `Selection`:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum QuantitySpec {
    OneOrMore,
    Exactly { n: i64 },
    UpTo { n: i64 },
    EachOfUpTo { n: i64 },
}
```

Change `Selection.quantity` to `Option<QuantitySpec>`. Update comment. Export from `ir/mod.rs`.

- [ ] **Step 4: Update parse/emit + call sites**

`parse.rs`:
- `up_to` → `QuantitySpec::UpTo { n }`
- `one or more` → `QuantitySpec::OneOrMore`
- Add peel for `each of up to N` **before** plain `up to N` (same `take_count_word` helper)

`emit.rs`:
```rust
match filter.selection.quantity.as_ref() {
    Some(QuantitySpec::UpTo { n }) => parts.push(format!("up to {}", count_word_i64(*n)?)),
    Some(QuantitySpec::EachOfUpTo { n }) => {
        parts.push(format!("each of up to {}", count_word_i64(*n)?))
    }
    Some(QuantitySpec::OneOrMore) => { /* handled in non-targeted path */ }
    Some(QuantitySpec::Exactly { n }) => parts.push(count_word_i64(*n)?.to_string()),
    None => {}
}
```

Plural checks: `matches!(quantity, Some(QuantitySpec::OneOrMore))` instead of `as_deref() == Some("one_or_more")`.

`triggered_generic.rs` / `trigger.rs` / tests: same enum match.

- [ ] **Step 5: Run unit tests**

```bash
cargo test -p mtg-compiler --lib np:: -- --nocapture
cargo test -p mtg-compiler --lib triggered_generic -- --nocapture
```

Expected: PASS for NP + trigger quantity tests. Golden harness may FAIL until Task 6 rewrites fixtures — acceptable mid-plan if you skip `golden_harnesses` until Task 6; prefer fixing quantity-only fixtures early:

```bash
# fixtures with string quantity (rewrite after compile still produces enum):
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden unliving-legionnaire
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden s-h-i-e-l-d-flying-car
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden she-hulk-jade-defender
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden abomination-terrifying-titan
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden the-mighty-thor-jane-foster
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden attuma-atlantean-warlord
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden storm-windrider
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden the-thing-ben-grimm
```

- [ ] **Step 6: Commit (only if user asked)**

```bash
git add packages/rs/mtg-compiler/src/ir/filter.rs packages/rs/mtg-compiler/src/ir/mod.rs \
  packages/rs/mtg-compiler/src/np packages/rs/mtg-compiler/src/decompile/wording/trigger.rs \
  packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs \
  packages/rs/mtg-compiler/tests_unit/compile/patterns/triggered_generic.rs \
  fixtures/cards/sets/msh
git commit -m "$(cat <<'EOF'
feat(ir): type Selection.quantity as QuantitySpec

Replace opaque up_to_N / one_or_more strings so NP selection is queryable.
EOF
)"
```

---

### Task 2: IR — `NumPred`, `any_of`, `other_than`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`
- Create/modify tests: add `#[cfg(test)]` serde round-trip in `filter.rs` or `tests_unit/ir/` (follow existing `duration_x_def.rs` pattern)

**Interfaces:**
- Consumes: `ObjectMatch`, `MatchContext`, `Characteristics`, `ObjectRef`
- Produces:
  ```rust
  pub enum NumPred { Eq { n: i64 }, Gte { n: i64 }, Lte { n: i64 } }
  // Characteristics: mana_value/power/toughness: Option<NumPred>
  // MatchContext.other_than: Option<ObjectRef>
  // ObjectMatch.any_of: Option<Vec<ObjectMatch>>
  ```

- [ ] **Step 1: Failing serde / shape test**

```rust
#[test]
fn object_match_any_of_serde() {
    let m = ObjectMatch {
        any_of: Some(vec![
            ObjectMatch {
                zone: Some(Zone::Battlefield),
                characteristics: Characteristics {
                    types: vec!["creature".into()],
                    ..Default::default()
                },
                ..Default::default()
            },
            ObjectMatch {
                kind: ObjectKind::Card,
                zone: Some(Zone::Graveyard),
                characteristics: Characteristics {
                    types: vec!["creature".into()],
                    ..Default::default()
                },
                ..Default::default()
            },
        ]),
        selection: Selection {
            targeted: true,
            quantity: Some(QuantitySpec::UpTo { n: 1 }),
        },
        ..Default::default()
    };
    let v = serde_json::to_value(&m).unwrap();
    assert!(v.get("anyOf").is_some());
    let back: ObjectMatch = serde_json::from_value(v).unwrap();
    assert_eq!(back, m);
}
```

- [ ] **Step 2: Run — FAIL (fields missing)**

```bash
cargo test -p mtg-compiler --lib object_match_any_of_serde -- --nocapture
```

- [ ] **Step 3: Add fields**

`Characteristics`: optional `mana_value`, `power`, `toughness` (`Option<NumPred>`), update `is_empty`.

`MatchContext`: `other_than: Option<ObjectRef>`, update `is_empty`.

`ObjectMatch`: `any_of: Option<Vec<ObjectMatch>>` with `skip_serializing_if = "Option::is_none"`. Document nesting rule in a doc comment: selection on parent; empty leaf characteristics/kind on parent when `any_of` is set.

Export `NumPred`, `QuantitySpec` from `ir/mod.rs`.

- [ ] **Step 4: Run test — PASS**

```bash
cargo test -p mtg-compiler --lib object_match_any_of_serde -- --nocapture
```

- [ ] **Step 5: Commit (only if user asked)**

```bash
git commit -m "feat(ir): ObjectMatch any_of, other_than, NumPred"
```

---

### Task 3: NP — negations, permanent, and/or (Justice, Wiccan, Guerrilla, Rewrite)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/np/parse.rs`
- Modify: `packages/rs/mtg-compiler/src/np/emit.rs`

**Interfaces:**
- Consumes: `QuantitySpec`, `Characteristics.not_types` / `not_subtypes`, `MatchContext.nontoken` / `another`
- Produces: structured filters for:
  - `up to one target nonland, nontoken permanent`
  - `another target nonland, nontoken permanent`
  - `target noncreature artifact or noncreature enchantment`
  - `up to two target instant and/or sorcery cards`

- [ ] **Step 1: Write failing parse/emit tests**

```rust
#[test]
fn parse_up_to_one_target_nonland_nontoken_permanent() {
    let f = parse("up to one target nonland, nontoken permanent");
    assert_eq!(f.characteristics.not_types, vec!["land"]);
    assert!(f.characteristics.types.is_empty()); // not "permanent" as a type
    assert!(f.context.nontoken);
    assert!(f.selection.targeted);
    assert_eq!(f.selection.quantity, Some(QuantitySpec::UpTo { n: 1 }));
    assert!(f.text.is_none());
}

#[test]
fn parse_noncreature_artifact_or_enchantment() {
    let f = parse("target noncreature artifact or noncreature enchantment");
    assert_eq!(f.characteristics.types, vec!["artifact", "enchantment"]);
    assert_eq!(f.characteristics.not_types, vec!["creature"]);
    assert!(f.text.is_none());
}

#[test]
fn parse_instant_and_or_sorcery_cards() {
    let f = parse("up to two target instant and/or sorcery cards");
    assert!(matches!(f.kind, ObjectKind::Card));
    assert_eq!(f.characteristics.types, vec!["instant", "sorcery"]);
    assert_eq!(f.selection.quantity, Some(QuantitySpec::UpTo { n: 2 }));
    assert!(f.text.is_none());
}
```

Emit tests must round-trip Guerrilla to **distributed** `noncreature artifact or noncreature enchantment`, and Rewrite to `instant and/or sorcery cards`.

- [ ] **Step 2: Run — FAIL**

```bash
cargo test -p mtg-compiler --lib parse_up_to_one_target_nonland -- --nocapture
cargo test -p mtg-compiler --lib parse_noncreature -- --nocapture
cargo test -p mtg-compiler --lib parse_instant_and_or -- --nocapture
```

- [ ] **Step 3: Implement peel**

In `parse_core` **before** `if s.contains(',') { return None }`:

1. Peel repeated prefixes: `nonland `, `noncreature `, `nontoken ` (already), `non-Aura ` / `non-aura ` → `not_subtypes: ["Aura"]`.
2. Allow comma between modifiers: strip `, ` between `nonland` and `nontoken`.
3. Head `permanent` / `permanents` → leave `types` empty (default Permanent kind); do **not** push `"permanent"` into `types`. Fix existing `nonland permanent` branch accordingly.
4. `and/or` between two card types + optional trailing `card` (already stripped): treat like ` or ` for types.
5. For Guerrilla: peel `noncreature` once per disjunct when splitting ` or `, or peel once and apply `not_types` to the whole OR when both sides share the same negation — either way end state matches the test.

`emit`: if `not_types == ["creature"]` and `types` len == 2, emit `noncreature {a} or noncreature {b}`. If `types == [instant, sorcery]` and `kind == Card`, emit `instant and/or sorcery card(s)`.

- [ ] **Step 4: Run — PASS**

```bash
cargo test -p mtg-compiler --lib np:: -- --nocapture
```

- [ ] **Step 5: Commit (only if user asked)**

---

### Task 4: NP — `any_of` (Taskmaster, Absorbing Man)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/np/parse.rs`
- Modify: `packages/rs/mtg-compiler/src/np/emit.rs`

**Interfaces:**
- Consumes: `ObjectMatch.any_of`, `Zone`, parent `Selection`
- Produces: Taskmaster + Absorbing Man shapes from the spec

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn parse_taskmaster_zone_or() {
    let f = parse(
        "up to one target creature on the battlefield or creature card in a graveyard",
    );
    let arms = f.any_of.as_ref().expect("any_of");
    assert_eq!(arms.len(), 2);
    assert_eq!(arms[0].zone, Some(Zone::Battlefield));
    assert_eq!(arms[0].characteristics.types, vec!["creature"]);
    assert!(matches!(arms[1].kind, ObjectKind::Card));
    assert_eq!(arms[1].zone, Some(Zone::Graveyard));
    assert_eq!(f.selection.quantity, Some(QuantitySpec::UpTo { n: 1 }));
    assert!(f.selection.targeted);
    assert!(f.text.is_none());
}

#[test]
fn parse_absorbing_man_or() {
    let f = parse("up to one target artifact, non-Aura enchantment, or land");
    let arms = f.any_of.as_ref().expect("any_of");
    assert_eq!(arms.len(), 3);
    assert_eq!(arms[1].characteristics.not_subtypes, vec!["Aura"]);
    assert!(f.text.is_none());
}
```

Emit round-trips must match oracle substrings (no `filter.text`).

- [ ] **Step 2: Run — FAIL**

```bash
cargo test -p mtg-compiler --lib parse_taskmaster -- --nocapture
cargo test -p mtg-compiler --lib parse_absorbing -- --nocapture
```

- [ ] **Step 3: Implement**

Parse strategy (after quantity/target peel, before leaf core):

1. Split top-level ` or ` / `, …, or ` carefully (Absorbing Man uses Oxford comma list).
2. If ≥2 arms and (zones differ **or** `not_subtypes`/`not_types` not uniform) → parse each arm as leaf (no quantity/target), set parent `any_of`, copy selection onto parent.
3. Zone suffixes on arms: `on the battlefield` → `Zone::Battlefield`; `in a graveyard` / `in your graveyard` → `Zone::Graveyard`.

Emit: `format!("{} or {}", emit_arm(a), emit_arm(b))` with parent prefixes for `up to`/`target` once; arms omit them. For 3-way Absorbing Man, join with `, ` and final `, or `.

- [ ] **Step 4: Run — PASS**

```bash
cargo test -p mtg-compiler --lib np:: -- --nocapture
```

- [ ] **Step 5: Commit (only if user asked)**

---

### Task 5: NP — `other_than` + Secret Invasion duration split

**Files:**
- Modify: `packages/rs/mtg-compiler/src/np/parse.rs`
- Modify: `packages/rs/mtg-compiler/src/np/emit.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` (GainControl / continuous duration peel if the full sentence is currently stuffed into the filter)

**Interfaces:**
- Consumes: `MatchContext.other_than: Option<ObjectRef>`
- Produces: outer NP without `until this Aura leaves the battlefield` in `filter.text`

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn parse_creature_other_than_enchanted() {
    let f = parse("up to one target creature other than enchanted creature");
    assert_eq!(f.characteristics.types, vec!["creature"]);
    let tip = f.context.other_than.as_ref().expect("other_than");
    match tip {
        ObjectRef::Filter { filter } => {
            assert_eq!(filter.characteristics.types, vec!["creature"]);
            assert_eq!(filter.context.status, vec!["enchanted"]);
            assert!(filter.text.is_none());
        }
        _ => panic!("expected Filter tip"),
    }
    assert!(f.text.is_none());
}
```

If compile currently binds the whole GainControl filter including `until…`, add an effect_text unit test that `until this Aura leaves the battlefield` lands on `duration` / residual effect field, not on `filter.text`.

- [ ] **Step 2: Run — FAIL**

```bash
cargo test -p mtg-compiler --lib parse_creature_other_than -- --nocapture
```

- [ ] **Step 3: Implement**

Parse: strip suffix ` other than <tip>`; parse tip as `enchanted creature` → filter with `status: ["enchanted"]`, types creature; wrap `ObjectRef::Filter { filter }`.

Emit: `… other than enchanted creature`.

Compile: when parsing GainControl (or similar) NP, strip ` until this Aura leaves the battlefield` (and similar) **before** `np::parse`, attach duration on the effect (`Duration` if already modeled; else keep duration English on the effect node — not on ObjectMatch).

- [ ] **Step 4: Run — PASS**

```bash
cargo test -p mtg-compiler --lib np:: -- --nocapture
cargo test -p mtg-compiler --lib -- effect_text -- --nocapture
```

- [ ] **Step 5: Commit (only if user asked)**

---

### Task 6: Anchor goldens, baseline, success criteria

**Files:**
- Rewrite:  
  `justice-vance-astrovik`, `wiccan-rising-magician`, `guerrilla-gorilla`, `rewrite-history`, `absorbing-man`, `taskmaster-mercenary-mimic`, `secret-invasion`
- Modify: `fixtures/corpora/baselines/msh.json`
- Modify: `docs/superpowers/specs/2026-08-15-objectmatch-waves3-4-design.md` (tick checkboxes)
- Modify: `docs/superpowers/specs/2026-08-15-object-match-cr-design.md` (note waves 3–4 done if criteria met)

- [ ] **Step 1: write-golden anchors**

```bash
cd packages/rs
foreach ($s in @(
  'justice-vance-astrovik','wiccan-rising-magician','guerrilla-gorilla',
  'rewrite-history','absorbing-man','taskmaster-mercenary-mimic','secret-invasion'
)) {
  cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden $s
}
```

Verify no `"text": "up to…"` / no outer filter `"text"` on those NPs (tip residual only allowed per spec for enchanted if status peel slipped — prefer none).

- [ ] **Step 2: Full verify**

```bash
cargo test -p mtg-compiler --tests
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- check-baseline msh
```

If baseline FAIL (live below pin), set `honestOk` / `goldenCount` to live counts in `fixtures/corpora/baselines/msh.json`.

- [ ] **Step 3: Round-trip spot-check anchors**

```bash
# for each anchor oracle.json path:
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- round-trip <oracle.json>
```

Expected: OK for all 7.

- [ ] **Step 4: Tick success criteria in the design spec**

Mark all `[ ]` under Success criteria as `[x]` when verified.

- [ ] **Step 5: Commit (only if user asked)**

```bash
git commit -m "feat(np): ObjectMatch waves 3–4 MSH anchors without filter.text"
```

---

## Spec coverage (self-review)

| Spec requirement | Task |
|------------------|------|
| `QuantitySpec` replaces string quantity | Task 1 |
| `NumPred` scaffold | Task 2 |
| `any_of` + parent selection | Tasks 2, 4 |
| `other_than` | Tasks 2, 5 |
| Justice / Wiccan nonland nontoken | Task 3 |
| Guerrilla distributed notTypes | Task 3 |
| Rewrite and/or cards | Task 3 |
| Absorbing Man uneven OR | Task 4 |
| Taskmaster zone OR | Task 4 |
| Secret Invasion duration on effect | Task 5 |
| Goldens + baseline pin | Task 6 |
| Out of scope names/pronouns/wave6 | Global Constraints |

## Placeholder / consistency scan

- No TBD steps; exact commands and shapes.
- `QuantitySpec` vs effect `Quantity` naming consistent.
- Serde field `anyOf` / `otherThan` / `notTypes` match camelCase used elsewhere.
