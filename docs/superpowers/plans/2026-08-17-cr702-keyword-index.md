# CR 702 keyword index + Sneak mana Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Expand `keywords-702.json` to the Scryfall keyword-ability index and parse/emit `Sneak {mana}` as `KeywordAbility` without stamping ability words or 701 actions.

**Architecture:** Membership is catalog lookup (`lexicon::is_keyword`). Spine stamp policy stays `is_non_ability_keyword` plus a bare-`sneak`/`ward` exception. Valued mana is a trailing `{…}+` suffix on a 702 name (`sneak_{1}{B}{B}`). Emit is title(base) + space + mana suffix. No IR shape or version change.

**Tech Stack:** Rust `mtg-compiler`, `catalogs/keywords-702.json`, Scryfall `GET /catalog/keyword-abilities` (checked-in JSON only).

**Spec:** [`docs/superpowers/specs/2026-08-17-cr702-keyword-index-design.md`](../specs/2026-08-17-cr702-keyword-index-design.md)

## Global Constraints

- Source: Scryfall **keyword-abilities** catalog only — not per-card `keywords[]`, not ability-words, not keyword-actions
- Upsert by slug; **keep** existing `cr` / `notes` on overlap
- `KeywordAbility { keyword: String }` unchanged; **no** `cost` field; **no** `irVersion` bump
- Sneak slug: `sneak_{1}{B}{B}` (printed mana, braces kept, oracle casing kept)
- Bare Scryfall `Sneak` / `Ward`: do **not** spine-stamp without printed cost
- `is_non_ability_keyword` policy unchanged (payment / additional / alt / 701 / equip / cycling / power_up / tokens)
- Do **not** parse ninjutsu/flashback/kicker mana lines this slice
- Do **not** require Elektra `closed_ok` (ETB `power 3 or less` stays open)
- Do **not** add ability words or 701 names (`intangibility`, `scry`, `connive`, …)
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Cargo: `--manifest-path packages/rs/Cargo.toml`

---

## File map

| File | Role |
|------|------|
| `catalogs/keywords-702.json` | Full 702 membership (~222) + preserved notes |
| `packages/rs/mtg-compiler/src/lexicon/keywords.rs` | `is_keyword` mana suffix; emit title + mana |
| `packages/rs/mtg-compiler/src/compile/patterns/mod.rs` | `normalize_keyword_part` trailing mana |
| `packages/rs/mtg-compiler/src/compile/spine.rs` | Bare `sneak` not stamped (like `ward`) |
| `packages/rs/mtg-compiler/tests_unit/compile/patterns/keyword_line_reminders.rs` | Sneak line + reminder |
| `packages/rs/mtg-compiler/tests_unit/compile/patterns/triggered_generic.rs` | Elektra sneak not Unknown |

---

### Task 1: Catalog membership + `is_keyword` / emit mana

**Files:**
- Modify: `catalogs/keywords-702.json`
- Modify: `packages/rs/mtg-compiler/src/lexicon/keywords.rs`
- Test: `keywords.rs` `mod tests` (already inline)

**Interfaces:**
- `is_keyword("sneak")` → true
- `is_keyword("sneak_{1}{B}{B}")` → true (base in catalog + mana suffix)
- `is_keyword("living_weapon")` → true
- `is_keyword("boast")` → true
- `is_keyword("intangibility")` → false
- `is_keyword("scry")` → false
- `emit_keyword_slug("sneak_{1}{B}{B}")` → `Some("Sneak {1}{B}{B}")`
- `emit_keyword_slug("ward_2")` unchanged `Ward {2}`

- [ ] **Step 1: Failing tests**

In `packages/rs/mtg-compiler/src/lexicon/keywords.rs` `mod tests`, add:

```rust
#[test]
fn cr702_index_and_sneak_mana() {
    assert!(is_keyword("sneak"));
    assert!(is_keyword("sneak_{1}{B}{B}"));
    assert!(is_keyword("living_weapon"));
    assert!(is_keyword("boast"));
    assert!(!is_keyword("intangibility"));
    assert!(!is_keyword("scry"));
    assert_eq!(
        emit_keyword_slug("sneak_{1}{B}{B}").as_deref(),
        Some("Sneak {1}{B}{B}")
    );
}
```

- [ ] **Step 2: Run test — expect FAIL** (`is_keyword("sneak")` false)

Run: `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml -- cr702_index_and_sneak_mana -- --nocapture`

- [ ] **Step 3: Merge catalog**

Fetch `https://api.scryfall.com/catalog/keyword-abilities`. For each name, slug = existing `normalize_slug` rules (lowercase, space/`-` → `_`). Upsert into `keywords` map; copy `cr`/`notes`/`crCategory` from the old row when the slug already exists. Keep `version` / `source` text updated to mention Scryfall keyword-abilities. Do not add names from ability-words or keyword-actions catalogs.

- [ ] **Step 4: Mana suffix + emit**

In `keywords.rs`:

```rust
fn is_mana_cost_suffix(s: &str) -> bool {
    let s = s.trim();
    if !s.starts_with('{') {
        return false;
    }
    let mut rest = s;
    while !rest.is_empty() {
        if !rest.starts_with('{') {
            return false;
        }
        let end = match rest.find('}') {
            Some(i) => i,
            None => return false,
        };
        rest = rest[end + 1..].trim_start();
    }
    true
}
```

Extend `is_keyword` after the digit-suffix branch: if `rsplit_once('_')` and `is_mana_cost_suffix(n)` and catalog contains `base`, return true.

Extend `emit_keyword_slug`: if suffix is mana, `format!("{} {}", keyword_title(base)?, suffix_preserving_case)`.

**Casing:** `emit_keyword_slug` currently lowercases the whole slug (`to_ascii_lowercase()`), which would emit `{b}` instead of `{B}`. Use the original slug for the mana suffix (only lowercase the base for catalog lookup). Digit `ward_2` path stays lowercased.

- [ ] **Step 5: Run test — expect PASS**, then `valued_and_plain` still green

- [ ] **Step 6: Commit**

```text
git add catalogs/keywords-702.json packages/rs/mtg-compiler/src/lexicon/keywords.rs
git commit -m "feat(lexicon): full CR 702 keyword index + Sneak mana emit"
```

---

### Task 2: Keyword-line parse `Sneak {mana}` + bare sneak not stamped

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/mod.rs` — `normalize_keyword_part`, `is_keyword_part`
- Modify: `packages/rs/mtg-compiler/src/compile/spine.rs` — `is_stamped_keyword` bare `sneak` like `ward`
- Test: `packages/rs/mtg-compiler/tests_unit/compile/patterns/keyword_line_reminders.rs`

**Interfaces:**
- `normalize_keyword_part("sneak {1}{B}{B}")` → `sneak_{1}{B}{B}` (mana casing from input)
- `try_match_paragraph` on Elektra sneak line → `KeywordAbility { keyword: "sneak_{1}{B}{B}" }`, not Unknown
- Spine does not emit a second bare `sneak` from `card.keywords`

- [ ] **Step 1: Failing test**

In `keyword_line_reminders.rs`, add (same `CardOracle` / `PatternCtx` pattern as prowess):

```rust
#[test]
fn keyword_line_sneak_mana_drops_reminder() {
    let card = CardOracle {
        oracle_key: "Elektra, Daughter of the Hand".into(),
        name: "Elektra, Daughter of the Hand".into(),
        mana_cost: Some("{2}{B}{B}".into()),
        cmc: Some(4.0),
        type_line: Some("Legendary Creature — Human Ninja Villain".into()),
        oracle_text: Some(
            "Sneak {1}{B}{B} (You may cast this spell for {1}{B}{B} if you also return an unblocked attacker you control to hand during the declare blockers step. She enters tapped and attacking.)"
                .into(),
        ),
        colors: Some(vec!["B".into()]),
        color_identity: vec!["B".into()],
        keywords: vec!["Sneak".into()],
        power: Some("3".into()),
        toughness: Some("3".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    };
    let para = card.oracle_text.as_deref().unwrap();
    let ctx = PatternCtx { card: &card };
    let (m, _) = try_match_paragraph(para, &ctx).unwrap();
    match &m.abilities[..] {
        [Ability::KeywordAbility { keyword }] => {
            assert_eq!(keyword, "sneak_{1}{B}{B}");
        }
        other => panic!("{other:?}"),
    }
}
```

- [ ] **Step 2: Run test — expect FAIL** (Unknown or no match)

Run: `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml -- keyword_line_sneak_mana_drops_reminder -- --nocapture`

- [ ] **Step 3: Normalize trailing mana**

In `normalize_keyword_part`, after the ward/cycling/crew numeric prefixes, if the part has a trailing mana run (`find('{')` … `is_mana_cost_suffix`) and `is_keyword(name_with_underscores)`, return `format!("{name}_{mana}")` using the **original** mana substring (not lowercased). Put `is_mana_cost_suffix` in `lexicon/keywords.rs` as `pub(crate)` (or duplicate a tiny helper in `patterns/mod.rs` — prefer one helper on the lexicon).

`is_keyword_part`: after building `norm`, return true if `crate::lexicon::is_keyword(&norm)` (in addition to existing prefix / evergreen / `card.keywords` checks).

- [ ] **Step 4: Bare sneak not stamped**

In `spine.rs` `is_stamped_keyword`, next to `if slug == "ward"`:

```rust
if slug == "ward" || slug == "sneak" {
    return false;
}
```

`looks_like_keyword_token`: after space→underscore, `is_keyword` already covers `sneak_{1}{B}{B}` once Task 1 lands. Optionally treat `starts_with("sneak {")` like ward.

- [ ] **Step 5: Run keyword-line tests + `keyword_line_drops_reminder` — expect PASS**

- [ ] **Step 6: Commit**

```text
git add packages/rs/mtg-compiler/src/compile/patterns/mod.rs packages/rs/mtg-compiler/src/compile/spine.rs packages/rs/mtg-compiler/tests_unit/compile/patterns/keyword_line_reminders.rs
git commit -m "feat(compile): parse Sneak mana keyword lines"
```

---

### Task 3: Elektra sneak not Unknown + lib green

**Files:**
- Test: `packages/rs/mtg-compiler/tests_unit/compile/patterns/triggered_generic.rs`

**Interfaces:**
- Compile Elektra oracle (full two paragraphs). Ability 0 is `KeywordAbility` sneak mana. Do **not** assert `closed_ok`.

- [ ] **Step 1: Failing test**

```rust
#[test]
fn elektra_sneak_is_keyword_ability() {
    let card = CardOracle {
        oracle_key: "Elektra, Daughter of the Hand".into(),
        name: "Elektra, Daughter of the Hand".into(),
        mana_cost: Some("{2}{B}{B}".into()),
        cmc: Some(4.0),
        type_line: Some("Legendary Creature — Human Ninja Villain".into()),
        oracle_text: Some(
            "Sneak {1}{B}{B} (You may cast this spell for {1}{B}{B} if you also return an unblocked attacker you control to hand during the declare blockers step. She enters tapped and attacking.)\nWhen Elektra enters, destroy target creature an opponent controls with power 3 or less."
                .into(),
        ),
        colors: Some(vec!["B".into()]),
        color_identity: vec!["B".into()],
        keywords: vec!["Sneak".into()],
        power: Some("3".into()),
        toughness: Some("3".into()),
        loyalty: None,
        defense: None,
        layout: "normal".into(),
        faces: None,
    };
    let compiled = crate::compile(&card).unwrap();
    let abs = compiled.graph.play_lines[0].ability_slice();
    match &abs[0] {
        Ability::KeywordAbility { keyword } => {
            assert_eq!(keyword, "sneak_{1}{B}{B}");
        }
        other => panic!("ability 0 {other:?}"),
    }
    assert!(
        !abs.iter().any(|a| matches!(a, Ability::Unknown)),
        "no Unknown abilities: {abs:?}"
    );
}
```

If the ETB still becomes `Unknown`, drop the `any Unknown` assertion and only check ability 0 (spec allows ETB untyped). Prefer keeping “ability 0 is sneak” as the gate.

- [ ] **Step 2: Run — expect PASS if Task 2 done; if FAIL, fix compile path not the test**

- [ ] **Step 3: Full lib**

Run: `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml`

Expected: all pass. If a golden now stamps a new keyword it should not, revert stamp policy — do not “fix” by weakening `is_non_ability_keyword`.

- [ ] **Step 4: Commit**

```text
git add packages/rs/mtg-compiler/tests_unit/compile/patterns/triggered_generic.rs
git commit -m "test(compile): Elektra Sneak is KeywordAbility"
```

---

## Spec coverage

| Spec item | Task |
|-----------|------|
| Full Scryfall keyword-abilities index | 1 |
| Preserve notes on overlap | 1 |
| `is_keyword` true/false samples | 1 |
| Sneak slug + emit | 1–2 |
| Membership ≠ stamp; bare sneak like ward | 2 |
| Keyword line + reminder | 2 |
| Elektra sneak not Unknown; closedOk not required | 3 |
| No IR bump / no cost field | all |
| No ability words / 701 | 1 (catalog source) + 3 (lib) |
