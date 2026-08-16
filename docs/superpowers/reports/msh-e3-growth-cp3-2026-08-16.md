# MSH E3 growth CP3 — activated peels

**Date:** 2026-08-16
**Branch:** `wave-e3-growth`
**IR:** `0.10.0` (unchanged)
**Artifacts:** `reports/msh-closed-2026-08-16-e3-growth-cp3/`

## Result

| Metric | CP2 | CP3 | Delta |
|---|---:|---:|---:|
| closedOk | 118 | **123** | **+5** |
| goldenCount (live) | 114 | **114** | 0 |
| `gap.activated` | 13 | **9** | **-4** |

`check-baseline msh` passed with pin `closedOk=113`, `goldenCount=114` and live `closedOk=123`, `goldenCount=114`. No promote or baseline ratchet was run.

## Peels landed

1. **Agent Phil Coulson:** `{T}: Put a +1/+1 counter on each other Hero you control.` `parse_object_ref_on` now runs `np::parse` for `each `/`all ` instead of empty `filter_text`.
2. **Villainous Hideout:** `{3}, {T}: Target Villain you control connives. Activate only as a sorcery.` Connive subjects use `subject_object_ref`; named hosts still remap via `fix_connive_source_name_refs`.
3. **Crowd of True Believers:** `{T}: Target creature you control that's attacking alone gets +1/+0 until end of turn. You gain 1 life.` NP strips ` that's …` before controller suffixes; emit uses postfix `that's {status}`.
4. **Rick Jones, Destined Sidekick:** `{3}, {T}: Mill four cards. You may put a Hero or enchantment card from among those cards into your hand.` `PutFromAmong` to hand, mill 2–5 as words, `Hero or enchantment card` as `any_of` with parent `kind: Card`.

Bonus close from peel 1: **Monica Rambeau // Photon, Living Light** (`put a +1/+1 counter on each other creature you control`).

The CP stopped at remaining activated templates that need new IR (copy / become-copy / X mana / ability-cost reduction).

## 0.12 parks

- Echo / Scientist Supreme — copy target activated or triggered ability (H3)
- Shuri, Wakandan Inventor — artifact becomes a copy (H3)
- Doc Samson — `Add X mana … where X is NAME's power` (`AddMana` has no XDef)
- Iron Man Armor — `If this Equipment isn't a creature, it becomes…` plus quoted ability
- Arnim Zola — tapped token plus graveyard-count activate-only
- Iron Lad — reveal top; if artifact, draw (no “is type” CondPred)
- Raft Security Officer — tap plus “this ability costs less if…” (no ability-cost-reduction IR)
- Loki Laufeyson — delayed “when you next cast” plus copy spell
- Powerful Broker — for each kind of counter

## Verification

- Focused red/green tests covered each peel plus closedOk for Coulson, Hideout, Crowd, and Rick Jones.
- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml`: **396 passed**.
- Release CLI build passed.
- Corpus: 281 cards, `closedOk=123`, `typedRatioAvg=0.779`, no raw/opaque smuggles.
