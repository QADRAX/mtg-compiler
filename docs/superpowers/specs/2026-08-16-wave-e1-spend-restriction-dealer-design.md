# Wave E1 — SpendRestriction (C5) + empty dealer → Source (H5)

**Date:** 2026-08-16  
**Status:** Draft  
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) **Wave E** split — this slice is **E1** (`irVersion` **0.8.1 → 0.9.0**)  
**Branch:** `wave-e`  
**Approach:** Parallel C5 + H5 in one bump. Typed `SpendRestriction` on `AddMana`; keep `mana: String` until Wave F (M4). Remap empty damage dealers to `ObjectRef::Source`. No English left in those graph fields.

## Problem

After Wave D, two Wave E smells remain highly visible in MSH goldens:

| Smell | Current | Target |
|-------|---------|--------|
| **C5** | `AddMana.spend_only` / `cant_spend_to: Option<String>` | Typed `SpendRestriction` |
| **H5** | `Damage.dealer: Filter {}` (empty) standing in for the ability source | `ObjectRef::Source` |

**C5 corpus (string fields today):**

| Card | Field | English |
|------|-------|---------|
| Castle Doom | `spendOnly` | cast an artifact spell |
| Avengers Tower | `spendOnly` | cast a Hero spell or to activate an ability of a Hero source |
| Villainous Hideout | `spendOnly` | cast a Villain spell or to activate an ability of a Villain source |
| Ronin, Shadow Stalker | `spendOnly` | cast Equipment spells or activate equip abilities |
| Shang-Chi, Master of Kung Fu | `spendOnly` | activate abilities of creature sources |
| Hydraulic Helper | `cantSpendTo` | cast a nonartifact spell |

**H5 corpus (empty filter dealers):** Bullseye activated damage; Hawkeye Explosive mode; other MSH damage lines that still emit `dealer: { kind: filter, filter: {} }` when the dealer is the source. (Bullseye’s *other* damage line may already be Source after earlier waves — E1 still remaps any remaining empties.)

## Goal

IR **0.9.0** such that:

1. `AddMana` has no free-string spend restrictions — only `Option<SpendRestriction>`
2. Empty `Filter {}` damage dealers are remapped to `Source` at compile (honesty family)
3. MSH promote + **full fixture `irVersion` bump** (D1 lesson) + baseline
4. closedOk **113** or documented drop with cause

## Non-goals (E1)

| Item | Owner |
|------|--------|
| Mana AST / `mana: String` → structured (M4) | **F** |
| H3 CopySpec nested abilities | **E2+** |
| H4 KeywordAction reduction | **E2+** |
| H6 M.O.D.O.K. opponents-control static | **E2+** |
| X2 prevention (615); X4 link groups (607) | **E2+** |
| X1 `functionsIn` on abilities; X6 `ResolutionKind` on abilities | **E2+** |
| Ability-word pollution into keywords (Hawkeye leftover) | Later |
| Incomplete pay-N-up-to-three-times / When you do frames | Later |

## Wave E split (locked)

| Slice | Scope | IR |
|-------|--------|-----|
| **E1** (this spec) | C5 SpendRestriction + H5 empty dealer → Source | **0.9.0** |
| **E2+** | H3, H4, H6, X2, X4, (X1), finish X6 on abilities | **0.9.1+** as sized |

## Locked decisions

| Decision | Choice |
|----------|--------|
| Packaging | **E1** = C5 + H5 first; rest deferred |
| C5 depth | Compositional `SpendRestriction`; **keep `mana: String`** until F |
| IR bump | E1 → **0.9.0**; E2+ = 0.9.1+ |
| Approach | Parallel C5 + H5 in one bump |

## IR shapes

### SpendRestriction (C5)

```text
Effect::AddMana {
  mana: String,                           // unchanged until Wave F
  spend_only: Option<SpendRestriction>,
  cant_spend_to: Option<SpendRestriction>,
}

enum SpendRestriction {
  CastSpell { filter: ObjectFilter },
  ActivateAbility {
    source_filter: ObjectFilter,
    /// e.g. "equip" for “activate equip abilities”
    keyword: Option<String>,
  },
  Or(Vec<SpendRestriction>),
  Unknown(String),
}
```

Serde: same snake_case / camelCase conventions as peer effect fields (`spendOnly`, `cantSpendTo`).

**Honest phrase → typed map:**

| Phrase | Shape |
|--------|--------|
| cast an artifact spell | `CastSpell` — types include artifact |
| cast a Hero / Villain spell | `CastSpell` — subtypes Hero / Villain |
| cast Equipment spells | `CastSpell` — subtypes Equipment |
| activate an ability of a Hero / Villain source | `ActivateAbility` — matching source filter |
| activate abilities of creature sources | `ActivateAbility` — creature source filter |
| activate equip abilities | `ActivateAbility { keyword: Some("equip"), … }` |
| cast … or (to) activate … | `Or([…])` |
| cast a nonartifact spell (`cantSpendTo`) | `CastSpell` — nonartifact filter |
| anything else | `Unknown(original peel string)` |

### Empty dealer → Source (H5)

No new IR type. Compile postprocess (same family as connive / self-source remaps):

- If `Damage.dealer` is `Filter` with an **empty** `ObjectFilter` → set `ObjectRef::Source`
- Do **not** invent filters for non-empty dealers; leave real filters alone

## Compile

| Peel / site | Change |
|-------------|--------|
| `mana_ability::split_mana_spend` (and any twin in `effect_text`) | After peeling text after “spend this mana only to” / “this mana can't be spent to”, parse into `SpendRestriction` instead of `String` |
| New spend-restriction parser (small, corpus-driven) | Map phrases above → typed variants; else `Unknown` |
| Damage / effect postprocess | Empty dealer filter → `Source` |
| Schema + package version | **0.9.0** |

## Emit

| Graph | English |
|-------|---------|
| `spend_only: Some(r)` | “Spend this mana only to …” + restriction English |
| `cant_spend_to: Some(r)` | “This mana can't be spent to …” + restriction English |
| `CastSpell` | NP filter emit (“cast a Hero spell”, “cast an artifact spell”, …) |
| `ActivateAbility` | “activate an ability of a … source” / “activate abilities of … sources” / “activate equip abilities” |
| `Or` | Join arms with “or” / “or to” matching corpus fidelity where practical |
| `Unknown` | Emit `None` (honesty) — do not round-trip opaque string as typed success |
| `dealer: Source` | Existing Source emit path (no new English) |

## Tests

1. Serde roundtrips for `SpendRestriction` variants and `AddMana` with both optional fields  
2. Compile units: each corpus phrase in the map; empty dealer → Source  
3. Emit units: Avengers Tower, Ronin, Hydraulic Helper (and Castle Doom / Shang-Chi as needed)  
4. Full lib suite  
5. Release build → `promote-set msh` → `check-baseline msh`  
6. **Bump every** `fixtures/cards/**/game-line.json` `irVersion` to `0.9.0` (not only honest MSH)

## Acceptance

1. Zero string `spendOnly` / `cantSpendTo` in goldens  
2. Zero empty `Filter {}` dealers on the H5 corpus cards (Source instead)  
3. `irVersion` / schema **0.9.0** on **all** fixtures  
4. closedOk **113** or documented drop  
5. Roadmap: C5 + H5 marked done for E1; E2+ remains open for H3/H4/H6/X2/X4/(X1)/X6-abilities  

## Out of scope reminders

- Do not migrate `mana: String` to an AST  
- Do not fix M.O.D.O.K. static continuous (H6)  
- Do not put `ResolutionKind` on abilities yet  
- Do not invent prevention / link-group IR beyond existing stubs  

## Spec coverage

| Smell / gap | E1 |
|-------------|-----|
| C5 AddMana spend strings | Yes |
| H5 empty Filter dealers → Source | Yes |
| M4 mana AST | No → F |
| H3 / H4 / H6 | No → E2+ |
| X2 / X4 / X1 / X6 abilities | No → E2+ |
