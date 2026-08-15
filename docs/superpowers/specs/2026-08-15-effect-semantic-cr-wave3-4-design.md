# Effect semantic CR — Waves 3–4 design (`CopySpec` / `TypeChange`)

**Date:** 2026-08-15  
**Status:** Approved (brainstorming A; except typed; CopySpec for becomes-copy only)  
**Parent:** [Effect semantic CR](./2026-08-15-effect-semantic-cr-design.md)

## Scope

| Wave | In | Out |
|------|----|-----|
| **3** | Structured `BecomesCopy` + `CopySpec` + typed `CopyExcept`; typed spell/ability `Copy` | Nested Ability AST; inventing Condition beyond `RawCondition`; zone verbs |
| **4** | Structured `Becomes` + `TypeChange`; migrate Continuous only when it collapses to existing kinds | Full Continuous / Condition engine; Frozen “loses all abilities”; Cosmic Awareness flash |

**Session intent:** implement wave 3 then wave 4 in order.

**Anchors (MSH)**

- Wave 3 becomes-copy: Absorbing Man, Taskmaster Mercenary Mimic, Shuri Wakandan Inventor, Secret Invasion  
- Wave 3 copy: Fin Fang Foom, Echo Perceptive Prodigy, Scientist Supreme of A.I.M.  
- Wave 4 becomes: Reptil Dinomorpher, Iron Man Armor  
- Wave 4 continuous optional: Storm Windrider (only if → `GrantKeyword`); else leave Continuous

## Locked decisions

1. Approach **A**: nested `CopySpec` / `CopyExcept` / `TypeChange` modules; fill existing kinds (do not delete `BecomesCopy` / `Becomes` / `Copy`).
2. **`except` fully typed** for anchors (name, legendary flag, P/T, types/subtypes, keywords, quoted ability strings). No residual `except` string on success; parse failure → keep-text `BecomesCopy { text }` / `Becomes { text }`.
3. **`CopySpec` only for “becomes a copy of”.** Spell/ability `Copy` is a separate typed shape (`what: ObjectRef`). `ChooseNewTargets` stays a sibling effect.
4. **`CopySpec.source`:** always `ObjectRef` (`Target` for target / up-to-one / second target; `Filter`/`It` for “that creature/spell”).
5. MSH `honestOk` / `goldenCount` must not drop. No `write-golden --all`.

## Wave 3 IR

```rust
// packages/rs/mtg-compiler/src/ir/copy_spec.rs

pub struct CopySpec {
    pub source: ObjectRef,
    pub except: CopyExcept,           // default empty
    pub duration: Option<Duration>,
}

#[derive(Default)]
pub struct CopyExcept {
    pub name: Option<String>,
    pub set_legendary: Option<bool>,  // Some(true)=legendary; Some(false)=isn't legendary
    pub power: Option<String>,
    pub toughness: Option<String>,
    pub types: Vec<String>,
    pub subtypes: Vec<String>,
    pub in_addition_to_other_types: bool,
    pub keywords: Vec<String>,
    pub abilities: Vec<String>,       // quoted English only in waves 3–4
}

// Effect::BecomesCopy
BecomesCopy {
    subject: Option<ObjectRef>,
    spec: CopySpec,
    text: Option<String>,
}

// Effect::Copy
Copy {
    what: ObjectRef,
    text: Option<String>,
}
```

### Duration notes

- Reuse `Duration::{UntilEndOfTurn, UntilYourNextTurn, AsLongAs}`.
- Secret Invasion: `until this Aura leaves the battlefield` → `AsLongAs { condition: RawCondition { text: "this Aura leaves the battlefield" } }` (or equivalent printed fragment agreed in emit).
- Emit `UntilYourNextTurn` as **`until your next turn`** (Absorbing Man / Taskmaster printed form), not `until the end of your next turn`.

### Except parse / emit

- Split except clauses on `,` / `and` / `he's` / `she's` / `it's` / `it isn't`.
- Map: `his/its name is NAME`, `isn't legendary`, `legendary`, `N/M` or `legendary N/M Type…`, `in addition to his/its other types`, `has/gains KEYWORD`, quoted abilities.
- Emit order (canonical for round-trip): name → legendary flag → P/T + types/subtypes (+ in addition) → keywords → abilities.

### Copy parse

- `copy that spell` → `ObjectRef::filter_text("that spell")` (or `It` if NP prefers).
- `Copy target activated or triggered ability you control from a … source` → `ObjectRef::Target { filter: np::parse(...) }` (filter may remain partially text if NP does not close every qualifier).
- Do not fold `You may choose new targets for the copy` into `Copy`.

## Wave 4 IR

```rust
// packages/rs/mtg-compiler/src/ir/type_change.rs

pub struct TypeChange {
    pub types: Vec<String>,
    pub subtypes: Vec<String>,
    pub power: Option<String>,
    pub toughness: Option<String>,
    pub colors: Vec<String>,
    pub keywords: Vec<String>,
    pub abilities: Vec<String>,
    pub in_addition_to_other_types: bool,
}

// Effect::Becomes
Becomes {
    subject: Option<ObjectRef>,
    change: TypeChange,
    duration: Option<Duration>,
    text: Option<String>,
}
```

### Becomes parse patterns

- Reptil: `NAME becomes a Dinosaur Hero with base power and toughness N/M and gains KW… until end of turn`.
- Iron Man Armor: `it becomes a 0/0 Construct Hero artifact creature with flying and "…" until end of turn` (optional leading `If …` stays outside / Clause / if-gate as today).

Quoted granted abilities stay `String` (GrantAbility nesting is wave 6).

## Compile / honest / opaque

| State | Strip `text` | Radar |
|-------|--------------|--------|
| Typed fields close; emit complete | Clear | No keep-text diag |
| Keep-text only (`text` is payload) | Keep | `parse.keep_text_effect` |
| Partial structure + residual `text` | Keep residual | keep-text (do not claim typed) |

Update `is_bucket_a_keep_text`, `fixture_status` swallowed-text, and teamwork completeness checks for optional `text` on `BecomesCopy` / `Becomes` / `Copy`.

## Testing

- Unit: Absorbing Man / Taskmaster / Shuri except; Fin Fang / Echo copy; Reptil / Iron Man becomes.
- Golden: rewrite only touched slugs.
- `cargo test -p mtg-compiler --tests` + `check-baseline msh`.

## Success criteria

- [x] Wave 3 anchors: no keep-text on becomes-copy / copy effects; except queryable.
- [x] Wave 4: Reptil typed `Becomes`; Iron Man Armor bare becomes sentence typed in unit tests — activated `If …, becomes` remains keep-text until If-gate IR.
- [x] Baseline honestOk / goldenCount unchanged or up.
- [x] Parent design open choices 3 (CopySpec.source) closed as `ObjectRef`.

## Non-goals (restate)

- Structuring copy-except beyond listed fields.
- Tipifying Frozen / Cosmic Awareness Continuous in wave 4.
- Zone verbs (wave 5).
- Nested `Ability` IR for quoted grants (wave 6).
