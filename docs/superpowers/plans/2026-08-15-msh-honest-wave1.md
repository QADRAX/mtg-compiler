# MSH Honest Wave 1 (Emitter-First) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Raise MSH `honestOk` by shipping ability-word `name` tags, KeywordAbility emitters, mana/simple-effect emitters, expanded create wording, and 702 catalog/spine fixes—then promote and ratchet the baseline.

**Architecture:** Extend typed IR with optional `name` on abilities/modes; preserve ability words at compile; emit oracle from `wording.rs` so `strip_recoverable_text` still round-trips. Spine stamps only real 702 keywords as `KeywordAbility`. Ops loop: corpus → `promote-set msh` → baseline ratchet.

**Tech Stack:** Rust (`mtg-compiler`, `mtg-compiler-cli`), JSON catalogs under `catalogs/`, fixtures under `fixtures/`, Node corpus `packages/js/mtg-scryfall/scripts/corpus.mjs`.

## Global Constraints

- Follow [docs/superpowers/specs/2026-08-15-msh-honest-wave1-design.md](../specs/2026-08-15-msh-honest-wave1-design.md).
- Never promote on `roundTripOk` alone; never re-enable `write-golden --all`.
- Do not commit unless the user explicitly asks (ignore per-task commit steps otherwise).
- Emitter-first: no mass `clause` / `opaque_effect` typing in this plan.
- Ability words are `name` metadata, never `KeywordAbility` / Marvel keyword allowlist.
- Alien Invasion golden must stay honest green.

## File map

| Path | Role |
|---|---|
| `packages/rs/mtg-compiler/src/ir/ability.rs` | Add `name` to triggered/activated/static + `Mode` |
| `packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs` | Preserve ability-word → `name` |
| `packages/rs/mtg-compiler/src/compile/patterns/landfall.rs` | Same preserve helper if it strips words |
| `packages/rs/mtg-compiler/src/compile/patterns/modal_teamwork.rs` | `Mode.name` from `Name —` bullets |
| `packages/rs/mtg-compiler/src/compile/spine.rs` | Stamp only 702 (+ valued) keywords |
| `packages/rs/mtg-compiler/src/compile/keywords_702.rs` | Catalog lookup (unchanged API) |
| `catalogs/keywords-702.json` | Add prowess, ward, double_strike, … |
| `catalogs/predefined-tokens.json` | Add Food |
| `packages/rs/mtg-compiler/src/decompile/wording.rs` | All new emitters + `name` prefix |
| `packages/rs/mtg-compiler/src/decompile/mod.rs` | Stop skipping `KeywordAbility` when wording can emit |
| `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs` | Emitter unit tests |
| `packages/rs/mtg-compiler/tests_unit/compile/patterns/triggered_generic.rs` | `name` preserve tests |
| `packages/rs/mtg-compiler/tests_unit/compile/spine.rs` or new | Ability-word not stamped |
| `fixtures/corpora/baselines/msh.json` | Ratchet after promote |

Shared helper (prefer one place):

```rust
/// Returns `(ability_word_name, body)` when `Title — rest` looks like an ability word.
pub fn split_ability_word(s: &str) -> (Option<String>, &str);
```

Put in `packages/rs/mtg-compiler/src/compile/ability_word.rs` (new) and use from triggered_generic + modal_teamwork + landfall.

---

### Task 1: IR `name` on abilities and modes

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/ability.rs`
- Modify: every `Ability::TriggeredAbility { … }` / `ActivatedAbility { … }` / `StaticAbility { … }` / `Mode { … }` construction site that no longer matches (compiler will list them)
- Test: `packages/rs/mtg-compiler/tests_unit/ir/ability_name.rs` (wire with `#[cfg(test)] #[path = …]` from `ability.rs` or existing ir test module)

**Interfaces:**
- Produces: on `TriggeredAbility`, `ActivatedAbility`, `StaticAbility`:

```rust
#[serde(default, skip_serializing_if = "Option::is_none")]
name: Option<String>,
```

- Produces: on `Mode`:

```rust
#[serde(default, skip_serializing_if = "Option::is_none")]
pub name: Option<String>,
```

- Updates: `Ability::triggered` sets `name: None`; `Mode::with_effects` sets `name: None`; add `Mode::named(name, effects)`.

- [ ] **Step 1: Failing test** — serde round-trip JSON with `"name": "Avian Telepathy"` on a triggered ability deserializes and re-serializes with `name` present.

```rust
#[test]
fn triggered_ability_name_round_trips_json() {
    let a = Ability::TriggeredAbility {
        name: Some("Avian Telepathy".into()),
        when: Some(TriggerEvent::named("etb")),
        condition: None,
        restrictions: vec![],
        effects: vec![Effect::DrawCards { amount: 1 }],
        modal: None,
        limits: None,
        oracle_paragraph: None,
    };
    let v = serde_json::to_value(&a).unwrap();
    assert_eq!(v["name"], "Avian Telepathy");
    let back: Ability = serde_json::from_value(v).unwrap();
    match back {
        Ability::TriggeredAbility { name, .. } => assert_eq!(name.as_deref(), Some("Avian Telepathy")),
        _ => panic!(),
    }
}
```

- [ ] **Step 2: Run test — expect FAIL** (field missing)

Run: `cargo test -p mtg-compiler triggered_ability_name_round_trips_json -- --nocapture`  
Expected: compile error or assertion fail until field exists.

- [ ] **Step 3: Add fields + fix all struct literals**

```rust
// TriggeredAbility / ActivatedAbility / StaticAbility each get:
name: Option<String>,  // with serde default + skip_serializing_if

// Mode:
pub struct Mode {
    pub kind: ModeKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub effects: Vec<Effect>,
}
```

Fix `Ability::triggered`, `Mode::with_effects`, and every pattern match that constructs these variants (`name: None` unless preserving).

- [ ] **Step 4: Run test — PASS**

Run: `cargo test -p mtg-compiler triggered_ability_name_round_trips_json`  
Expected: PASS. Also `cargo test -p mtg-compiler` must compile (fix all construction sites).

- [ ] **Step 5: Commit** (only if user asked)

```bash
git add packages/rs/mtg-compiler/src/ir/ability.rs packages/rs/mtg-compiler/tests_unit/ir/ability_name.rs
git commit -m "Add optional ability/mode name for set ability words"
```

---

### Task 2: Preserve ability-word `name` at compile

**Files:**
- Create: `packages/rs/mtg-compiler/src/compile/ability_word.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/mod.rs` (`mod ability_word;`)
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/triggered_generic.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/modal_teamwork.rs` (`strip_mode_name` → keep name)
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/landfall.rs` if it strips ability words
- Test: `packages/rs/mtg-compiler/tests_unit/compile/ability_word.rs`
- Test: extend `tests_unit/compile/patterns/triggered_generic.rs`

**Interfaces:**
- Produces:

```rust
pub fn split_ability_word(s: &str) -> (Option<String>, &str);
```

Same heuristics as today’s `strip_ability_word` (em dash, no `:`, len ≤ 48, not roman/∞, not `choose …`), but **returns** the left side.

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn split_avian_telepathy() {
    let (n, body) = split_ability_word(
        "Avian Telepathy — When Falcon enters, draw a card.",
    );
    assert_eq!(n.as_deref(), Some("Avian Telepathy"));
    assert!(body.starts_with("When Falcon"));
}

#[test]
fn triggered_generic_sets_name() {
    let card = /* minimal CardOracle permanent */;
    let ctx = PatternCtx { card: &card, /* … */ };
    let m = try_parse(
        "Avian Telepathy — When Falcon enters, draw a card.",
        "Avian Telepathy — When Falcon enters, draw a card.",
        &ctx,
    )
    .unwrap();
    match &m.abilities[0] {
        Ability::TriggeredAbility { name, .. } => {
            assert_eq!(name.as_deref(), Some("Avian Telepathy"));
        }
        _ => panic!(),
    }
}
```

- [ ] **Step 2: Implement `split_ability_word` + wire parsers**

```rust
// triggered_generic.rs
let (ability_name, body_src) = split_ability_word(stripped);
let body = body_src; // then once-per-turn strip on body
// …
Ability::TriggeredAbility {
    name: ability_name,
    when: Some(when),
    // …
}

// modal_teamwork.rs — replace strip_mode_name:
fn parse_mode_bullet(text: &str) -> Mode {
    let (name, body) = split_mode_ability_word(text); // same em-dash rules, len ≤ 32
    let mut mode = Mode::with_effects(parse_effect_text(body));
    mode.name = name;
    mode
}
```

- [ ] **Step 3: Run tests — PASS**

Run: `cargo test -p mtg-compiler ability_word triggered_generic -- --nocapture`  
Expected: PASS.

- [ ] **Step 4: Commit** (only if user asked)

---

### Task 3: Spine stamps only 702 keywords

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/spine.rs` (`keyword_abilities`)
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/mod.rs` if keyword-only line logic must stay consistent
- Test: `packages/rs/mtg-compiler/tests_unit/compile/spine_keywords.rs`

**Interfaces:**
- Consumes: `keywords_702::is_keyword`
- Changes: `keyword_abilities` only emits `Ability::keyword(slug)` when `is_keyword(slug)` or valued form (`ward_2`, `crew_1`) matches existing `fixture_status::known_keyword` rules.
- Also keep excluding payment/keyword-actions already listed (scry, surveil, landfall, …). Prefer: **allowlist via 702 catalog** instead of growing the deny list for Marvel ability words.

```rust
pub fn keyword_abilities(card: &CardOracle) -> Vec<Ability> {
    card.keywords
        .iter()
        .filter_map(|kw| {
            let slug = kw.to_ascii_lowercase().replace(' ', "_").replace('-', "_");
            if is_stamped_keyword(&slug) {
                Some(Ability::keyword(slug))
            } else {
                None // ability words / keyword actions / token names stay out of KeywordAbility
            }
        })
        .collect()
}

fn is_stamped_keyword(slug: &str) -> bool {
    use crate::compile::keywords_702;
    if keywords_702::is_keyword(slug) {
        return true;
    }
    // valued: ward_2, crew_1, …
    if let Some((base, n)) = slug.rsplit_once('_') {
        return !n.is_empty()
            && n.chars().all(|c| c.is_ascii_digit())
            && keywords_702::is_keyword(base);
    }
    false
}
```

- [ ] **Step 1: Failing test** — card with `keywords: ["Flying", "Avian Telepathy"]` → only `flying` KeywordAbility.

- [ ] **Step 2: Implement filter**

- [ ] **Step 3: Run** `cargo test -p mtg-compiler spine_keywords` — PASS  
Also compile Falcon from cache mentally: leftover `unknown_keyword:avian_telepathy` must disappear once name is on the trigger and keyword is not stamped.

- [ ] **Step 4: Commit** (only if user asked)

---

### Task 4: Emit `KeywordAbility` (and keep KeywordLine)

**Files:**
- Modify: `packages/rs/mtg-compiler/src/decompile/wording.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/mod.rs` (`emit_oracle_text` — do not skip KeywordAbility; coalesce consecutive keywords into one paragraph)
- Test: `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs`

**Why:** `strip_recoverable_text` **removes** `KeywordLine`. After strip, only `KeywordAbility` remains; today `emit_oracle_text` skips those nodes → honest fails for keyword permanents.

**Interfaces:**
- Produces: `fn emit_keyword_slug(slug: &str) -> Option<String>`  
  - `flying` → `Flying`  
  - `first_strike` → `First strike`  
  - `double_strike` → `Double strike`  
  - `ward_2` → `Ward {2}`  
  - `crew_3` → `Crew 3`
- Produces: in `emit_oracle_text`, coalesce adjacent `KeywordAbility` into one line joined by `", "` with oracle casing: first keyword title-case, later keywords lowercase unless proper multiword needs care—match existing KeywordLine text from MSH (`Flying, vigilance`).

```rust
// Preferred coalesce in emit_oracle_text:
// Walking abilities, gather run of KeywordAbility, emit join:
// parts[0] = emit_keyword_slug (as-is title)
// parts[1..] = lowercase_first(emit_keyword_slug(...))
// "Flying, vigilance"
```

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn emits_flying_keyword_ability() {
    let a = Ability::keyword("flying");
    let ctx = EmitCtx::default();
    assert_eq!(emit_ability(&a, &ctx).as_deref(), Some("Flying"));
}

#[test]
fn coalesce_flying_vigilance_line() {
    let abs = vec![Ability::keyword("flying"), Ability::keyword("vigilance")];
    let types = vec!["creature".into()];
    let ctx = EmitCtx { source_types: &types };
    // call the same join used by decompile — either pub(crate) emit_oracle_text or a new wording::emit_abilities
    let text = wording::emit_ability_list(&abs, &ctx).unwrap();
    assert_eq!(text, "Flying, vigilance");
}
```

- [ ] **Step 2: Implement emitters + change `emit_oracle_text` to use them**

Remove the early `continue` that skips all `KeywordAbility`, or replace with coalesce helper.

- [ ] **Step 3: Run** `cargo test -p mtg-compiler wording` — PASS  
`cargo test -p mtg-compiler honest` — Alien Invasion still OK.

- [ ] **Step 4: Commit** (only if user asked)

---

### Task 5: Emit mana activated + simple effects + ETB/`name` prefix

**Files:**
- Modify: `packages/rs/mtg-compiler/src/decompile/wording.rs`
- Test: `packages/rs/mtg-compiler/tests_unit/decompile/wording.rs`

**Interfaces:**
- `emit_ability` handles:

```rust
Ability::ActivatedAbility {
    name,
    costs: Some(costs),
    effects: Some(fx),
    modal: None,
    limits: None | Some(empty-ish),
    ..
} => {
    let body = emit_effects_sentence(fx, ctx)?; // AddMana, DrawCards, …
    let prefix = costs.to_oracle_prefix(); // already exists on ActivationCosts
    let s = format!("{prefix}{body}");
    Some(with_ability_name(name, s))
}

Ability::TriggeredAbility { name, when: Some(when), effects, condition: None, restrictions, modal: None, .. }
  if restrictions empty or only OncePerTurn (emit suffix if needed)
=> prefix name + emit_trigger_event + effects

Ability::SpellAbility { … } => existing + name if ever set
```

- Extend `emit_trigger_event`:
  - existing `begin_combat` + you
  - `etb` → `When this creature enters, ` / `When this enchantment enters, ` using `EmitCtx.source_types` (prefer `this <type>` over card name for honesty stability unless tests require printed name)
- Extend `emit_effect` for `Effect::Damage` when amount is fixed and recipients/targets are simple enough already in IR (e.g. target creature or any target)—skip if too vague; only emit shapes covered by unit tests.
- `with_ability_name(name, body)`:

```rust
fn with_ability_name(name: &Option<String>, body: String) -> String {
    match name {
        Some(n) if !n.is_empty() => format!("{n} — {body}"),
        _ => body,
    }
}
```

- Modal mode emission: when emitting modal bullets, prefix `• {name} — {effects}` when `mode.name` is set. (If modal emit is not yet in `wording.rs`, add minimal modal emit for `choose` kinds already typed: at least `one` and `one_not_chosen_this_turn`.)

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn emits_tap_add_white() { /* ActivatedAbility {T} AddMana {W} → "{T}: Add {W}." */ }

#[test]
fn emits_named_etb_draw() {
    // name Some("Avian Telepathy"), when etb, DrawCards 1
    // → "Avian Telepathy — When this creature enters, draw a card."
}

#[test]
fn emits_draw_spell() {
    // SpellAbility DrawCards 2 → "Draw 2 cards."
}
```

- [ ] **Step 2: Implement**

- [ ] **Step 3: Run wording + honest tests — PASS**

- [ ] **Step 4: Commit** (only if user asked)

---

### Task 6: Expanded create + 702 catalog + Food token

**Files:**
- Modify: `packages/rs/mtg-compiler/src/decompile/wording.rs` (`emit_create_token`)
- Modify: `catalogs/keywords-702.json` — add at least: `prowess`, `ward`, `double_strike`, `fighting`? **No** — add real keywords only: `prowess`, `ward`, `double_strike`, `menace` already present; add `hexproof_from` only if needed. Do **not** add ability words. Do **not** add `mill`/`treasure`/`food`/`fight`/`investigate` as keywords (spine no longer stamps them).
- Modify: `catalogs/predefined-tokens.json` — add `food`
- Test: wording create tests

**Create emitter rules:**

```rust
// quantity Fixed { amount: n } for n >= 1
// n == 1 → "create a …"
// n > 1 → "create n …" / "create two …" for small n if oracle uses words—prefer numerals matching compiled oracle when uncertain: use "create {n}" for n>1 except common words one/two/three if tests pin them

// colorless: colors empty or missing → "colorless" instead of color_word
// predefined: bp.predefined == Some("treasure"|"food") → "create a Treasure token" / "create a Food token" (and N variants)
```

- [ ] **Step 1: Failing tests** for N=2 red Alien-without-must-attack; colorless Wall; Food predefined; Treasure predefined.

- [ ] **Step 2: Implement create + catalog JSON**

- [ ] **Step 3: Run** `cargo test -p mtg-compiler` — PASS

- [ ] **Step 4: Commit** (only if user asked)

---

### Task 7: Corpus measure, promote-set, baseline ratchet

**Files:**
- Modify: `fixtures/corpora/baselines/msh.json` (after measured increase)
- Optional keep: `packages/rs/mtg-compiler-cli/src/bin/honest_hist.rs` for histograms

**Steps:**

- [ ] **Step 1: Run unit suite**

```bash
cargo test -p mtg-compiler
```

Expected: all PASS; Alien Invasion honest.

- [ ] **Step 2: Run MSH corpus** (from repo scripts; use existing package.json script)

```bash
# from packages/js/mtg-scryfall — use the project's documented corpus command for set msh
npm run corpus -- msh
```

Record `honestOk` before/after from summary. Expected: `honestOk` **>** baseline pin.

- [ ] **Step 3: Dry-run promote**

```bash
cargo run -p mtg-compiler-cli -- promote-set msh --dry-run
```

Expected: lists new elegibles (more than current goldens).

- [ ] **Step 4: Promote for real**

```bash
cargo run -p mtg-compiler-cli -- promote-set msh
```

- [ ] **Step 5: Ratchet baseline**

Update `fixtures/corpora/baselines/msh.json` `honestOk` and `goldenCount` to the new measured values (never decrease).

```bash
cargo run -p mtg-compiler-cli -- check-baseline msh
```

Expected: PASS.

- [ ] **Step 6: Histogram sanity** (optional)

```bash
cargo run -q -p mtg-compiler-cli --bin honest_hist -- msh
```

Expected: fewer `unknown_keyword` ability-word leftovers; `honestOk` matches corpus.

- [ ] **Step 7: Commit** (only if user asked) — fixtures + baseline + code together or as user prefers.

---

## Spec coverage checklist

| Spec requirement | Task |
|---|---|
| `TriggeredAbility` / `Mode` `name` | 1–2 |
| Preserve + emit `Name —` | 2, 5 |
| Spine: ability words ≠ KeywordAbility | 3 |
| Keyword emitters / KeywordLine after strip | 4 |
| Mana + draw/life/scry/surveil + ETB | 5 |
| Create N / colorless / Food / Treasure | 6 |
| 702 catalog gaps (prowess, ward, double_strike) | 6 |
| Corpus → promote-set → baseline | 7 |
| No mass clause/opaque | (out of plan) |
| Alien Invasion stays green | 4–7 verification |

## Self-review notes

- No TBD placeholders; constructors must set `name: None` everywhere Task 1 touches.
- `emit_oracle_text` KeywordAbility skip is an explicit Task 4 fix (required for honest after KeywordLine strip).
- Modal full Vision honesty may still fail if modal effects are not all emitible; Task 5 requires minimal modal emit—cards that remain non-honest simply will not promote.
