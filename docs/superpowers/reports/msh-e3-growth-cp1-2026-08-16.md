# MSH E3 growth CP1 — untyped-effect peels

**Date:** 2026-08-16
**Branch:** `wave-e3-growth`
**IR:** `0.10.0` (unchanged)
**Artifacts:** `reports/msh-closed-2026-08-16-e3-growth-cp1/`

## Result

| Metric | CP0 | CP1 | Delta |
|---|---:|---:|---:|
| closedOk | 113 | **114** | **+1** |
| goldenCount (live) | 114 | **114** | 0 |
| `gap.other` | 122 | **119** | **-3** |
| `untyped effect` | 55 | **53** | **-2** |

`check-baseline msh` passed with pin `closedOk=113`, `goldenCount=114` and live `closedOk=114`, `goldenCount=114`. No promote or baseline ratchet was run.

## Peels landed

1. **Starter replacement:** `Counter target spell unless its controller pays {2}. Counter that spell unless its controller pays {4} instead if this spell was cast using teamwork.` Both effects use existing `CounterSpell` / `IfCast` IR; target-spell emission is now complete. **We Say Thee Nay!** became newly closable.
2. `You draw a card.` Subject-prefixed draw now maps to the existing default-recipient `DrawCards` atom. This types King T'Challa's draw trigger; the card remains open on Black Panther's prevention line.
3. `If you control another Hero, you gain 2 life.` Maps to existing `Conditional(Controls)` plus `GainLife`. Hero in Training's enters trigger was already typed; CP1 typed the conditional payoff. Controls-condition emission now produces English (`you control another Hero`) instead of a null decompile. The card still does not close: remaining gap is `emit_mismatch` from trigger-effect joining (`draw a card, then if you control…`) versus oracle two-sentence form (`draw a card. If you control…`).

The CP stopped at three templates because the next listed candidates were either IR-blocked or single-card/deferred shapes with no likely additional CP1 close.

## 0.12 parks

- Ant-Man's Army — `create a Food token or a Treasure token`: no exclusive `Effect::Or`.
- `Target player draws four cards`: `DrawCards` has no non-default recipient.
- `Attacking creature tokens you control have first strike`: object filters have no positive token predicate.
- `As an additional cost to cast this spell, discard a card or pay {M}`: cast `AdditionalCost` cannot carry an arbitrary `CostCombo::Or`.

Source-discard activated damage/search and the teamwork graveyard selection were deferred, not reclassified as IR parks.

## Verification

- Focused red/green tests covered all three templates, plus `emit_if_you_control_preserves_control_filter` for Controls emission.
- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml`: **372 passed**.
- Release CLI build passed.
- Corpus: 281 cards, `closedOk=114`, `typedRatioAvg=0.754`, no raw/opaque smuggles.
