# Effect semantic CR typing (bucket A keep-text) — design

**Date:** 2026-08-15  
**Status:** Approved (user: “go”)  

**Approach:** B — shared CR vocabulary; effect kinds as sugar over blocks  
**Companion:**
- [ObjectMatch CR](./2026-08-15-object-match-cr-design.md) — who/what objects (109 / 115)
- [ObjectFilter NP + effect_text](./2026-08-15-objectfilter-np-effect-text-design.md) — deferred opaque `Effect::* { text }`
- [Typed effect depth](./2026-08-14-typed-effect-depth-design.md) — CreateToken / Damage depth
- [Honest oracle round-trip](./2026-08-14-honest-oracle-round-trip-design.md) — pipeline ≠ understanding
- [CR mapping](./2026-08-14-cr-mapping.md) — 609–616 / 613 layers / 706

## Problem

`Effect` often **verb-tags** a template (`becomes_copy`, `variable_pump`, …) and stores the rest as English. That satisfies:

1. **Pipeline honesty** — decompile echoes `text`; strip keeps those fields → `honestOk`.
2. **Coverage / opaque radar** — ability-level `+8` typed; `opaque.rs` mostly ignores keep-text kinds.

It does **not** satisfy **semantic CR typing**: queryable operands (duration, X definition, copy source/except, type-change payload, nested payoffs).

Bucket A (full keep-text):

`TeamworkInstead`, `BecomesCopy`, `Becomes`, `VariablePump`, `DrawFor`, `Continuous`, `LookOrReveal`, `SearchLibrary`, `Return`, `Copy`, `CounterSpell`, `GrantAbility`, `Clause`

ObjectMatch types **who**; this design types **what happens to them**.

## Goals

- Type bucket A toward CR-aligned, queryable IR (semantic level 3).
- Reuse `ObjectMatch`, `Quantity`, `ObjectRef`, `AsPermanent` / `Ability[]`, `np::{parse,emit}`.
- `text` only as **residual** when a subclause cannot close.
- Honest strip **clears** `text` when structure is present.
- Radar: keep-text-only A nodes emit `parse.opaque_effect` (and leftovers).
- MSH `honestOk` / `goldenCount` baseline must not drop.

## Non-goals

- Runtime layer engine / full 613 solver.
- Arbitrary boolean AST of continuous effects.
- Emptying `Clause` from the whole corpus.
- Bulk typing of bucket B string fields, except where shared `Duration` (etc.) lands for free (e.g. `GainControl.duration`).
- Guaranteeing zero opaque on all of Magic in one initiative.

## Decision: Approach B

Introduce **shared building blocks** aligned to CR. Existing kinds either:

- **Fill** with those blocks (keep kind name), or
- **Collapse** into an already-typed kind when the sugar is trivial (delete keep-text kind in that wave).

Do **not** invent a new keep-text kind per set template.

### Building blocks

| Block | CR | Role |
|-------|-----|------|
| `Duration` | 611.2 | `UntilEndOfTurn`, `UntilYourNextTurn`, `AsLongAs(Condition)`, extensible |
| `XDef` | 107 | e.g. characteristic of `ObjectRef` (power/toughness/…), or `Count` |
| `CopySpec` | 706 | source (`ObjectMatch` / `ObjectRef`) + `except` + optional duration |
| `TypeChange` | 612 / 613.4–6 | base P/T, types/subtypes, colors?, granted `Ability[]` |
| `ZoneAction` | 400 / 701 | look / reveal / search / return: zone + filter + small flags |
| `InsteadOf` | conditional / “instead” | condition tag + nested `effects: Vec<Effect>` |

Rust layout (illustrative; lock names in implementation plan):

```rust
pub enum Duration {
    UntilEndOfTurn,
    UntilYourNextTurn,
    AsLongAs { condition: Condition },
    // residual only if needed:
    // Text { text: String },
}

pub enum XDef {
    Characteristic {
        of: ObjectRef,
        which: CharacteristicKey, // Power | Toughness | …
    },
    Count { count: Count },
}

pub struct CopySpec {
    pub source: ObjectRef,
    pub except: CopyExcept,
    pub duration: Option<Duration>,
}

pub struct TypeChange {
    pub types: Vec<String>,
    pub subtypes: Vec<String>,
    pub power: Option<String>,
    pub toughness: Option<String>,
    pub colors: Vec<String>,
    pub keywords: Vec<String>,
    pub abilities: Vec<String>, // quoted English through wave 4
    pub in_addition_to_other_types: bool,
}
```

### Honesty / opaque policy

**Superseded for recoverable English:** see [Typed-only GameLine](./2026-08-15-typed-only-gameline-design.md). Residual `text` / keep-text Bucket A are **not** an IR strategy; untyped material is `Unknown` (empty). Diagnostics may carry snippets for humans.

| Node state | Honest strip | Leftover |
|------------|--------------|----------|
| Fully structured | N/A (no recoverable text) | none |
| `Unknown` | N/A | `unknown` → not honest |
| `Clause` / keep-text | **removed from IR** | — |

This separates **pipeline pass** from **semantic typedness** by requiring structure for both.

### Collapse rule

- If a keep-text kind is 100% expressible by an existing typed kind → **delete** the keep-text kind in that wave (breaking; rewrite goldens).
- If the kind has a stable CR identity (`BecomesCopy`) → **keep** the kind and fill fields.

## Kind → target shape

| Kind today | Typed destination | Blocks | Collapse? |
|------------|-------------------|--------|-----------|
| `DrawFor` | `DrawCards` + `quantity: ForEach` | `Quantity` / `Count` | Yes — remove `DrawFor` |
| `TeamworkInstead` | `InsteadOf { when: Teamwork, effects }` (or keep kind + nested effects) | nested `Effect[]` | Prefer nested effects; kind may remain as wrapper |
| `VariablePump` | `Pump` + `PumpAxis` + `x: Option<XDef>` | `XDef`, `ObjectMatch`, `Duration` (UEOT bool retained wave 2) | **Yes — remove `VariablePump`** |
| `BecomesCopy` | structured `BecomesCopy` | `CopySpec`, `Duration` | No |
| `Copy` | shared `CopySpec` | `CopySpec` | Unify where spell/ability copy fits |
| `Becomes` | structured `Becomes` | `TypeChange`, `Duration` | No |
| `Continuous` | typed kinds or `Continuous { mods, duration, condition }` | `Duration`, `Condition` | Shrink catch-all over waves |
| `LookOrReveal` | `Look` / `Reveal` | `ZoneAction` | Split or one enum with mode |
| `SearchLibrary` | `Search { zone, filter, … }` | `ZoneAction`, `ObjectMatch` | Yes when closed |
| `Return` | `ReturnToHand` / `ReturnToBattlefield` | `ObjectMatch`, zone | Collapse into existing |
| `CounterSpell` | `CounterSpell { filter: ObjectMatch }` | `ObjectMatch` | Fill fields |
| `GrantAbility` | `to` + `abilities: Vec<Ability>` + `Duration` | nested abilities | Fill; quoted parse |
| `Clause` | escape hatch | — | Remains; volume decreases |

## Implementation waves

| Wave | Scope | Anchor fixtures (MSH / core) |
|------|--------|------------------------------|
| **0** | Infra: `Duration`, `XDef`, opaque radar for keep-text A, strip policy docs/tests | unit tests |
| **1** | `DrawFor` → `DrawCards`+ForEach; `TeamworkInstead` → nested `effects` | Misty Knight; Team Tactics, Earth’s Mightiest Heroes, Cruel Alliance |
| **2** | `VariablePump` → `Pump` + `PumpAxis` + `XDef` (UEOT bool kept) | Captain America Wings of Freedom, War Machine |
| **3** | `CopySpec` → `BecomesCopy` / `Copy` | Absorbing Man, Taskmaster, Shuri, Secret Invasion; Fin Fang Foom, Echo |
| **4** | `TypeChange` → `Becomes`; Continuous slices | Iron Man Armor, Reptil; Frozen in Ice, Storm Windrider, Captain Mar-Vell |
| **5** | Zone verbs: Look / Reveal / Search / Return / Counter | H.E.R.B.I.E., Cosmic Cube, Avengers Tower; Chord of Calling, Evolving Wilds |
| **6** | `GrantAbility` nested; Continuous mods; dig payoffs (MSH) | Iron Fist; Frozen/Storm/Mar-Vell; Cosmic, EMH, HERBIE — **detail:** [wave 6 design](./2026-08-15-effect-semantic-cr-wave6-design.md) |

Per wave: compile closes shape → structural emitter → strip clears `text` → rewrite touched goldens → `cargo test` + `check-baseline msh`.

### Wave 3 except policy

Complex copy-except (Absorbing Man) ships with **typed `CopyExcept`** (name, legendary, P/T, types, keywords, quoted abilities). Parse failure → keep-text. Details: [wave 3–4 design](./2026-08-15-effect-semantic-cr-wave3-4-design.md).

Do not claim fully typed until except closes for anchors.

## Compile

- Stay in `effect_text` `try_*` dispatch: close required fields → emit typed shape; else keep-text kind + opaque diagnostic.
- Teamwork / “If you do” payoffs: re-enter `parse_effect_text` for the body.
- Single NP path: `np::{parse,emit}` for subjects, sources, search filters.
- New IR modules (names locked in plan), e.g. `ir/duration.rs`, `ir/x_def.rs`, `ir/copy_spec.rs`.

## Decompile

- Structural emitters per wave (no echo of full sentence when typed).
- After strip, English must come from typed fields.
- Update `joins.rs` in the same wave when kinds collapse or shapes change.

## Testing

| Layer | What |
|-------|------|
| Unit | `Duration` / `XDef` / `CopySpec` parse-emit; anchor effect sentences |
| Golden | Rewrite only fixtures touched by the wave; suite 100% green |
| Honest | Strip clears `text` on typed nodes; baseline `honestOk` does not drop |
| Radar | Keep-text-only A → `parse.opaque_effect`; corpus gaps list them |
| Baseline | `check-baseline msh` |

## Success criteria

- [x] Shared blocks documented and present in IR (`Duration`, `XDef` scaffolds)
- [x] Waves 0–1 done: no `DrawFor`; Teamwork wrapper has nested `effects` when payoff types; opaque radar covers keep-text A (`parse.keep_text_effect`, does not fail honest leftovers)
- [x] Wave 2 done: `VariablePump` removed; anchors War Machine / Captain America Wings of Freedom are typed `Pump` + `PumpAxis` + `XDef` with no keep-text; fixed pumps serialize axes as objects
- [x] Waves 3–4 done: typed `CopySpec`/`CopyExcept`/`Copy`; typed `Becomes`/`TypeChange` (Reptil); If-gated becomes keep-text until If IR
- [x] Wave 5 done: typed `Look`/`Reveal`/`Search`/`CounterSpell`; deleted `LookOrReveal`/`SearchLibrary`/`LookAtTop`/text `Return`; `ReturnToBattlefield.what: ObjectRef`
- [ ] Each closed wave: anchor fixtures have no keep-text payload (except documented residual except) — EMH dig/IfCast residuals + Cosmic may-cast may keep `text`; Iron Man If-becomes keep-text
- [ ] `Clause` remains escape; volume trends down, not forced to zero
- [x] Analytics queries possible: becomes-copy present; pump with X=toughness; draw for-each — draw for-each + pump+X + becomes-copy done; becomes-copy except queryable; look count + search put + counter filter (wave 5)

## Risks

| Risk | Mitigation |
|------|------------|
| Copy-except too hard in wave 3 | Residual except + opaque until grammar exists |
| Kind collapse breaks joins | Update joins same wave |
| Emitter drift drops honest | honest_hist / golden before & after |
| Scope creep into 613 engine | Explicit non-goal |
| Parallel ObjectMatch golden churn | Coordinate rewrites; shared `np` only |

## Open choices (lock in implementation plan)

1. `TeamworkInstead` → later became `IfCast` (cast-modifiers) — closed.
2. **`VariablePump` → extend `Pump` with `PumpAxis` + `x`** — closed (wave 2).
3. **`CopySpec.source`: `ObjectRef`** — locked wave 3 (not bare ObjectMatch).
4. **`Look` / `Reveal` separate kinds** — locked wave 5 (delete `LookOrReveal`).
5. Whether wave 0 changes strip **before** any kind is fully typed (radar-only) or only when first typed shapes land — closed (radar + strip-as-typed).

Wave 3–4 locked shapes: [wave 3–4 design](./2026-08-15-effect-semantic-cr-wave3-4-design.md).  
Wave 5 locked shapes: [wave 5 design](./2026-08-15-effect-semantic-cr-wave5-design.md).

### Wave 2 locked IR (`PumpAxis`)

```rust
pub enum PumpAxis {
    Fixed { n: i64 },
    X { sign: i8 }, // +1 => +X, -1 => -X
}

Pump {
    power: PumpAxis,
    toughness: PumpAxis,
    filter: ObjectFilter,
    x: Option<XDef>,
    until_end_of_turn: bool,
    text: Option<String>, // residual only
}
```

Anchors: War Machine `+X/+0` + power of name; Captain America `+X/+X` + toughness of name.

**Defaults unless overruled:** `CopySpec.source` = `ObjectRef`; typed `CopyExcept` in wave 3; `TypeChange.abilities` as quoted strings through wave 4; **Look/Reveal split** (wave 5); Search collapses `SearchLibrary`.

## Spec self-review

- No TBD placeholders left in normative sections; open choices listed with defaults.
- Consistent with ObjectMatch (who vs what) and honest design (pipeline vs depth).
- Scope is multi-wave; waves 3–4 detailed in companion design.
- “Typed” means structured fields sufficient to emit without keep-text echo (wave 3 except is structured for anchors; failure stays keep-text).
