# Cast modifiers — Waves 1–3 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Land `cast-modifiers.json` + shared `CastCondition`, reshape `AdditionalCost` to catalog ids, replace `TeamworkInstead` with generic `IfCast`, and keep MSH honest/golden baselines.

**Architecture:** CR-family catalog drives payment methods, additional costs, alternative costs, and cast origins. Effects and (later) modals reference `CastCondition` by id/zone. Wave 1–2 are infra + costs; wave 3 migrates teamwork effect IR and goldens.

**Tech Stack:** Rust `mtg-compiler`, serde camelCase, `include_str!` catalogs under `catalogs/`, CLI `write-golden <slug>` / `check-baseline msh` from `packages/rs`.

**Spec:** `docs/superpowers/specs/2026-08-15-cast-modifiers-design.md`

## Global Constraints

- MSH `honestOk` / `goldenCount` must not drop (`check-baseline msh`).
- No `write-golden --all`; rewrite only touched slugs.
- Out of this plan: wave 4 (`Modal.upgrade`), wave 5 (kicker/from-GY parsers beyond catalog seed).
- Commit only if the user explicitly asks.
- Locked defaults: one `cast-modifiers.json`; `AdditionalCost` as struct `{ id, optional, value }`; keep `payment-methods.json` as read-through alias one release (loader prefers cast-modifiers).
- Honest residual on `IfCast`: if payoff not emit-complete → `effects: []` + `text: Some(full)`; no nested `Clause` leftovers.

## File map

| Path | Role |
|------|------|
| `catalogs/cast-modifiers.json` | Four-family catalog |
| `catalogs/payment-methods.json` | Alias / thin re-export note (or generated mirror) |
| `packages/rs/mtg-compiler/src/lexicon/cast_modifiers.rs` | Loader + family queries + emit templates |
| `packages/rs/mtg-compiler/src/lexicon/payment.rs` | Delegate `is_payment_method` to cast_modifiers |
| `packages/rs/mtg-compiler/src/ir/cast_condition.rs` | `CastCondition` enum |
| `packages/rs/mtg-compiler/src/ir/costs.rs` | Reshape `AdditionalCost` |
| `packages/rs/mtg-compiler/src/ir/effect.rs` | `IfCast`; remove `TeamworkInstead` |
| `packages/rs/mtg-compiler/src/ir/mod.rs` | Re-exports |
| `packages/rs/mtg-compiler/src/compile/spine.rs` | Classify keywords via catalog |
| `packages/rs/mtg-compiler/src/compile/patterns/modal_teamwork.rs` | Emit new `AdditionalCost` shape |
| `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` | `try_if_cast` |
| `packages/rs/mtg-compiler/src/decompile/wording/effects.rs` | Emit `IfCast` |
| `packages/rs/mtg-compiler/src/decompile/mod.rs` | Emit additional cost line |
| `packages/rs/mtg-compiler/src/decompile/wording/joins.rs` | Match `IfCast` |
| `packages/rs/mtg-compiler/src/honest.rs` / `opaque.rs` / `fixture_status.rs` | Strip / radar for `IfCast` |
| MSH fixtures | team-tactics, cruel-alliance, earth-s-mightiest-heroes (+ any teamwork additional JSON) |

---

### Task 1: Wave 1 — Catalog + lexicon loader

**Files:**
- Create: `catalogs/cast-modifiers.json` (full seed from spec: payment_method + additional_cost teamwork/kicker/bargain + alternative_cost flashback/escape/evoke + cast_origin)
- Create: `packages/rs/mtg-compiler/src/lexicon/cast_modifiers.rs`
- Modify: `packages/rs/mtg-compiler/src/lexicon/mod.rs` — `pub mod cast_modifiers;` + re-exports
- Modify: `packages/rs/mtg-compiler/src/lexicon/payment.rs` — delegate to cast_modifiers
- Keep: `catalogs/payment-methods.json` content in sync (duplicate payment_method entries) OR document that loader ignores it when cast-modifiers present — **default:** payment.rs reads from `cast_modifiers` only; leave old JSON file with a one-line comment in README/catalogs that it is deprecated alias (file may remain byte-identical for external tools)

**Interfaces:**
- Produces:

```rust
pub enum CastModifierFamily {
    PaymentMethod,
    AdditionalCost,
    AlternativeCost,
    CastOrigin,
}

pub fn family_of(id: &str) -> Option<CastModifierFamily>;
pub fn is_payment_method(id: &str) -> bool; // family == PaymentMethod
pub fn is_additional_cost(id: &str) -> bool;
pub fn display(id: &str) -> Option<&'static str>;
pub fn emit_paid(id: &str) -> Option<&'static str>; // "using teamwork" / "kicked"
pub fn emit_cast_from(zone_id: &str) -> Option<&'static str>;
pub fn additional_valued(id: &str) -> Option<&'static str>; // "power" | "mana" | None
```

- [ ] **Step 1: Write failing tests** in `cast_modifiers.rs` `#[cfg(test)]`:

```rust
#[test]
fn teamwork_is_additional_not_payment() {
    assert_eq!(family_of("teamwork"), Some(CastModifierFamily::AdditionalCost));
    assert!(!is_payment_method("teamwork"));
    assert!(is_payment_method("convoke"));
}

#[test]
fn emit_paid_templates() {
    assert_eq!(emit_paid("teamwork"), Some("using teamwork"));
    assert_eq!(emit_paid("kicker"), Some("kicked"));
}
```

- [ ] **Step 2: Run** `cargo test -p mtg-compiler teamwork_is_additional` — Expected: FAIL

- [ ] **Step 3: Add JSON + loader; wire payment.rs to call cast_modifiers::is_payment_method / display**

- [ ] **Step 4: Run** `cargo test -p mtg-compiler payment:: cast_modifiers` — Expected: PASS

- [ ] **Step 5: Commit only if user asked**

---

### Task 2: Wave 1 — `CastCondition` IR

**Files:**
- Create: `packages/rs/mtg-compiler/src/ir/cast_condition.rs`
- Modify: `packages/rs/mtg-compiler/src/ir/mod.rs`

**Interfaces:**
- Produces:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum CastCondition {
    AdditionalPaid { id: String },
    AlternativeUsed { id: String },
    CastFrom { zone: crate::ir::Zone },
    PaymentMethodUsed { id: String },
}
```

Helper:

```rust
impl CastCondition {
    pub fn additional_paid(id: impl Into<String>) -> Self {
        Self::AdditionalPaid { id: id.into() }
    }
}
```

- [ ] **Step 1: Serde round-trip unit test** (path from `cast_condition.rs`):

```rust
#[test]
fn additional_paid_teamwork_json() {
    let c = CastCondition::additional_paid("teamwork");
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["kind"], "additional_paid");
    assert_eq!(v["id"], "teamwork");
}
```

- [ ] **Step 2–4: Implement, re-export, tests PASS**

- [ ] **Step 5: Commit only if user asked**

---

### Task 3: Wave 2 — Reshape `AdditionalCost`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/costs.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/modal_teamwork.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/mod.rs`
- Touch every `AdditionalCost::Teamwork` site (compiler will list)
- Rewrite goldens that serialize `"additional": { "kind": "teamwork", "power": N }`

**Interfaces:**
- Produces:

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdditionalCost {
    pub id: String,
    #[serde(default = "default_true", skip_serializing_if = "std::ops::Not::not")]
    // OR always serialize optional: true for teamwork
    pub optional: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<AdditionalValue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum AdditionalValue {
    Power { n: i64 },
    Mana { cost: String },
}
```

**JSON target for Team Tactics costs.additional:**

```json
{
  "id": "teamwork",
  "optional": true,
  "value": { "kind": "power", "n": 1 }
}
```

Note: this is a **breaking** reshape (no `kind: teamwork` tag). Big-bang rewrite goldens that include teamwork additional.

Constructor:

```rust
impl AdditionalCost {
    pub fn teamwork(power: i64) -> Self {
        Self {
            id: "teamwork".into(),
            optional: true,
            value: Some(AdditionalValue::Power { n: power }),
        }
    }
}
```

- [ ] **Step 1: Change IR; fix compile errors with `AdditionalCost::teamwork(n)` helper**

- [ ] **Step 2: Update decompile:**

```rust
if let Some(add) = &c.additional {
    if add.id == "teamwork" {
        if let Some(AdditionalValue::Power { n }) = &add.value {
            paras.push(format!("Teamwork {n}"));
        }
    }
}
```

Prefer catalog `display` + valued emit later; wave 2 minimum = teamwork line works.

- [ ] **Step 3: Find fixtures with teamwork additional** — `rg '"kind": "teamwork"' fixtures` and/or `"Teamwork"` in costs — rewrite via `write-golden` for each slug that fails golden harness

- [ ] **Step 4:** `cargo test -p mtg-compiler --tests` + `check-baseline msh` — Expected: PASS

- [ ] **Step 5: Commit only if user asked**

---

### Task 4: Wave 2 — Spine classification via catalog

**Files:**
- Modify: `packages/rs/mtg-compiler/src/compile/spine.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/mod.rs` if it hardcodes payment checks

**Interfaces:**
- `payment_methods()` extraction: keep using `is_payment_method`
- Keyword skip list: if `family_of(slug) == Some(AdditionalCost | AlternativeCost | PaymentMethod)` do not stamp as `KeywordAbility` (extend today’s payment + hardcoded `teamwork` branch)

```rust
// replace hardcoded | "teamwork" with:
if crate::lexicon::cast_modifiers::family_of(slug).is_some_and(|f| {
    matches!(
        f,
        CastModifierFamily::PaymentMethod
            | CastModifierFamily::AdditionalCost
            | CastModifierFamily::AlternativeCost
    )
}) {
    // not a keyword ability stamp
}
```

- [ ] **Step 1: Unit test** — `family_of("teamwork")` used by spine helper or existing spine tests still skip teamwork as keyword ability

- [ ] **Step 2: Implement; run spine / keyword tests** — PASS

- [ ] **Step 3: Commit only if user asked**

---

### Task 5: Wave 3 — `IfCast` replaces `TeamworkInstead`

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/effect.rs` — add `IfCast`, delete `TeamworkInstead`
- Modify: `packages/rs/mtg-compiler/src/compile/effect_text/mod.rs` — rename/generalize `try_teamwork_instead` → `try_if_cast`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/effects.rs`
- Modify: `packages/rs/mtg-compiler/src/decompile/wording/joins.rs`
- Modify: `packages/rs/mtg-compiler/src/honest.rs`, `opaque.rs`, `fixture_status.rs`
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/effect_text.rs`
- Modify: `packages/rs/mtg-compiler/tests_unit/honest.rs` (wave01 anchors still apply)
- Rewrite: `team-tactics`, `cruel-alliance`, `earth-s-mightiest-heroes`

**Interfaces:**
- Produces:

```rust
IfCast {
    when: CastCondition,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    instead: bool,
    effects: Vec<Effect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}
```

**Parse (wave 3 minimum — teamwork only, catalog-driven template):**

```rust
fn try_if_cast(lower: &str, text: &str) -> Option<Effect> {
    // Match: "if this spell was cast using teamwork,"
    // Future: reverse-map emit_paid() strings from catalog.
    let prefix = "if this spell was cast using teamwork,";
    if !lower.starts_with(prefix) {
        return None;
    }
    // ... same body extraction as today's try_teamwork_instead ...
    Some(Effect::IfCast {
        when: CastCondition::additional_paid("teamwork"),
        instead,
        effects, // or [] + text residual
        text,
    })
}
```

**Emit:**

```rust
Effect::IfCast { when, instead, effects, text } => {
    if let Some(t) = text.as_ref().filter(|s| !s.is_empty()) {
        return Some(t.trim_end_matches('.').to_string());
    }
    let paid = match when {
        CastCondition::AdditionalPaid { id } => {
            crate::lexicon::cast_modifiers::emit_paid(id)?
        }
        // other arms wave 5
        _ => return None,
    };
    let body = /* grant also / join parts — keep current TeamworkInstead emit logic */;
    let body = if *instead { format!("instead {body}") } else { body };
    Some(format!("If this spell was cast {paid}, {body}"))
}
```

**Joins:** replace `TeamworkInstead` with `IfCast` in pattern matches.

**Opaque / honest:** same as TeamworkInstead (recurse effects; keep_text if `text` Some; strip clears text when emit-complete).

- [ ] **Step 1: Update unit tests** to expect `IfCast` + `AdditionalPaid { teamwork }`

```rust
let Effect::IfCast { when, instead, effects, text } = &fx[0] else { panic!() };
assert_eq!(when, &CastCondition::additional_paid("teamwork"));
```

- [ ] **Step 2: Run tests — FAIL**

- [ ] **Step 3: IR + parse/emit/joins/honest/opaque**

- [ ] **Step 4: Unit PASS**

- [ ] **Step 5: Rewrite goldens**

```bash
cargo run -q -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --bin mtg-compiler -- write-golden team-tactics
cargo run -q -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --bin mtg-compiler -- write-golden cruel-alliance
cargo run -q -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --bin mtg-compiler -- write-golden earth-s-mightiest-heroes
```

Expected team-tactics fragment:

```json
{
  "kind": "if_cast",
  "when": { "kind": "additional_paid", "id": "teamwork" },
  "effects": [ { "kind": "grant_keyword", "keyword": "trample", "to": { ... } } ]
}
```

- [x] **Step 6:** `cargo test -p mtg-compiler --tests` + `check-baseline msh` + `wave01_anchors_honest` — Expected: PASS; `rg TeamworkInstead` / `teamwork_instead` empty in src+fixtures

- [ ] **Step 7: Commit only if user asked**

---

### Task 6: Spec checklist

**Files:**
- Modify: `docs/superpowers/specs/2026-08-15-cast-modifiers-design.md` — tick waves 1–3 success bullets that this plan closes; leave modal upgrade unchecked

- [x] **Step 1: Mark** catalog present; zero TeamworkInstead; AdditionalCost struct; IfCast on path; baseline OK  
- [x] **Step 2: Leave** Modal.upgrade / kicker parser unchecked  
- [ ] **Step 3: Commit only if user asked**

---

## Plan self-review

**Spec coverage (waves 1–3):** Catalog+loader → Task 1; CastCondition → Task 2; AdditionalCost → Task 3; spine → Task 4; IfCast migration → Task 5; checklist → Task 6. Waves 4–5 explicitly out.

**Placeholders:** None; teamwork-only parse in wave 3 with catalog `emit_paid` for emit (reverse-map for kicker deferred to wave 5).

**Type consistency:** `CastCondition::AdditionalPaid { id }`; `AdditionalCost { id, optional, value: Power { n } }`; `Effect::IfCast { when, instead, effects, text }`.
