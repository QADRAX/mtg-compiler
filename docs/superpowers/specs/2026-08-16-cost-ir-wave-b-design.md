# Wave B — Cost IR (atoms + All / Or)

**Date:** 2026-08-16  
**Status:** Approved for planning  
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) **Wave B** (`irVersion` **0.5.0 → 0.6.0**)  
**Approach:** Combo-tree unified Cost IR (big-bang). Play-line `Costs` rewrite + activated `CostCombo`. `Action*` wrappers ready for Wave C; May* effects unchanged.

## Problem

Activated abilities still pay non-mana costs via `ActivationCosts.extra: [String]` (English fragments). Play-line `Costs` uses stringy `payment.mode`, `paymentMethods: [String]`, singular `additional` / `costReduction.condition: String`. That blocks gameplay authoring and leaves smell **C2** (and parts of C4/C7/M5/M6) open. Schema already sketches richer cost shapes; Rust IR does not.

## Goal

A single **CostAtom + CostCombo** vocabulary for what is paid (CR 118), used by activated abilities and play-line cost structure. Kill `extra`. Play-line costs become typed (payment kinds, payment methods enum, additional as array, reductions with typed conditions where possible). Decompile reconstructs oracle cost wording; closedOk remains the style gate.

## Non-goals (explicit)

| Out of Wave B | Owner |
|---------------|--------|
| `MaySacrificeOrDiscard`, `MayPay`, `IfYouDo` / reflexive When-you-do | **Wave C** |
| Migrating May* effects to `Action` | **Wave C** |
| `UseLine` string `cost` / `mechanism` / `from` | **Wave D** (C7) |
| Mana cost **AST** (replace `manaCost: String`) | **Wave F** (M4) |
| Bullseye activated `dealer: Filter {}` | **Wave E** (H5) |
| Dual-read of `extra` alongside Combo | Forbidden (big-bang) |

## Locked decisions (this wave)

Global defaults: [roadmap Locked decisions](./2026-08-16-gameplay-ir-1.0-roadmap-design.md#locked-decisions-all-waves). Wave-local:

| Decision | Choice |
|----------|--------|
| Scope B vs C | **Costs only** — May* / YouDo unchanged |
| Activated shape | Single `costs: CostCombo` — delete flat `manaCost` / `tap` / `extra` |
| Play-line | Full `Costs` rewrite to typed payment / methods / additional[] / reductions[] |
| Architecture | Unified Combo tree (not flat schema-only `components[]`) |
| Cost vs Action | Introduce `CostAtom`/`CostCombo` now; `ActionAtom`/`ActionCombo` as wrappers over the same atoms for Wave C |
| Unparseable fragment | `CostAtom::Unknown` — **no** English payload; diagnostic OK |
| Mana characteristic | Keep `manaCost: Option<String>` until F |
| IR bump | **0.6.0** |
| Migration | Big-bang per wave |

## §1 — Core: `CostAtom` + `CostCombo`

```text
CostAtom :=
  | Mana { cost: String }
  | Tap
  | Sacrifice { filter: ObjectFilter }
  | Discard { filter: ObjectFilter }
  | PayLife { amount: i64 }
  | Exile { filter: ObjectFilter }   // stub OK if unused in MSH activated
  | Unknown                          // gap, no text

CostCombo :=
  | Atom(CostAtom)
  | All([CostCombo])    // comma-separated payment pieces
  | Or([CostCombo])     // “A or B” within a payment
```

- “Sacrifice this land/creature/artifact” → `Sacrifice` with source-identifying filter (`ObjectKind::Source` or equivalent existing source filter convention).
- Untap atom: omit unless corpus needs it in 0.6.0.
- Helpers: `mana_and_tap`, `All([...])`, etc.

**Action wrappers (B ships types only):**

```text
ActionAtom  // newtype / thin wrapper over CostAtom
ActionCombo // wrapper over CostCombo
```

No effect kinds consume `Action*` until Wave C.

**Kill:** `ActivationCosts` struct (`mana_cost`, `tap`, `extra`). Activated abilities carry `Option<CostCombo>` / required `CostCombo` as today with `Option` semantics for non-activated.

## §2 — Play-line `Costs`

```text
Costs {
  manaCost: Option<String>
  manaValue: f64
  payment: Payment
  additional: Vec<AdditionalCost>
  paymentMethods: Vec<PaymentMethod>
  reductions: Vec<CostReduction>
}

Payment := Mana | LandPlay | Alternative { … } | Free
// no payment.mode: String

AdditionalCost {
  id: String                      // cast-modifiers catalog (teamwork, …)
  optional: bool
  value: Option<AdditionalValue>  // Power { n } | Mana { cost: String }
}

PaymentMethod := Convoke | Delve | Affinity | Improvise | Assist | Unknown

CostReduction {
  amount: String
  condition: Condition            // typed; Unknown if unparseable (no English)
}
```

**Corpus migrations:**

| Today | 0.6.0 |
|-------|--------|
| `payment: { mode: "land_play" }` | `payment: LandPlay` |
| `paymentMethods: ["convoke"]` | `[{ "kind": "convoke" }]` (or equivalent enum serde) |
| `additional: { id, … }` singular | `additional: [ { … } ]` |
| `costReduction: { amount, condition: "…" }` | `reductions: [{ amount, condition: Condition }]` |

Truck Toss: `"you control a Vehicle"` → `Condition::atom(Controls { filter: Vehicle })` (`CondPred::Controls` already exists).

Legacy play-line shorthand field `cost: "{1}{G}"`: keep serializing alongside `costs.manaCost` if harnesses expect it (no behavior change).

**UseLine:** unchanged string costs → Wave D.

## §3 — Compile / decompile / schema

**Compile**

- Activated cost parser builds `CostCombo` (split on `,`; ` or ` → `Or`).
- Map MSH extras: mana, `{T}`, sacrifice this/source, sacrifice NP, discard card, pay N life, Bullseye Or, kingpin artifact-or-creature.
- Failure → `Unknown` + diagnostic (never `Raw { text }`).
- Spine: cast → `Payment::Mana`; land → `LandPlay`; keyword payment methods → enum; teamwork → `additional: [teamwork…]`.
- Cost reduction phrases → typed `Condition` when possible.

**Decompile**

- Emit Combo in oracle style (`{2}, {T}`, `Sacrifice this land`, `… or …`).
- Play-line emit reads new shapes (teamwork, land_play, convoke, reductions).

**Schema**

- Rewrite `schema/costs.schema.json` around `CostCombo` / typed `Payment` / arrays (Combo tree is SSOT; flat `components`-only is not).
- `game-line.schema.json` + `IR_VERSION = "0.6.0"`.

## §4 — Bullseye acceptance (B slice only)

| Piece | After B |
|-------|---------|
| Activated cost | `All([Mana("{3}"), Tap, Or([Sacrifice(artifact), Discard(nonland)])])` — no `extra` |
| ETB `may_sacrifice_or_discard` + `if_you_do` | Unchanged → **C** |
| Activated `dealer: Filter {}` | Unchanged → **E** (H5) |

The `Or(Sacrifice, Discard)` combo is the shared shape Wave C will wrap as `Action` for the may-frame.

## Success criteria

1. No `ActivationCosts.extra` / no `"extra":` in game-line goldens
2. No `payment.mode` string; payment methods not bare strings
3. Activated Bullseye / Misty / Evolving Wilds / Castle Doom / etc. use `CostCombo`
4. Chord-style convoke uses typed `PaymentMethod`
5. Truck Toss reduction uses typed `Controls` condition (or documented Unknown)
6. Lib green; `promote-set msh` + `check-baseline`; closedOk ≥ prior unless documented Unknown/emit gap
7. `ActionAtom` / `ActionCombo` exist for C; May* still present

## Risks

| Risk | Mitigation |
|------|------------|
| Ronin “Sacrifice an Equipment attached to Ronin” | Prefer typed filter if NP allows; else `Unknown` + accept closedOk impact documented |
| Play-line rewrite churn | Same IR bump; promote once at end |
| Schema vs Rust drift | Update schema in same wave as Rust Combo tree |
| Scope creep into May* | Hard non-goal; reject in review |

## Smells closed

| ID | Status after B |
|----|----------------|
| **C2** | Closed (`extra` gone) |
| Parts of **M5** | Payment methods enum on play-line |
| Parts of **M6** | Reduction conditions typed where possible |
| Parts of **C4** | Only if MayPay cost strings become shareable atoms — **not** migrating MayPay itself |
| **C3 / H1 / C7 / H5 / M4** | Not closed |

## Implementation sketch

1. Spec approved → writing-plans  
2. TDD `CostAtom` / `CostCombo` serde + emit  
3. Replace activated costs; kill `extra`  
4. Rewrite play-line `Costs`; migrate goldens  
5. Ship `Action*` wrappers  
6. IR 0.6.0 + promote-set + baseline  
