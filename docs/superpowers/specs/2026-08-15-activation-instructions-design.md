# CR-aligned activation instructions (602.1b) — design

**Date:** 2026-08-15  
**Status:** Approved (chat §§1–2; user: ok)  
**IR version:** keep `0.3.0` if additive; bump only if serde of existing `Condition` breaks consumers  
**Approach:** Dedicated `activation` on `ActivatedAbility` + compositional `Frequency` / `Condition`  
**Companion:**
- [CR-aligned GameTime + TriggerPred](./2026-08-15-cr-trigger-gametime-design.md) — `Instant` / `Span` / `StepOrPhase` / `TurnWhose`
- [ObjectMatch](./2026-08-15-object-match-cr-design.md) — `ObjectFilter` / `Characteristics.supertypes`
- [Typed-only GameLine](./2026-08-15-typed-only-gameline-design.md) — no English on the graph; `Unknown` leftovers
- [CR mapping](./2026-08-14-cr-mapping.md) — 602 / 605

## Problem

Oracle activation instructions (`Activate only as a sorcery`, `Activate only if …`, `Activate only once each turn`, `Activate only during your turn`) are stripped or force `Ability::Unknown` today (`mana_ability`, `activated_generic`, `transform_self`). That blocks closedOk for MSH lands with restricted mana abilities and other activated abilities that are otherwise typed.

These are **not** effect text and **not** the same as triggered/static `Restriction` (508 / 603).

## Goals

- Model **602.1b activation instructions** on every `ActivatedAbility` (including mana abilities under **605**).
- Reuse GameTime atoms (`StepOrPhase`, `TurnWhose`) and `Speed`; do not invent parallel clocks.
- Make **frequency** and **only-if** compositional (`AtMost` / `And` / `Unknown`; `Condition` like `EventExpr`).
- Compile + decompile round-trip wave-1 MSH templates; unknown arms → typed `Unknown` leftovers (not whole-ability `Unknown` when the rest is typed).
- Keep instructions **out of** `effects[]` (602.1 wording order: cost : effect . instructions).

## Non-goals (this wave)

- Runtime legality / priority simulation
- Migrating all `Restriction::OncePerTurn` on triggers (share `Frequency` type; migrate later)
- Power-up reminder → `ObjectLifetime` (follow-up)
- Exhaustive timing windows (every step) beyond MSH needs
- Separate `ManaAbility` kind (605: mana abilities are still activated/triggered abilities)

## CR anchors

| CR | Role |
|----|------|
| **602.1** | `[Cost]: [Effect.] [Activation instructions (if any).]` |
| **602.1b** | Instructions are not part of the effect; restrict when/who/cost aspects; appear last |
| **602.5** | Cannot begin activating a prohibited ability |
| **602.5d–e** | “as a sorcery” / “as an instant” → spell timing rules |
| **602.5b** | Frequency-style restrictions stick to the object across controller changes |
| **605.1 / 605.3** | Mana abilities may carry timing restrictions and remain mana abilities; activation follows 602 with mana exceptions |

## Locked decisions

| Decision | Choice |
|----------|--------|
| Slot on ability | `ActivatedAbility.activation: Option<ActivationInstructions>` |
| Timing | Reuse `Speed` + `During { step, whose }` (not `Instant`) |
| Frequency | Compositional `Frequency` (`AtMost` × `FreqWindow` + `And` + `Unknown`) |
| Freq window | Reuse `StepOrPhase` + `TurnWhose` for `Each { … }` |
| only-if | Same compositional `Condition` as intervening-if / `Span::AsLongAs` |
| Condition shape | `Atom \| Or \| And \| Unknown`; `CondPred` generic (no aura/opponent shortcuts) |
| Effects | Unchanged; instructions never stored as effect English |
| Mana | Still `ActivatedAbility` + `AddMana` |
| Trigger `OncePerTurn` | Same `Frequency` type later; not required to migrate this wave |

## §1 ActivationInstructions

```text
ActivatedAbility {
  name?, costs?, effects?, tags?, limits?
  activation: Option<ActivationInstructions>   // 602.1b
}

ActivationInstructions {
  timing:    Option<ActivationTiming>
  only_if:   Option<Condition>
  frequency: Option<Frequency>
}
```

Slots **AND** together (Oracle: “during your turn and only once each turn”).

### ActivationTiming

```text
ActivationTiming =
  | AsSpeed { speed: Speed }                              // 602.5d/e
  | During { step: StepOrPhase, whose: TurnWhose }        // interval, not Instant
  | Unknown
```

| Oracle | IR |
|--------|-----|
| Activate only as a sorcery | `AsSpeed { Sorcery }` |
| Activate only as an instant | `AsSpeed { Instant }` |
| Activate only during your turn | `During { Turn, You }` |

`Instant` (GameTime) remains a **point** (beginning/end of step). “During …” is an interval over a `StepOrPhase`.

### Frequency

```text
Frequency =
  | AtMost { n: u32, per: FreqWindow }
  | And { parts: [Frequency] }
  | Unknown

FreqWindow =
  | Each { step: StepOrPhase, whose: TurnWhose }
  | Game
  | ObjectLifetime          // “only once” (e.g. power-up); wave-2 consumer
  | Unknown
```

| Oracle | IR |
|--------|-----|
| Activate only once each turn | `AtMost { 1, Each { Turn, Active } }` |
| Activate only twice each turn | `AtMost { 2, Each { Turn, Active } }` |

Do **not** reuse `Span` (611 effect duration). Share GameTime **atoms** only.

## §2 Condition (compositional)

Migrate flat `Condition` to:

```text
Condition =
  | Atom { pred: CondPred }
  | Or  { parts: [Condition] }
  | And { parts: [Condition] }
  | Unknown

CondPred =
  | EnteredThisTurn { who: ObjectRef }
  | Controls { filter: ObjectFilter }
  | HasCounter { counter: String, on: ObjectRef }   // was `on: String`
  | OnBattlefield { who: ObjectRef }                // “as long as … is on the battlefield”
  | LeavesBattlefield { who: ObjectRef }            // Span “until … leaves the battlefield”
  | HasCastThisTurn {
        who: PlayerSubject,                         // Opponent / You / …
        spell: ObjectFilter                         // empty / default = any spell
    }
  | Unknown
```

**Removed (do not keep as IR kinds):** `ThisAuraLeavesBattlefield`, `ThisEnchantmentLeavesBattlefield`, `OpponentHasCastSpellThisTurn`. Those were typographic shortcuts that incorrectly treated Aura and enchantment as alternate spellings of the same fact.

| Former shortcut | Generic form |
|-----------------|--------------|
| `ThisAuraLeavesBattlefield` | `LeavesBattlefield { who: This }` |
| `ThisEnchantmentLeavesBattlefield` | `LeavesBattlefield { who: This }` |
| `OpponentHasCastSpellThisTurn` | `HasCastThisTurn { who: Opponent, spell: {} }` |

**Aura vs enchantment (CR):** Aura is an **enchantment subtype** (205 / 303.4); enchantment is a **card type**. That distinction lives on the permanent’s characteristics (`ObjectState` / `EmitCtx`: `subtypes` contains `Aura`, `types` contains `enchantment`) — **not** as two `CondPred` kinds.

- Same IR: `LeavesBattlefield { This }` on an Aura card and on a non-Aura enchantment.
- Decompile/`source_noun` **must** prefer subtype `Aura` over type `enchantment` (already the rule in emit util) so Oracle gets “this Aura” vs “this enchantment” from game identity, not from a condition tag.
- Non-self tips (“until target Aura leaves…”) use `who: ObjectRef::Target/Filter` with `ObjectFilter.characteristics.subtypes = ["Aura"]` (or `types = ["enchantment"]`) — again characteristics, not CondPred forks.

`HasCastThisTurn` is a **sticky fact in a turn window**, not `Event::Casts` (a moment). A later `OccurredThisTurn { event }` generalization is out of scope.

- `Controls` reuses `ObjectFilter` (`characteristics`, `context.controller`, …).
- **Basic land:** `types: ["land"]` + `supertypes: ["Basic"]` per ObjectMatch design. If `Characteristics.supertypes` is not yet on the wire type, add it in this wave (already specified there).
- Migrate all compile/decompile/golden sites that matched the three removed variants; rewrite nested `Condition` JSON in the same PR.

### Wave-1 MSH templates

**Lands** (`Dark Fortress`, `Gathering Place`, `Gleaming Bastion`, `Hidden Lair`, `Training Compound`):

`Activate only if this land entered this turn or if you control a basic land.`

→ `only_if: Or [ EnteredThisTurn { This }, Controls { basic land you control } ]`

**Baxter Building:**

`Activate only if you control a creature with toughness 4 or greater.`

→ `Controls { creature, toughness ≥ 4, controller you }`

**Also wave 1:**

| Oracle | Fields |
|--------|--------|
| Activate only as a sorcery | `timing: AsSpeed { Sorcery }` |
| Activate only during your turn | `timing: During { Turn, You }` |
| Activate only once each turn | `frequency: AtMost { 1, Each { Turn, Active } }` |

## §3 Clock / IR alignment

```text
GameTime atoms: StepOrPhase, TurnWhose, TurnWhich
  ├── Instant      point          → triggers “at …”
  ├── Span         until …        → effect duration (611)
  ├── FreqWindow   each …         → activation / (later) trigger frequency
  └── During       during …       → activation timing window

Speed              → cast play lines + AsSpeed activation timing
Condition (comp.)  → only_if + intervening-if + Span::AsLongAs
Effect[]           → payload only; never activation instructions
```

## §4 Compile / decompile

1. Split trailing `Activate only…` from effect body (existing split helpers).
2. Parse into `ActivationInstructions`; attach to `ActivatedAbility` instead of emitting `Ability::Unknown`.
3. Partial parse: keep typed costs/effects; store `Unknown` only on the failing instruction arm → leftover / not closedOk.
4. Decompile: emit instructions **after** the effect sentence (602.1 order).
5. Patterns: `mana_ability`, `activated_generic`, and transform activated lines that today Unknown on activate-only.

## §5 Testing

| Layer | What |
|-------|------|
| Unit IR | serde round-trip `ActivationInstructions`, `Frequency`, compositional `Condition` |
| Compile | land template; Baxter; as sorcery; during your turn; once each turn |
| Decompile | order and wording match Oracle (normalize) |
| Closed | Dark Fortress–class land `closedOk` when rest of card typed |
| Regression | `cargo test -p mtg-compiler`; MSH baseline not dropped for unrelated cards |

## Success criteria

- [ ] No whole-ability `Unknown` solely because of wave-1 `Activate only…` templates
- [ ] Five MSH “entered this turn or basic land” mana abilities compile with typed `activation.only_if`
- [ ] `ActivationTiming` / `FreqWindow` reuse `Speed` / `StepOrPhase` / `TurnWhose` (no parallel enums)
- [ ] Decompile places activation instructions after the effect
- [ ] Unit + package tests green; closedOk on those lands when other lines already close

## Implementation notes

- Prefer new module `ir/activation.rs` (timing + frequency) and expand `ir/condition.rs`.
- `can_emit_ability` must accept typed `activation` arms it can emit; unknown arms fail emit like other Unknown nodes.
- Do not put activate-only English into `AddMana.mana` (already split; keep clean).
