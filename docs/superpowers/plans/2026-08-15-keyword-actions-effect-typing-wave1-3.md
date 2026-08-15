# Keyword actions (CR 701) + Effect string typing — Waves 1–3 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Land `keyword-actions-701.json` + `Effect::KeywordAction`, collapse `Scry`/`Surveil`/`Connive`/`Investigate`, then type subject/who/zone/duration strings and catalog-check `GrantKeyword` / counters — without dropping MSH baselines.

**Architecture:** CR 701 vocabulary lives in a catalog (same pattern as cast-modifiers). One IR kind carries `id` + closed args (`amount`, `subject: ObjectRef`, `optional`). Wave 2 migrates bare English actor fields to `ObjectRef` / extended `Recipient` / `Zone` / `Duration`. Wave 3 validates 702 keyword ids and seeds a counter catalog.

**Tech Stack:** Rust `mtg-compiler`, serde camelCase, `include_str!` catalogs under `catalogs/`, CLI `write-golden <slug>` / `check-baseline msh` from `packages/rs`.

**Spec:** `docs/superpowers/specs/2026-08-15-keyword-actions-effect-typing-design.md`

## Global Constraints

- MSH `honestOk` / `goldenCount` must not drop (`check-baseline msh`).
- No `write-golden --all`; rewrite only touched slugs.
- Out of this plan: collapsing `Mill` / `Fight` into `KeywordAction`; emptying bucket A keep-text; typing mana strings.
- Commit only if the user explicitly asks.
- Locked defaults: separate `keyword-actions-701.json` (not merged into 702); closed `KeywordAction` fields (no `serde_json::Value`); `ObjectRef` for object subjects in wave 1; Mill/Fight deferred.
- Unknown catalog `id` or args that violate `actor`/`args` → diagnostic, never panic.

## File map

| Path | Role |
|------|------|
| `catalogs/keyword-actions-701.json` | Wave 1 seed: scry, surveil, investigate, connive |
| `packages/rs/mtg-compiler/src/lexicon/keyword_actions.rs` | Loader + `emit` + `is_keyword_action` / `actor_of` |
| `packages/rs/mtg-compiler/src/lexicon/mod.rs` | `pub mod` + re-exports |
| `packages/rs/mtg-compiler/src/ir/effect.rs` | `KeywordAction`; delete four variants |
| `packages/rs/mtg-compiler/src/compile/patterns/scry.rs` | Emit `KeywordAction` |
| `packages/rs/mtg-compiler/src/compile/patterns/surveil.rs` | Emit `KeywordAction` |
| `packages/rs/mtg-compiler/src/compile/patterns/connive.rs` | Emit `KeywordAction` + `ObjectRef::It` |
| `packages/rs/mtg-compiler/src/compile/patterns/cast_targets.rs` | Scry → `KeywordAction` |
| `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` | investigate / connive / scry / surveil parsers |
| `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` | Emit via lexicon |
| `packages/rs/mtg-compiler/src/decompile/wording/joins.rs` | Match `KeywordAction` |
| `packages/rs/mtg-compiler/src/decompile/wording/mod.rs` | Connive join arm |
| `packages/rs/mtg-compiler/src/ir/filter.rs` | Wave 2: extend `Recipient` |
| `catalogs/counters.json` | Wave 3 seed |
| `docs/superpowers/specs/2026-08-15-keyword-actions-effect-typing-design.md` | Tick success criteria |
| MSH + core goldens | See Task 5 slug list |

---

### Task 1: Wave 1 — Catalog + lexicon

**Files:**
- Create: `catalogs/keyword-actions-701.json`
- Create: `packages/rs/mtg-compiler/src/lexicon/keyword_actions.rs`
- Modify: `packages/rs/mtg-compiler/src/lexicon/mod.rs`

**Interfaces:**
- Produces:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeywordActionActor {
    Player,
    Object,
}

pub struct KeywordActionArgs<'a> {
    pub amount: Option<i64>,
    pub subject: Option<&'a crate::ir::ObjectRef>,
    pub optional: bool,
}

pub fn is_keyword_action(id: &str) -> bool;
pub fn actor_of(id: &str) -> Option<KeywordActionActor>;
pub fn emit(id: &str, args: &KeywordActionArgs<'_>) -> Option<String>;
```

- Emit rules (must match today’s wording):
  - `scry` / `surveil`: `"scry {n}"` / `"surveil {n}"` (`amount` required).
  - `investigate`: `1` → `"investigate"`; `2` → `"investigate twice"`; `n>2` → `"investigate {n} times"`.
  - `connive` + `optional`: `"you may have {subj} connive"` (`subj` default `"it"`).
  - `connive` + !optional: `"{subj} connives"`.
  - Subject English: `ObjectRef::It` / missing → `"it"`; `This` → `"this"` (or existing emit if present); named → `characteristics.name` on `Filter` / `Target`, else `None` (caller keeps residual path).

- [ ] **Step 1: Write failing tests** in `keyword_actions.rs` `#[cfg(test)]`:

```rust
#[test]
fn scry_is_keyword_action_player() {
    assert!(is_keyword_action("scry"));
    assert_eq!(actor_of("scry"), Some(KeywordActionActor::Player));
    assert_eq!(actor_of("connive"), Some(KeywordActionActor::Object));
}

#[test]
fn emit_scry_and_investigate() {
    let a = KeywordActionArgs { amount: Some(2), subject: None, optional: false };
    assert_eq!(emit("scry", &a).as_deref(), Some("scry 2"));
    assert_eq!(
        emit("investigate", &KeywordActionArgs { amount: Some(1), subject: None, optional: false })
            .as_deref(),
        Some("investigate")
    );
    assert_eq!(
        emit("investigate", &KeywordActionArgs { amount: Some(2), subject: None, optional: false })
            .as_deref(),
        Some("investigate twice")
    );
}

#[test]
fn emit_connive_optional_it() {
    let it = crate::ir::ObjectRef::it();
    let a = KeywordActionArgs {
        amount: None,
        subject: Some(&it),
        optional: true,
    };
    assert_eq!(emit("connive", &a).as_deref(), Some("you may have it connive"));
}
```

- [ ] **Step 2: Run** `cargo test -p mtg-compiler scry_is_keyword_action` — Expected: FAIL (module missing)

- [ ] **Step 3: Add JSON + loader**

`catalogs/keyword-actions-701.json` (exact seed from spec). Loader mirrors `cast_modifiers.rs` (`OnceLock` + `include_str!` path `../../../catalogs/keyword-actions-701.json`). Implement `emit` with the rules above (special-case `investigate` + `connive`; template replace `{amount}` for scry/surveil).

Subject helper (private):

```rust
fn subject_english(subject: Option<&crate::ir::ObjectRef>) -> Option<String> {
    match subject {
        None | Some(crate::ir::ObjectRef::It) => Some("it".into()),
        Some(crate::ir::ObjectRef::This) => Some("this".into()),
        Some(crate::ir::ObjectRef::Filter { filter })
        | Some(crate::ir::ObjectRef::Target { filter }) => {
            filter.characteristics.name.clone().or_else(|| {
                // last resort: np emit if non-empty text residual
                filter.text.clone()
            })
        }
        Some(crate::ir::ObjectRef::You) => Some("you".into()),
    }
}
```

Wire `pub mod keyword_actions` + re-exports in `lexicon/mod.rs`.

- [ ] **Step 4: Run** `cargo test -p mtg-compiler keyword_actions::` — Expected: PASS

- [ ] **Step 5: Commit only if user asked**

---

### Task 2: Wave 1 — IR `KeywordAction`; delete four variants

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs`
- Test: update any unit that constructs `Effect::Scry` / etc. (compiler will list)

**Interfaces:**
- Produces:

```rust
KeywordAction {
    id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    amount: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    subject: Option<ObjectRef>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    optional: bool,
}
```

- Serde `kind`: `keyword_action`.
- Helpers (on `Effect` or free fns):

```rust
Effect::keyword_action_amount(id: &str, amount: i64) -> Effect
Effect::connive(subject: Option<ObjectRef>, optional: bool) -> Effect
```

- [ ] **Step 1: Replace variants** — delete `Scry`, `Surveil`, `Connive`, `Investigate`; add `KeywordAction` as above. Add `use` for `ObjectRef` if not already imported.

- [ ] **Step 2: `cargo check -p mtg-compiler`** — Expected: many E0599 at old call sites (Task 3 fixes them)

- [ ] **Step 3: Commit only if user asked**

---

### Task 3: Wave 1 — Compile / decompile / joins

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/scry.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/surveil.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/connive.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/cast_targets.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` (investigate / connive / scry / surveil arms)
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/joins.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/mod.rs`
- Modify: any `honest.rs` / `opaque.rs` / `fixture_status.rs` arms that match the four variants (use `KeywordAction { .. }` or ignore — these kinds are fully typed, not keep-text)

**Interfaces:**
- Consumes: `lexicon::keyword_actions::emit`, `Effect::KeywordAction`
- Parse mappings:

| Old | New |
|-----|-----|
| `Effect::Scry { amount }` | `KeywordAction { id: "scry", amount: Some(amount), subject: None, optional: false }` |
| `Effect::Surveil { amount }` | id `"surveil"` |
| `Effect::Investigate { amount }` | id `"investigate"` |
| `Effect::Connive { subject: None, optional }` | `subject: Some(ObjectRef::It)` or `None` (emit treats both as `"it"`); prefer `Some(ObjectRef::it())` for ETB |
| `Effect::Connive { subject: Some(name), .. }` | `subject: Some(ObjectRef::Filter { filter: ObjectMatch { characteristics: Characteristics { name: Some(name), ..default }, ..default } })` |

- Decompile:

```rust
Effect::KeywordAction { id, amount, subject, optional } => {
    crate::lexicon::keyword_actions::emit(
        id,
        &crate::lexicon::keyword_actions::KeywordActionArgs {
            amount: *amount,
            subject: subject.as_ref(),
            optional: *optional,
        },
    )
}
```

- Joins: replace `Effect::Scry { .. }` with

```rust
Effect::KeywordAction { id, .. } if id == "scry"
```

(same for any Connive-specific join in `wording/mod.rs`).

- [ ] **Step 1: Write / update unit tests** in `tests_unit/compile/effect_text.rs` (and wording tests if they assert variants):

```rust
#[test]
fn scry_parses_as_keyword_action() {
    let fx = parse_effect_text("scry 2");
    assert!(matches!(
        &fx[0],
        Effect::KeywordAction { id, amount: Some(2), .. } if id == "scry"
    ));
}
```

Add similar for `surveil 1`, `investigate`, `investigate twice`, and a connive optional line if covered by `parse_effect_text`.

- [ ] **Step 2: Run** `cargo test -p mtg-compiler scry_parses_as_keyword_action` — Expected: FAIL until parsers updated

- [ ] **Step 3: Update all compile/decompile/joins call sites** until `cargo check -p mtg-compiler` is clean

- [ ] **Step 4: Run** `cargo test -p mtg-compiler --tests` — Expected: FAIL on golden harness (old `"kind": "scry"` etc.)

- [ ] **Step 5: Commit only if user asked**

---

### Task 4: Wave 1 — Rewrite goldens + baseline

**Files:** rewrite via CLI (do not hand-edit unless CLI fails):

| Slug | Why |
|------|-----|
| `opt` | scry |
| `political-triumph` | scry |
| `wakandan-drone-flock` | scry |
| `colleen-wing-street-samurai` | scry |
| `hour-of-defeat` | surveil |
| `a-i-m-synthoids` | surveil |
| `surveillance-room` | surveil |
| `agent-13-sharon-carter` | investigate |
| `red-room-recruit` | connive |
| `m-o-d-o-k` | connive + named subject |
| `baron-strucker-hydra-overlord` | connive |
| `kang-temporal-tyrant` | connive |
| `a-i-m-scientists` | connive |
| `swordsman-sharp-scoundrel` | connive |
| `trickster-s-stratagem` | connive |
| `madame-masque` | connive |
| `villainous-hideout` | connive |

Discover any missed with:

```bash
rg '"kind": "(scry|surveil|connive|investigate)"' fixtures
```

**Commands** (from `packages/rs`):

```bash
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- write-golden <slug>
```

- [ ] **Step 1: Rewrite each slug** in the table (and any `rg` leftovers)

- [ ] **Step 2: Assert JSON shape** on one fixture (e.g. `opt`):

```json
{ "kind": "keyword_action", "id": "scry", "amount": 1 }
```

`m-o-d-o-k` connive subject must be typed `ObjectRef` (name on filter), not a bare string.

- [ ] **Step 3: Run**

```bash
cargo test -p mtg-compiler --tests
cargo run -q -p mtg-compiler-cli --bin mtg-compiler -- check-baseline msh
```

Expected: all tests PASS; baseline `honestOk` / `goldenCount` unchanged (pin = live).

- [ ] **Step 4: Commit only if user asked**

---

### Task 5: Wave 2 — Type subject / who / zone / duration

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs` — extend `Recipient`
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs` — field types on listed kinds
- Modify: parse/emit sites for each field (compiler will list after IR change)
- Rewrite goldens that serialize the touched fields

**Interfaces:**
- Extend `Recipient` (today only `Each { filter }`):

```rust
pub enum Recipient {
    Each { filter: ObjectFilter },
    You,
    EachOpponent,
    EachPlayer,
}
```

- Field migrations:

| Effect field | New type |
|--------------|----------|
| `Fight.subject`, `Damage.dealer`, `CantBeBlocked.subject` | `Option<ObjectRef>` or `ObjectRef` (match optionality today) |
| `Discard.who`, `Sacrifice.who` | `Option<Recipient>` |
| `LoseLife.who` | `Recipient` |
| `LookAtTop.zone`, `ReturnToHand.from` | `Zone` |
| `GainControl.duration` | `Duration` |

- Emit: map `Recipient::EachOpponent` → `"each opponent"`, `EachPlayer` → `"each player"`, `You` → omit or `"you"` per current wording.
- `Zone` emit: `Graveyard` → `"graveyard"` / `"your graveyard"` as today’s strings require (lock with unit + golden).
- `Duration` emit: reuse existing duration wording if present; else `UntilEndOfTurn` → `"until end of turn"`.

- [ ] **Step 1: Extend `Recipient`; change Effect fields; fix compile**

- [ ] **Step 2: Unit tests** for parse/emit of one example each (damage dealer `it`, lose life each opponent, look at top library, gain control UEOT)

- [ ] **Step 3: `write-golden` only slugs that fail golden harness**

- [ ] **Step 4:** `cargo test -p mtg-compiler --tests` + `check-baseline msh` — PASS

- [ ] **Step 5: Commit only if user asked**

---

### Task 6: Wave 3 — GrantKeyword check + counters + string inventory

**Files:**
- Create: `catalogs/counters.json` (minimal seed)
- Create: `packages/rs/mtg-compiler/src/lexicon/counters.rs` (or fold into tokens/lexicon)
- Modify: `packages/rs/mtg-compiler/src/lexicon/keywords.rs` or compile path that builds `GrantKeyword`
- Modify: spec success checkboxes
- Create: `docs/superpowers/reports/effect-string-gaps.md` (inventory of remaining `String` fields on `Effect` with proposed target type)

**Interfaces:**
- `counters.json`:

```json
{
  "version": "0.1.0",
  "counters": {
    "p1p1": { "display": "+1/+1" },
    "m1m1": { "display": "-1/-1" },
    "loyalty": { "display": "loyalty" },
    "charge": { "display": "charge" }
  }
}
```

- `is_counter(id: &str) -> bool`, `display_counter(id: &str) -> Option<&str>`
- `GrantKeyword`: keep `keyword: String` in JSON, but compile validates `lexicon::is_keyword(slug)` (or new `keywords_702::is_known`); unknown → diagnostic / opaque path — **do not** invent a new Effect kind.
- `PutCounters.counter`: prefer catalog ids when parser recognizes `+1/+1` → `p1p1`; emit via `display_counter`.

- [ ] **Step 1: Counter catalog + unit test** `display_counter("p1p1") == Some("+1/+1")`

- [ ] **Step 2: Wire GrantKeyword validation** (unit: known keyword ok; unknown emits diagnostic in opaque/check path if one already walks GrantKeyword — otherwise validate at parse and fall back to Clause only if required for honest; prefer keep GrantKeyword + diagnostic)

- [ ] **Step 3: Write `effect-string-gaps.md`** listing every remaining `String` on `Effect` with proposed target (Bucket A → semantic-CR; mana → leave; etc.)

- [ ] **Step 4: Tick** success criteria in the design spec for waves 1–3 items this plan closes

- [ ] **Step 5:** `cargo test -p mtg-compiler --tests` + `check-baseline msh` — PASS

- [ ] **Step 6: Commit only if user asked**

---

## Plan self-review

**Spec coverage:** Catalog+lexicon → Task 1; IR collapse → Task 2–3; goldens/baseline → Task 4; ObjectRef/Recipient/Zone/Duration → Task 5; GrantKeyword/counters/inventory → Task 6. Mill/Fight deferred (spec non-goal for wave 1). Bucket A emptying deferred.

**Placeholders:** None; emit rules and slug list concrete.

**Type consistency:** `KeywordAction { id, amount, subject: Option<ObjectRef>, optional }`; lexicon `KeywordActionArgs` / `KeywordActionActor`; wave 2 `Recipient` extension arms named `You` / `EachOpponent` / `EachPlayer`.
