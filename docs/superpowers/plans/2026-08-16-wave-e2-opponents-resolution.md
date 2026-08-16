# Wave E2 — Opponents Control + Ability ResolutionKind Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add `ControllerRef::Opponents` so M.O.D.O.K. static types; put `ResolutionKind` on abilities with 605 mana heuristic; bump IR to `0.9.1`.

**Architecture:** Two parallel tracks in one bump. NP gains Opponents parse/emit; existing static PT peel becomes honest. Ability kinds that resolve/activate get a `resolution` field (serde quiet defaults) and a shared 605 helper tags pure AddMana activated abilities as `ManaAbility`.

**Tech Stack:** Rust `mtg-compiler`, serde JSON goldens, MSH `promote-set` / `check-baseline`.

**Specs:**
- [`docs/superpowers/specs/2026-08-16-wave-e2-opponents-resolution-design.md`](../specs/2026-08-16-wave-e2-opponents-resolution-design.md)
- [`docs/superpowers/specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md`](../specs/2026-08-16-gameplay-ir-1.0-roadmap-design.md) — Wave E2

## Global Constraints

- New `ControllerRef::Opponents` — do **not** repurpose `EachOpponent` emit to `"your opponents control"`
- Reuse existing `ResolutionKind` — no new variants
- Keyword / KeywordAbilities / SagaChapter / Unknown — **no** `resolution` field
- 605 heuristic: AddMana-only effects + mana-and/or-tap costs (same shape as `mana_ability` peel)
- Do **not** do H3/H4/X1/X2/X4, mana AST, or broader empty-filter cleanup
- Windows PowerShell: `git commit -m "message"` (no bash heredoc)
- Release build before `promote-set`
- After promote: bump **every** fixture `irVersion` to `0.9.1`
- Pre-wave closedOk baseline **113** — expect ≥113 (possibly +1); document if drop
- IR bump **0.9.1** at end (Task 3)

---

## File map

| File | Role |
|------|------|
| `packages/rs/mtg-compiler/src/ir/filter.rs` | Add `ControllerRef::Opponents` |
| `packages/rs/mtg-compiler/src/np/parse.rs` | Suffix `your opponents control` (before shorter controller suffixes) |
| `packages/rs/mtg-compiler/src/np/emit.rs` | `controller_phrase(Opponents)` |
| `packages/rs/mtg-compiler/src/ir/ability.rs` | `resolution` on Activated/Static/Triggered/Spell/Replacement |
| `packages/rs/mtg-compiler/src/compile/resolution.rs` | **Create** — `is_mana_ability(costs, effects) -> bool` + helpers to pick `ResolutionKind` |
| `packages/rs/mtg-compiler/src/compile/mod.rs` | `mod resolution;` |
| `packages/rs/mtg-compiler/src/compile/patterns/mana_ability.rs` | Set `resolution: ManaAbility` |
| `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs` | Set resolution via 605 helper |
| Other ability peels | Defaults (`UsesStack` / `StaticContinuous`) on every `Ability::…` construction |
| `packages/rs/mtg-compiler/src/ir/game_line.rs` | `IR_VERSION = "0.9.1"` (Task 3) |
| `schema/game-line.schema.json` | `0.9.1` |
| Tests: np (inline), static_generic, ability/resolution, mana_ability | Per task |
| `fixtures/cards/**/game-line.json` | Promote + full version bump |
| Design + roadmap | Status / E2 shipped notes |

---

### Task 1: H6 — `ControllerRef::Opponents` + NP + static PT

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/filter.rs` — add `Opponents` to `ControllerRef`
- Modify: `packages/rs/mtg-compiler/src/np/parse.rs` — controller suffix (longer phrases first)
- Modify: `packages/rs/mtg-compiler/src/np/emit.rs` — `controller_phrase`
- Modify: `packages/rs/mtg-compiler/tests_unit/compile/patterns/static_generic.rs` — M.O.D.O.K.-shaped test
- Fix any exhaustive `match` on `ControllerRef` that the compiler flags (PlayerRef emit helpers, etc.)

**Interfaces:**
- Produces: `ControllerRef::Opponents`
- Parse: `"creatures your opponents control"` → types creature + `controller: Opponents`
- Emit: same English

- [ ] **Step 1: Failing NP + static tests**

In `np/parse.rs` tests module (or extend existing):

```rust
#[test]
fn parse_creatures_your_opponents_control() {
    let f = parse("creatures your opponents control");
    assert_eq!(f.characteristics.types, vec!["creature"]);
    assert_eq!(f.context.controller, Some(ControllerRef::Opponents));
    assert!(!f.is_empty_match());
}
```

In `np/emit.rs` tests:

```rust
#[test]
fn emit_creatures_your_opponents_control() {
    let f = ObjectFilter {
        characteristics: Characteristics {
            types: vec!["creature".into()],
            ..Default::default()
        },
        context: MatchContext {
            controller: Some(ControllerRef::Opponents),
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(
        emit(&f, VerbNumber::Plural),
        Some("creatures your opponents control".into())
    );
}
```

In `static_generic` tests:

```rust
#[test]
fn parses_creatures_your_opponents_control_pt() {
    let card = ctx();
    let pctx = PatternCtx { card: &card };
    let text = "Designed Only for Killing — Creatures your opponents control get -1/-1.";
    let m = try_parse(text, text, &pctx).unwrap();
    match &m.abilities[0] {
        Ability::StaticAbility { name, effects, .. } => {
            assert_eq!(name.as_deref(), Some("Designed Only for Killing"));
            match &effects[0] {
                Effect::ModifyPt {
                    power: -1,
                    toughness: -1,
                    to: EffectTo::Filter { filter },
                } => {
                    assert_eq!(filter.context.controller, Some(ControllerRef::Opponents));
                    assert!(!filter.is_empty_match());
                }
                other => panic!("{other:?}"),
            }
        }
        other => panic!("{other:?}"),
    }
}
```

- [ ] **Step 2: Run — expect FAIL**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml parse_creatures_your_opponents_control emit_creatures_your_opponents_control parses_creatures_your_opponents_control_pt -- --nocapture
```

- [ ] **Step 3: Implement**

1. Add `Opponents` to `ControllerRef` in `filter.rs`.
2. In `parse.rs` controller-suffix block, **before** `an opponent controls` / `you control`:

```rust
} else if let Some(r) = s.strip_suffix(" your opponents control") {
    f.context.controller = Some(ControllerRef::Opponents);
    s = r.trim();
    o = o
        .strip_suffix(" your opponents control")
        .or_else(|| o.strip_suffix(" Your opponents control"))
        .unwrap_or(o)
        .trim();
```

Also handle `"your opponents control"` without leading space if the strip path differs — mirror existing patterns.

3. In `emit.rs` `controller_phrase`:

```rust
ControllerRef::Opponents => "your opponents control",
```

4. Fix exhaustive matches elsewhere (`PlayerRef` / any `match controller`).

5. Confirm `static_generic` prefix `"creatures your opponents control get "` already exists — no peel change required once NP works. If honesty still fails, check opaque/empty-filter gates on `ModifyPt`.

- [ ] **Step 4: PASS**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml parse_creatures_your_opponents_control emit_creatures_your_opponents_control parses_creatures_your_opponents_control_pt -- --nocapture
```

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(np): ControllerRef::Opponents for your opponents control"
```

---

### Task 2: X6 — `resolution` on abilities + 605 heuristic

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/ability.rs` — add `resolution` fields + serde skip helpers
- Create: `packages/rs/mtg-compiler/src/compile/resolution.rs` — 605 helper
- Modify: `packages/rs/mtg-compiler/src/compile/mod.rs` — `mod resolution;`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/mana_ability.rs`
- Modify: `packages/rs/mtg-compiler/src/compile/patterns/activated_generic.rs`
- Modify: every other site constructing `Ability::ActivatedAbility` / `StaticAbility` / `TriggeredAbility` / `SpellAbility` / `ReplacementEffect` so the crate compiles (set defaults)
- Create: `packages/rs/mtg-compiler/tests_unit/ir/ability_resolution.rs` (wire `#[path]` from `ability.rs` or `resolution.rs`)
- Update: `packages/rs/mtg-compiler/tests_unit/compile/patterns/mana_ability.rs`

**Interfaces:**
```rust
// compile/resolution.rs
pub fn activated_resolution(costs: Option<&CostCombo>, effects: Option<&[Effect]>) -> ResolutionKind {
    match (costs, effects) {
        (Some(c), Some(fx)) if is_mana_ability(c, fx) => ResolutionKind::ManaAbility,
        _ => ResolutionKind::UsesStack,
    }
}

pub fn is_mana_ability(costs: &CostCombo, effects: &[Effect]) -> bool {
    !effects.is_empty()
        && effects.iter().all(|e| matches!(e, Effect::AddMana { .. }))
        && cost_combo_is_mana_and_or_tap(costs) // reuse / move from mana_ability.rs
}
```

Ability field pattern (Activated example):

```rust
ActivatedAbility {
    …
    #[serde(default, skip_serializing_if = "resolution_uses_stack")]
    resolution: ResolutionKind,
}

StaticAbility {
    …
    #[serde(
        default = "static_continuous",
        skip_serializing_if = "resolution_static_continuous"
    )]
    resolution: ResolutionKind,
}
```

Helpers in `ability.rs` (mirror `play_line.rs`):

```rust
fn resolution_uses_stack(r: &ResolutionKind) -> bool {
    matches!(r, ResolutionKind::UsesStack)
}
fn static_continuous() -> ResolutionKind { ResolutionKind::StaticContinuous }
fn resolution_static_continuous(r: &ResolutionKind) -> bool {
    matches!(r, ResolutionKind::StaticContinuous)
}
```

Triggered + Spell: default UsesStack + skip.  
Replacement: default StaticContinuous + skip (same helpers as Static).

- [ ] **Step 1: Failing tests**

```rust
#[test]
fn activated_mana_ability_serializes_resolution() {
    let a = Ability::ActivatedAbility {
        name: None,
        costs: Some(CostCombo::Atom { atom: CostAtom::Tap }),
        effects: Some(vec![Effect::AddMana {
            mana: "{W}".into(),
            spend_only: None,
            cant_spend_to: None,
        }]),
        tags: None,
        limits: None,
        activation: None,
        resolution: ResolutionKind::ManaAbility,
    };
    let v = serde_json::to_value(&a).unwrap();
    assert_eq!(v["resolution"], "mana_ability");
}

#[test]
fn static_default_resolution_omitted() {
    let a = Ability::StaticAbility {
        name: None,
        layer: None,
        condition: None,
        restrictions: vec![],
        effects: vec![],
        resolution: ResolutionKind::StaticContinuous,
    };
    let v = serde_json::to_value(&a).unwrap();
    assert!(v.get("resolution").is_none());
}

#[test]
fn mana_ability_peel_sets_mana_resolution() {
    // parse "{T}: Add {W}." via mana_ability::try_parse — assert resolution == ManaAbility
}

#[test]
fn activated_draw_stays_uses_stack() {
    // "{2}: Draw a card." via activated_generic — resolution UsesStack / omitted in JSON
}
```

- [ ] **Step 2: Run — expect FAIL**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml activated_mana_ability_serializes_resolution static_default_resolution_omitted mana_ability_peel_sets_mana_resolution activated_draw_stays_uses_stack -- --nocapture
```

- [ ] **Step 3: Implement**

1. Add fields + serde helpers to `ability.rs`.
2. Create `compile/resolution.rs`; optionally move `cost_combo_is_mana_and_or_tap` from `mana_ability.rs` into it (or `pub(crate)` re-export) to avoid duplication.
3. `mana_ability.rs`: set `resolution: ResolutionKind::ManaAbility` (or call helper).
4. `activated_generic.rs`: `resolution: activated_resolution(costs.as_ref(), effects.as_deref())`.
5. All other ability constructions: use kind defaults (`UsesStack` / `StaticContinuous`). Grep `Ability::ActivatedAbility` / `StaticAbility` / `TriggeredAbility` / `SpellAbility` / `ReplacementEffect` and fix compile errors.
6. Keyword / Unknown / Saga: leave without field.

- [ ] **Step 4: PASS**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml activated_mana_ability_serializes_resolution mana_ability_peel_sets_mana_resolution -- --nocapture
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml -- --nocapture
```

Full lib may show fixture version / golden mismatches until Task 3 — if so, fix compile/unit only and note; prefer Task 2 leave crate compiling with unit green even if golden harness fails on irVersion.

If golden harness fails only on `irVersion`, defer to Task 3. If peels change ability JSON shape (new `resolution: mana_ability`), goldens will fail until promote — acceptable DONE_WITH_CONCERNS like E1 Task 1.

- [ ] **Step 5: Commit**

```powershell
git commit -m "feat(ir): ResolutionKind on abilities with 605 mana heuristic"
```

---

### Task 3: IR 0.9.1 + promote MSH + full irVersion bump + docs

**Files:**
- Modify: `packages/rs/mtg-compiler/src/ir/game_line.rs` — `IR_VERSION = "0.9.1"`
- Modify: `schema/game-line.schema.json`
- Fixtures via promote + mechanical bump of leftovers
- Modify: E2 design Status → Shipped
- Modify: roadmap — E2 shipped notes; H6 opponents-control + X6 abilities closed for E2; E3+ remains

- [ ] **Step 1: Bump version** in Rust + schema to `0.9.1`

- [ ] **Step 2: Full lib tests**

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml
```

- [ ] **Step 3: Release + promote + baseline**

```powershell
cargo build -p mtg-compiler-cli --release --bin mtg-compiler --manifest-path packages/rs/Cargo.toml
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- promote-set msh
cargo run -p mtg-compiler-cli --manifest-path packages/rs/Cargo.toml --release --bin mtg-compiler -- check-baseline msh
```

Expected: closedOk **≥ 113** (document if M.O.D.O.K. adds a golden / closedOk +1). Update baseline pin if the CLI requires it when closedOk rises.

- [ ] **Step 4: Bump remaining fixtures**

Zero files under `fixtures/cards/**/game-line.json` still on `0.9.0` or older.

Spot-check:
- M.O.D.O.K.: typed static; no unknown for Designed Only for Killing
- A land mana ability: `"resolution": "mana_ability"`
- A non-mana activated: no resolution field (or UsesStack omitted)
- Filter with `"controller": "opponents"` where applicable

- [ ] **Step 5: Docs + commit**

```powershell
git commit -m "feat(ir): 0.9.1 Opponents + ability ResolutionKind; promote MSH"
```

Do **not** stage unrelated untracked specs/plans (objectref, gender, trigger-shell).

---

## Spec coverage

| Spec item | Task |
|-----------|------|
| `ControllerRef::Opponents` + NP parse/emit | 1 |
| M.O.D.O.K. static typed | 1 (+ promote in 3) |
| `resolution` on ability kinds | 2 |
| 605 ManaAbility heuristic | 2 |
| IR 0.9.1 + promote + full irVersion | 3 |
| No H3/H4/X1/X2/X4 | constraints |

## Out of scope reminders

- Do not change `EachOpponent` emit wording
- Do not put resolution on KeywordAbility / Unknown
- Do not invent prevention / link-group IR
- Do not migrate CopySpec ability strings
