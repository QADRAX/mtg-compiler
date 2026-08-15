# Effect semantic CR — Wave 5 design (zone verbs)

**Date:** 2026-08-15  
**Status:** Approved (brainstorming A; Look/Reveal split; collapse Search/Return)  
**Parent:** [Effect semantic CR](./2026-08-15-effect-semantic-cr-design.md)

## Scope

| In | Out |
|----|-----|
| Typed `Look`, `Reveal`, `Search`, `CounterSpell` | Nested cast-without-paying (Cosmic Cube payoff) |
| Delete keep-text `LookOrReveal`, `SearchLibrary`, `Return` | Full Continuous / Condition engine |
| Absorb `LookAtTop` → `Look` | Wave 6 GrantAbility nesting |
| Tip `ReturnToBattlefield.what` → `ObjectRef` when closing | Multi-set baseline pins |

**Anchors**

- Look / Reveal / PutRest: `avengers-tower`, `h-e-r-b-i-e-scout-unit`, `cosmic-cube` (look + rest typed; may-cast residual OK)
- Search: `chord-of-calling`, `evolving-wilds`
- Counter: `we-say-thee-nay`
- Migrate any golden still using `look_at_top`

## Locked decisions

1. Approach **A**: separate verb kinds; reuse `PutRestOnBottom`, `ReturnToHand`, `ReturnToBattlefield`.
2. **Look** and **Reveal** are distinct kinds (not `mode` on one kind). Delete `LookOrReveal`.
3. **Collapse** `SearchLibrary` → `Search`; text-only `Return` → `ReturnToHand` / `ReturnToBattlefield` only.
4. Chains are multiple `Effect` nodes (Look + Reveal + PutRestOnBottom), not one dig mega-node.
5. MSH `honestOk` / `goldenCount` must not drop. No `write-golden --all`.

## IR

```rust
// packages/rs/mtg-compiler/src/ir/effect.rs (and optional search_put in same file or ir/zone_action.rs)

/// `look at the top N cards of your library` (absorbs former LookAtTop).
Look {
    zone: Zone,
    count: Option<i64>,   // Some(n) for top N; None only if residual needs it — anchors use Some
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    anytime: bool,        // from LookAtTop
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}

/// `you may reveal a Hero card from among them and put it into your hand`
Reveal {
    filter: ObjectFilter,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    to_hand: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    optional: bool,       // “you may reveal”
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}

pub enum SearchPut {
    Battlefield { #[serde(default)] tapped: bool },
    Hand,
}

Search {
    zone: Zone,
    filter: ObjectFilter,
    put: SearchPut,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    shuffle: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}

CounterSpell {
    filter: ObjectFilter,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}

ReturnToBattlefield {
    what: ObjectRef,      // was String
    tapped: bool,
    at_next_end_step: bool,
}

// Deleted: LookOrReveal, SearchLibrary, Return { text }
// Deleted after migration: LookAtTop
```

### LookAtTop migration

Replace all `LookAtTop { zone, anytime }` with:

```rust
Look { zone, count: None, anytime, text: None }
```

Emit for `count: None` + library may use existing “look at the top card…” / anytime wording from current LookAtTop emitter. Prefer `count: Some(1)` only when oracle says “top card” explicitly as one — match current LookAtTop English.

For Avengers Tower / Cosmic Cube: `count: Some(3)` / `Some(6)`.

## Compile

- `try_look_top` / split instructions: `look at the top N cards of ZONE` → `Look`.
- `you may reveal FILTER from among them and put it into your hand` → `Reveal { optional: true, to_hand: true }`.
- Existing `PutRestOnBottom` parsers unchanged.
- `search your library for FILTER, put it onto the battlefield [tapped], then shuffle` → `Search`.
- `counter …` → `CounterSpell { filter: np::parse(...) }`.
- Return keep-text paths → `ReturnToHand` / `ReturnToBattlefield` only; failure → `Clause`.
- Cosmic Cube “you may cast … without paying” → leave `Clause` or keep-text residual (document; not wave 5 success blocker).

## Decompile / joins

- Structural emit per kind.
- Update `joins.rs` patterns that matched `LookOrReveal` + `PutRestOnBottom` to `Look` / `Reveal`.
- Search emit: `search your library for {filter}, put it onto the battlefield[ tapped], then shuffle`.

## Honest / opaque

| State | Strip | Radar |
|-------|-------|--------|
| Typed close + emit complete | Clear `text` | No |
| Keep-text only | Keep | `parse.keep_text_effect` |

Update `opaque.rs`, `fixture_status.rs`, teamwork completeness for optional `text` on new kinds.

## Testing

- Unit: Avengers Tower look+reveal+bottom; Chord / Evolving Wilds search; We Say Thee Nay counter; LookAtTop migration smoke.
- Golden rewrite only touched slugs (list in implementation plan).
- `cargo test -p mtg-compiler --tests` + `check-baseline msh`.

## Success criteria

- [ ] No `"kind": "look_or_reveal" | "search_library" | "look_at_top"` in rewritten goldens; no text-only `"return"`.
- [ ] Anchors queryable: look count, search filter+put, counter filter.
- [ ] Baseline honestOk / goldenCount unchanged or up.
- [ ] Parent open choice 4 (Look vs Reveal) closed as separate kinds.

## Non-goals

- May-cast-from-looked (Cosmic Cube) typed.
- Search put destinations beyond Battlefield/Hand.
- Wave 6 GrantAbility / Continuous triage.
