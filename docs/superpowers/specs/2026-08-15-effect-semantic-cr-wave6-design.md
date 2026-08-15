# Effect semantic CR — Wave 6 (MSH-shaped) — design

**Date:** 2026-08-15  
**Status:** Approved (user: scope 3, approach 1, sections 1–3 OK)  
**Approach:** Tipar GrantAbility + Continuous MSH + Look payoffs (kinds dedicados); Clause fuera  
**Companion:**
- [Effect semantic CR](./2026-08-15-effect-semantic-cr-design.md) — waves 0–5 done; wave 6 outline
- [ObjectMatch waves 3–4](./2026-08-15-objectmatch-waves3-4-design.md) — NP operands
- [ObjectRef anaphora](./2026-08-15-objectref-anaphora-design.md)

## Problem

Wave 5 typed Look/Reveal/Search/Counter verbs. Wave 4 listed Continuous anchors but left `Continuous { text: String }` opaque. MSH still keeps English on:

- `GrantAbility.text` (Iron Fist quoted ability) — still `text: String` + `until_end_of_turn: bool`
- `Continuous.text` (Frozen in Ice, Storm Windrider, Captain Mar-Vell)
- Dig **payoffs** after a typed Look/Reveal (Cosmic Cube may-cast; EMH put-from-among / put-rest GY)
- HERBIE: “put a land from hand onto battlefield tapped” mis-tagged as `Look` instead of a put-onto-battlefield

Honesty can still pass while `parse.keep_text_effect` warns — semantic depth missing.

## Goals

- Tipar anclas MSH de GrantAbility, Continuous, y dig-payoffs **sin** keep-text en esos nodos.
- Reutilizar `Ability[]`, `Duration`, `Condition`, `ObjectRef` / `ObjectFilter`, `np::{parse,emit}`.
- `text` solo residual cuando un subclause no cierra.
- Strip limpia `text` cuando hay estructura.
- Baseline MSH puede moverse; honesty > golden pins.

## Non-goals

- Clause triage profundo / vaciar `Clause` del corpus.
- Radar C (`keep_text_effect` → leftover que tumba honesty).
- Boolean AST general de continuous effects.
- Dig genérico no-MSH / toda la familia “impulse” cast.
- Tipar nombres propios en `GrantAbility.to` (puede residual un release).

## Decision: Approach 1

Three typed fronts in one wave (not Continuous-only-safe subset, not radar-only).

## IR shape

### GrantAbility

Replace string payload:

```rust
GrantAbility {
    to: EffectTo,
    abilities: Vec<Ability>,
    duration: Option<Duration>,
    /// Residual only if quoted body cannot parse.
    text: Option<String>,
}
```

Delete `until_end_of_turn: bool` in favor of `duration: Some(UntilEndOfTurn)`.

**Iron Fist worked example**

Oracle fragment: `Iron Fist gains "{T}: Iron Fist deals damage equal to his power to any other target" until end of turn.`

Targeted shape: `to: This` (or name→This after strip), `duration: UntilEndOfTurn`, one `ActivatedAbility` with tap cost and a `Damage` effect.  
Damage “equal to his power”: **prefer** variable amount via existing `XDef` / characteristic-of-source if Damage already accepts it; **else** nested residual on that Damage/effect only. GrantAbility **must not** keep the full quote as `text`.

### Continuous

```rust
Continuous {
    mods: Vec<ContinuousMod>,
    duration: Option<Duration>,
    condition: Option<Condition>,
    text: Option<String>,
}

enum ContinuousMod {
    LoseAllAbilities { on: ObjectRef },
    CantBecomeUntapped { on: ObjectRef },
    CantAttackYou { who: ObjectFilter },
    CantBlockCreaturesYouControl { who: ObjectFilter },
    CastAsThoughFlash,
}
```

**Frozen in Ice:** two mods on enchanted creature (`LoseAllAbilities` + `CantBecomeUntapped`).  
**Storm Windrider:** `who` = creatures with flying; both cant-attack-you and cant-block-creatures-you-control.  
**Mar-Vell:** `condition` = opponent has cast a spell this turn (`Condition::RawCondition` OK this wave); mod `CastAsThoughFlash`.

Anchors must serialize **without** `text`.

### Dig payoffs → dedicated kinds (not Look/Reveal.text)

Do **not** grow `Look.text` / `Reveal.text` for these. Cosmic dig is **Look**; EMH dig is **Reveal** (wave 5). Payoff siblings:

| Kind | Role |
|------|------|
| `MayCastFromAmong` | Cosmic: optional cast from among them, free, with MV constraint |
| `PutFromAmong` | EMH: put creature card(s) from among them onto battlefield |
| `PutRest` | EMH: rest into graveyard (`zone: Graveyard`); bottom already `PutRestOnBottom` |
| `PutOntoBattlefield` | HERBIE only in this wave: land from hand, optional, tapped — **not** a dig |

Locked shapes:

```rust
MayCastFromAmong {
    optional: bool,                      // true
    without_paying_mana_cost: bool,      // true for Cosmic
    filter: ObjectFilter,                // spell + MV pred when closed
    text: Option<String>,                // residual only for unclosed MV pred
}

PutFromAmong {
    filter: ObjectFilter,                // creature card
    zone: Zone,                          // Battlefield
    optional: bool,
    quantity: Option<QuantitySpec>,      // None / Exactly(1) default may-put-one
}

PutRest {
    zone: Zone,                          // Graveyard for EMH
}

PutOntoBattlefield {
    filter: ObjectFilter,                // land card
    from: Zone,                          // Hand
    optional: bool,                      // true
    tapped: bool,                        // true
}
```

**Cosmic MV ≤ greatest power among attacking creatures you control:** close with `NumPred` on mana value if IR supports that comparison this wave; else leave **only** that constraint in `MayCastFromAmong.text`. Success criterion: no `Look.text` on Cosmic.

**EMH teamwork branch:** base may-put-one is `PutFromAmong`; “any number … instead” under `IfCast` / teamwork may remain keep-text or a second `PutFromAmong` with `quantity: OneOrMore` if it closes cleanly — do not block the wave on perfect teamwork IR.

## Compile / emit

- Stay in `effect_text` / instruction split; payoffs re-enter parsers.
- Quoted grant: strip quotes, parse as ability line(s).
- Continuous: dedicated peels for the three MSH templates (not a general English continuous grammar).
- Dig sequence: `Look`/`Reveal` + count then sibling payoff effects — update `joins.rs`.
- Emit structural; strip clears recoverable text when mods/abilities/payoffs closed.

## Anchors

| Card | Front |
|------|--------|
| Iron Fist, Living Weapon | GrantAbility |
| Frozen in Ice | Continuous |
| Storm Windrider | Continuous |
| Captain Mar-Vell, Space-Born | Continuous |
| Cosmic Cube | Look + MayCastFromAmong + PutRestOnBottom |
| Earth's Mightiest Heroes | Reveal + PutFromAmong + PutRest (+ optional teamwork branch) |
| H.E.R.B.I.E., Scout Unit | PutOntoBattlefield (replace mis-tagged Look) |

Daredevil / Avengers Tower: already typed Look/Reveal where closed; not blocking anchors.

## Honesty / baseline

- Strip clears typed keep-text.
- Do **not** make `keep_text_effect` fail honesty (radar C deferred).
- `check-baseline msh`: pin to live.

## Testing

| Layer | What |
|-------|------|
| Unit | Grant quote; Continuous ×3; MayCast / PutFromAmong / PutRest / PutOntoBattlefield |
| Golden | rewrite anchors |
| Suite | `cargo test -p mtg-compiler` |
| Baseline | `check-baseline msh` |

## Success criteria

- [x] Iron Fist: `abilities[]` present; no `GrantAbility.text`
- [x] Frozen / Storm / Mar-Vell: `mods` (+ condition) without `Continuous.text`
- [x] Cosmic: no `Look.text`; EMH: no `Reveal.text` on dig payoffs; HERBIE: no Look mis-tag
- [x] Strip + round-trip anchors honest
- [x] Tests green; baseline pinned to live

## Risks

| Risk | Mitigation |
|------|------------|
| Variable damage in grant | nested XDef/characteristic or nested residual only |
| Mar-Vell condition | RawCondition OK if flash mod typed |
| Cosmic MV pred | close or residual only on MayCastFromAmong |
| Joins dig | update joins same wave |
| EMH IfCast | dig payoffs typed; IfCast may keep-text |

## Open choices (locked)

1. Scope 3 (Grant + Continuous + Look payoffs) — locked.  
2. Approach 1 (all three typed) — locked.  
3. Dedicated dig-payoff kinds (not inflate Look/Reveal) — locked.  
4. ContinuousMod enum (not free-form effect list) — locked.  
5. Radar C deferred — locked.  
6. Clause out of scope — locked.

## Implementation order (for plan)

See [wave 6 plan](../plans/2026-08-15-effect-semantic-cr-wave6.md).
