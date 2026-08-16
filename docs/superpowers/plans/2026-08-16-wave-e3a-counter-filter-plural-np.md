# Wave E3a — Counter-on-filter + Plural NP Heads Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Type NP `with … counters on them/it` as `MatchContext.hasCounter`, gate keyword `with` through CR 702 `is_keyword`, fix plural card-type heads, clean Training Regimen, bump IR to `0.10.0`.

**Architecture:** Replace the blind NP `with` → `keywords` smuggle. Counter tails become `CounterMatch` on `MatchContext`; keyword tails require every conjunct in `lexicon::is_keyword`; unknown tails fail the whole NP. Plural heads pass the proper-name guard via singularize-before-`is_card_type`. Promote MSH and bump all fixtures.

**Tech Stack:** Rust `mtg-compiler`, serde JSON goldens, MSH `promote-set` / `check-baseline`.

**Specs:**
- [`docs/superpowers/specs/2026-08-16-wave-e3a-counter-filter-plural-np-design.md`](../specs/2026-08-16-wave-e3a-counter-filter-plural-np-design.md)
- [`docs/superpowers/specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md`](../specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md) — Wave E3a

## Global Constraints

- Counter predicate lives on **`MatchContext`**, not `Characteristics`
- Do **not** overload `Condition::HasCounter` for NP filters
- Unknown / mixed `with` tails → **fail NP** (`None`); no partial head accept; no smuggle
- Keyword membership: **`crate::lexicon::is_keyword` only** — no ad hoc keyword whitelist growth
- Do **not** grow the subtype/exception head whitelist for P2; fix via singularize
- Do **not** do P3, H3/H4, F/M2–M3 registries, or 0.11 catalog peels
- Honesty over closedOk; band **115–125**; reopen dirty pseudo-keyword closes if needed
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Release build before `promote-set`
- After promote: bump **every** fixture `irVersion` to `0.10.0`
- IR bump **0.10.0** at end (Task 3)

---

## File map

| File | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/filter.rs` | Add `CounterMatch`; `MatchContext.has_counter`; update `is_empty` |
| `packages/rs/mtg-compiler/src/np/parse.rs` | Counter `with` parse; 702 keyword gate; plural proper-name guard |
| `packages/rs/mtg-compiler/src/np/emit.rs` | Emit `hasCounter` → `with … counters on them/it` |
| `packages/rs/mtg-compiler/src/ir/game_line.rs` | `IR_VERSION = "0.10.0"` (Task 3) |
| `schema/game-line.schema.json` | `0.10.0` (Task 3) |
| `packages/rs/mtg-compiler/tests_unit/compile/patterns/static_generic.rs` | Training Regimen–shaped grant (optional if NP+effect_text covered) |
| `fixtures/cards/sets/msh/training-regimen/game-line.json` | Clean `hasCounter` golden |
| `fixtures/cards/**/game-line.json` | Promote + full version bump |
| Design + roadmap | Status / E3a shipped notes |

---

### Task 1: P1 — `CounterMatch` IR + strict `with` NP parse/emit

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs` — `CounterMatch`, `MatchContext.has_counter`, `is_empty`
- Modify: `packages/rs/mtg-compiler/src/np/parse.rs` — replace blind keyword smuggle (~lines 329–344)
- Modify: `packages/rs/mtg-compiler/src/np/emit.rs` — emit `has_counter` after controller phrase (both emit paths that already emit keywords)
- Tests: inline `#[cfg(test)]` modules in `parse.rs` / `emit.rs` (same pattern as E2 opponents tests)

**Interfaces:**
- Produces:
  ```rust
  #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
  #[serde(rename_all = "camelCase")]
  pub struct CounterMatch {
      pub counter: String,
      pub at_least: i64,
  }

  // on MatchContext:
  pub has_counter: Option<CounterMatch>, // serde skip if None
  ```
- Parse: `"creatures you control with +1/+1 counters on them"` → types creature, controller You, barePlural, `has_counter: Some(CounterMatch { counter: "+1/+1", at_least: 1 })`, **empty** keywords
- Parse: `"creatures with flying"` → keywords `["flying"]`, no has_counter
- Parse: `"creatures with foo"` → `None`
- Parse: `"creatures with flying and +1/+1 counters on them"` → `None` (mixed)
- Emit plural: `"creatures you control with +1/+1 counters on them"`
- Emit singular filter: `"a creature with a +1/+1 counter on it"` (or whatever article/head the existing emitter produces + counter clause)

- [ ] **Step 1: Failing tests**

In `np/parse.rs` `mod tests`:

```rust
#[test]
fn parse_creatures_you_control_with_plus_one_counters() {
    let f = parse("creatures you control with +1/+1 counters on them").expect("parse");
    assert_eq!(f.characteristics.types, vec!["creature"]);
    assert_eq!(f.context.controller, Some(ControllerRef::You));
    assert!(f.context.bare_plural);
    assert!(f.characteristics.keywords.is_empty());
    assert_eq!(
        f.context.has_counter,
        Some(CounterMatch {
            counter: "+1/+1".into(),
            at_least: 1,
        })
    );
}

#[test]
fn parse_creature_with_a_plus_one_counter_on_it() {
    let f = parse("a creature with a +1/+1 counter on it").expect("parse");
    assert_eq!(f.characteristics.types, vec!["creature"]);
    assert!(f.characteristics.keywords.is_empty());
    assert_eq!(
        f.context.has_counter.as_ref().map(|c| c.counter.as_str()),
        Some("+1/+1")
    );
}

#[test]
fn parse_creatures_with_flying_stays_keyword() {
    let f = parse("creatures with flying").expect("parse");
    assert_eq!(f.characteristics.keywords, vec!["flying"]);
    assert!(f.context.has_counter.is_none());
}

#[test]
fn parse_creatures_with_unknown_tail_fails() {
    assert!(parse("creatures with foo").is_none());
}

#[test]
fn parse_mixed_keyword_and_counter_with_fails() {
    assert!(parse("creatures with flying and +1/+1 counters on them").is_none());
}

#[test]
fn parse_rejects_pseudo_keyword_smuggle_shape() {
    // If someone feeds the old smuggle as a bare with-tail, must not land in keywords.
    assert!(parse("creatures with +1/+1_counters_on_them").is_none());
}
```

In `np/emit.rs` tests:

```rust
#[test]
fn emit_creatures_you_control_with_plus_one_counters() {
    let f = ObjectFilter {
        characteristics: Characteristics {
            types: vec!["creature".into()],
            ..Default::default()
        },
        context: MatchContext {
            controller: Some(ControllerRef::You),
            bare_plural: true,
            has_counter: Some(CounterMatch {
                counter: "+1/+1".into(),
                at_least: 1,
            }),
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(
        emit(&f, VerbNumber::Plural),
        Some("creatures you control with +1/+1 counters on them".into())
    );
}

#[test]
fn emit_creatures_with_flying_unchanged() {
    let f = ObjectFilter {
        characteristics: Characteristics {
            types: vec!["creature".into()],
            keywords: vec!["flying".into()],
            ..Default::default()
        },
        context: MatchContext {
            bare_plural: true,
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(
        emit(&f, VerbNumber::Plural),
        Some("creatures with flying".into())
    );
}
```

- [ ] **Step 2: Run — expect FAIL**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml parse_creatures_you_control_with_plus_one_counters parse_creatures_with_unknown_tail_fails emit_creatures_you_control_with_plus_one_counters -- --nocapture
```

Expected: FAIL (missing `has_counter` / still smuggling or not failing unknown).

- [ ] **Step 3: Implement IR**

In `filter.rs`, add after `MatchContext` fields (camelCase serde):

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CounterMatch {
    pub counter: String,
    pub at_least: i64,
}

// inside MatchContext:
#[serde(default, skip_serializing_if = "Option::is_none")]
pub has_counter: Option<CounterMatch>,
```

Update `MatchContext::is_empty` to include `self.has_counter.is_none()` (non-empty when `Some`).

Re-export if other modules construct `MatchContext { ..Default::default() }` — `Default` must leave `has_counter: None`.

- [ ] **Step 4: Implement NP parse `with`**

Replace the block that does `rsplit_once(" with ")` + unconditional keyword smuggle with:

```rust
if let Some((head, withs)) = s.rsplit_once(" with ") {
    if let Some(cm) = parse_counter_with_tail(withs) {
        f.context.has_counter = Some(cm);
        s = head.trim();
        // trim orig `o` the same way as today (rsplit on lowercase " with ")
        if let Some((oh, _)) = o.to_ascii_lowercase().rsplit_once(" with ") {
            let end = oh.len().min(o.len());
            o = o[..end].trim();
        }
    } else if let Some(kws) = parse_keyword_with_tail(withs) {
        f.characteristics.keywords = kws;
        s = head.trim();
        if let Some((oh, _)) = o.to_ascii_lowercase().rsplit_once(" with ") {
            let end = oh.len().min(o.len());
            o = o[..end].trim();
        }
    } else {
        return None;
    }
}
```

Helpers in `parse.rs`:

```rust
fn parse_counter_with_tail(withs: &str) -> Option<CounterMatch> {
    // withs already excludes the leading "with "
    // Accept:
    //   "+1/+1 counters on them"
    //   "+1/+1 counters on it"
    //   "a +1/+1 counter on it"
    //   "a finality counter on it"  (name-generic; cheap)
    let w = withs.trim();
    let w = w.strip_prefix("a ").unwrap_or(w);
    let (name, rest) = if let Some(r) = w.rsplit_once(" counters on ") {
        r
    } else if let Some(r) = w.rsplit_once(" counter on ") {
        r
    } else {
        return None;
    };
    let name = name.trim();
    if name.is_empty() || name.contains(" and ") {
        return None;
    }
    let pron = rest.trim();
    if pron != "them" && pron != "it" {
        return None;
    }
    Some(CounterMatch {
        counter: name.to_string(),
        at_least: 1,
    })
}

fn parse_keyword_with_tail(withs: &str) -> Option<Vec<String>> {
    if withs.contains(',') {
        return None;
    }
    let kws: Vec<String> = withs
        .split(" and ")
        .map(|k| k.trim().replace(' ', "_"))
        .filter(|k| !k.is_empty())
        .collect();
    if kws.is_empty() || kws.len() > 4 {
        return None;
    }
    if kws.iter().any(|k| !crate::lexicon::is_keyword(k)) {
        return None;
    }
    Some(kws)
}
```

- [ ] **Step 5: Implement NP emit**

Where keywords are emitted today (after controller phrase), also emit counter:

```rust
if let Some(cm) = &filter.context.has_counter {
    let plural = filter.context.bare_plural || matches!(number, VerbNumber::Plural);
    let clause = if plural {
        format!("with {} counters on them", cm.counter)
    } else {
        format!("with a {} counter on it", cm.counter)
    };
    parts.push(clause);
}
if !filter.characteristics.keywords.is_empty() {
    // existing join_with_list path
}
```

Apply in **both** emit branches that currently push `with {keywords}` (the early-return path and the main path). E3a forbids mixed IR; if both somehow set, emitting both is acceptable but do not invent mixed parse.

- [ ] **Step 6: PASS Task 1 tests + lib compile**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml parse_creatures_you_control_with_plus_one_counters parse_creature_with_a_plus_one_counter_on_it parse_creatures_with_flying_stays_keyword parse_creatures_with_unknown_tail_fails parse_mixed_keyword_and_counter_with_fails parse_rejects_pseudo_keyword_smuggle_shape emit_creatures_you_control_with_plus_one_counters emit_creatures_with_flying_unchanged -- --nocapture
```

Expected: PASS. Full lib may fail golden harness / Training Regimen until Task 3 — OK if unit NP tests green.

- [ ] **Step 7: Commit**

```powershell
git add packages/rs/mtg-compiler/src/ir/filter.rs packages/rs/mtg-compiler/src/np/parse.rs packages/rs/mtg-compiler/src/np/emit.rs
git commit -m "feat(ir): MatchContext.hasCounter + strict NP with tails"
```

---

### Task 2: P2 — plural card-type heads (proper-name guard)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/np/parse.rs` — proper-name rejection block (~547–568) and optionally `was_plural`
- Test: same `parse.rs` tests module

**Interfaces:**
- Consumes: existing `normalize_head` / `is_card_type`
- Produces: sentence-initial `Artifacts you control` / `Enchantments you control` / `Creatures you control` parse as typed filters (not `None`)
- Does **not** add whitelist words; uses singularize helper

**Root cause:** After controller strip, head is a single token. Capitalized plurals (`Artifacts`) hit:

```rust
if !targeted && o.starts_uppercase && !whitelist && !is_card_type(s) { return None; }
```

`is_card_type("artifacts")` is false, and only `"creatures"` among card-type plurals is whitelisted.

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn parse_artifacts_you_control_sentence_initial() {
    let f = parse("Artifacts you control").expect("parse");
    assert_eq!(f.characteristics.types, vec!["artifact"]);
    assert_eq!(f.context.controller, Some(ControllerRef::You));
    assert!(f.context.bare_plural);
}

#[test]
fn parse_enchantments_you_control_sentence_initial() {
    let f = parse("Enchantments you control").expect("parse");
    assert_eq!(f.characteristics.types, vec!["enchantment"]);
    assert!(f.context.bare_plural);
}

#[test]
fn parse_creatures_you_control_still_works() {
    let f = parse("Creatures you control").expect("parse");
    assert_eq!(f.characteristics.types, vec!["creature"]);
    assert!(f.context.bare_plural);
}

#[test]
fn parse_proper_name_still_rejected() {
    assert!(parse("Killmonger").is_none());
}
```

- [ ] **Step 2: Run — expect FAIL on Artifacts/Enchantments**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml parse_artifacts_you_control_sentence_initial parse_enchantments_you_control_sentence_initial parse_proper_name_still_rejected -- --nocapture
```

- [ ] **Step 3: Implement**

Add helper:

```rust
fn singular_card_type_head(lower: &str) -> Option<&'static str> {
    match lower {
        "creature" | "creatures" => Some("creature"),
        "artifact" | "artifacts" => Some("artifact"),
        "enchantment" | "enchantments" => Some("enchantment"),
        "land" | "lands" => Some("land"),
        "permanent" | "permanents" => Some("permanent"),
        "vehicle" | "vehicles" => Some("vehicle"),
        "planeswalker" | "planeswalkers" => Some("planeswalker"),
        "battle" | "battles" => Some("battle"),
        "instant" | "instants" => Some("instant"),
        "sorcery" | "sorceries" => Some("sorcery"),
        other if is_card_type(other) => Some(match other {
            "creature" => "creature",
            "artifact" => "artifact",
            "enchantment" => "enchantment",
            "land" => "land",
            "planeswalker" => "planeswalker",
            "battle" => "battle",
            "permanent" => "permanent",
            "vehicle" => "vehicle",
            "instant" => "instant",
            "sorcery" => "sorcery",
            _ => return None,
        }),
        _ => None,
    }
}
```

(Simpler acceptable form: map plurals in a small table, then `is_card_type` on the singular.)

Change the proper-name guard to treat plural/singular card-type heads as allowed:

```rust
if !targeted
    && o.chars().next().is_some_and(|c| c.is_uppercase())
    && singular_card_type_head(s).is_none()
    && !matches!(
        s,
        "hero" | "heroes" | "villain" | "villains" | "merfolk"
            | "soldier" | "soldiers" | "alien" | "aliens"
            | "robot" | "robots" | "gamma"
    )
{
    return None;
}
```

Remove `"creatures"` from that subtype whitelist if it is only there for P2 — card types now go through `singular_card_type_head`. Keep Hero/Villain/… exceptions.

Drive `was_plural` from the same table (plural form of a card type or known subtype plural), not only the hardcoded list — at minimum ensure `artifacts`/`enchantments`/`lands`/`vehicles` set `bare_plural` (already mostly present).

Do **not** expand `static_generic::looks_static` prefixes in this task unless a test requires it; P2 acceptance is NP.

- [ ] **Step 4: PASS**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml parse_artifacts_you_control_sentence_initial parse_enchantments_you_control_sentence_initial parse_creatures_you_control_still_works parse_proper_name_still_rejected -- --nocapture
```

- [ ] **Step 5: Commit**

```powershell
git add packages/rs/mtg-compiler/src/np/parse.rs
git commit -m "fix(np): singularize plural card-type heads before proper-name guard"
```

---

### Task 3: IR 0.10.0 + Training Regimen clean close + promote + docs

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/game_line.rs` — `IR_VERSION = "0.10.0"`
- Modify: `schema/game-line.schema.json` — version `0.10.0`
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/patterns/static_generic.rs` — add grant test (or `tests_unit/compile/effect_text.rs` if that is where `try_have_keyword` is covered)
- Fixtures via promote + mechanical bump of leftovers
- Modify: `docs/superpowers/specs/2026-08-16-wave-e3a-counter-filter-plural-np-design.md` — Status → Shipped
- Modify: roadmap — E3a shipped; Training Regimen dirty note cleared; next = 0.11 growth

**Interfaces:**
- Consumes: Task 1 NP + Task 2 heads
- Training Regimen static subject compiles to `GrantKeyword { keyword: "trample", to: Filter { has_counter +1/+1, … } }` with **no** `+1/+1_counters_on_them` in keywords

- [ ] **Step 1: Failing / characterizing compile test**

```rust
#[test]
fn training_regimen_static_uses_has_counter_not_pseudo_keyword() {
    let card = /* minimal CardOracle or PatternCtx helper used in static_generic tests */;
    let text = "Creatures you control with +1/+1 counters on them have trample.";
    let m = static_generic::try_parse(text, text, &pctx).expect("static");
    match &m.abilities[0] {
        Ability::StaticAbility { effects, .. } => match &effects[0] {
            Effect::GrantKeyword {
                keyword,
                to: EffectTo::Filter { filter },
            } => {
                assert_eq!(keyword, "trample");
                assert!(filter.characteristics.keywords.is_empty());
                assert_eq!(
                    filter.context.has_counter,
                    Some(CounterMatch {
                        counter: "+1/+1".into(),
                        at_least: 1,
                    })
                );
            }
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}
```

(Adapt to the real `static_generic` test helpers / `parse_effect_text` entry point already used in that file.)

- [ ] **Step 2: Run test — should PASS if Tasks 1–2 done** (if FAIL, fix NP/effect path before bumping version)

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml training_regimen_static_uses_has_counter_not_pseudo_keyword -- --nocapture
```

- [ ] **Step 3: Bump `IR_VERSION` + schema to `0.10.0`**

- [ ] **Step 4: Full lib**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
```

Expected: green after promote, or golden failures only on version/shape until Step 5.

- [ ] **Step 5: Release + promote + baseline**

```powershell
cargo build -p mtg-compiler-cli --release --bin mtg-compiler --manifest-path packages/rs/Cargo.toml
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- promote-set msh
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
```

If closedOk rises, update `fixtures/corpora/baselines/msh.json` pin as the CLI requires. If it drops due to intentional reopen of dirty smuggles, document in the commit message / roadmap and lower the pin only with an explicit honesty note (do not reintroduce pseudo-keywords).

Mechanically bump any remaining fixture `irVersion` still on `0.9.1` to `0.10.0` (same approach as E2 Task 3).

Verify Training Regimen golden:

- `characteristics.keywords` must **not** contain `+1/+1_counters_on_them`
- `context.hasCounter.counter == "+1/+1"`

- [ ] **Step 6: Docs**

- E3a design: **Status: Shipped**
- Roadmap: mark E3a → 0.10.0 ✅; clear “Known-dirty close (Training Regimen)” as resolved by typed `hasCounter`; point next work to **0.11.0 E3 growth**
- Optional short report pointer under `docs/superpowers/reports/` if a new corpus snapshot is generated (gitignored reports OK; pointer doc only if useful)

- [ ] **Step 7: Final verify + commit**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
git add -A
git commit -m "feat(ir): bump to 0.10.0 — E3a counter filter + plural NP"
```

Do not stage unrelated untracked docs (`trigger-shell`, `objectref`, `grammatical-gender`) unless they are part of this wave.

---

## Spec coverage (self-review)

| Spec requirement | Task |
|------------------|------|
| `MatchContext.hasCounter` / `CounterMatch` | 1 |
| Parse counter-on-them/it | 1 |
| 702-only keyword `with`; unknown fails | 1 |
| Mixed tails fail | 1 |
| Emit counter / keyword English | 1 |
| Plural card-type heads / no whitelist growth | 2 |
| Training Regimen clean | 3 |
| IR 0.10.0 + promote + baseline | 3 |
| Honesty over closedOk | Global + 3 |
| Non-goals (P3, F registries, 0.11 peels) | Global Constraints |

No TBD placeholders. Types named consistently (`CounterMatch`, `has_counter` / serde `hasCounter`).
