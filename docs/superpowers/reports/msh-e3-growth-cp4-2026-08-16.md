# MSH E3 growth CP4 — saga / trigger / modal peels

**Date:** 2026-08-16
**Branch:** `wave-e3-growth`
**IR:** `0.10.0` (unchanged)
**Artifacts:** `reports/msh-closed-2026-08-16-e3-growth-cp4/`

## Result

| Metric | CP3 | CP4 | Delta |
|---|---:|---:|---:|
| closedOk | 123 | **129** | **+6** |
| goldenCount (live) | 114 | **114** | 0 |
| `gap.saga_chapter` (vs CP0) | 10 | **9** | **-1** |
| `gap.trigger_when` (vs CP0) | 11 | **8** | **-3** |
| `gap.trigger_whenever` (vs CP0) | 10 | **6** | **-4** |
| `gap.modal_choose` (vs CP0) | 6 | **6** | 0 |

`check-baseline msh` passed with pin `closedOk=113`, `goldenCount=114` and live `closedOk=129`, `goldenCount=114`. No promote or baseline ratchet was run.

## Peels landed

1. **Avengers: Under Siege:** saga Source emit uses `this Saga` (Saga subtype before enchantment). Chapter II (`This Saga deals 2 damage…`) was already typed.
2. **Black Panther, Vanguard:** `Creatures you control get +1/+1` via `np::parse` Filter (`creatures `/`heroes `/`villains `/`each `/`all `). Modal trigger mode 2 is typed.
3. **Go Nuts!:** fight subject uses `subject_object_ref` so `Target creature you control fights …` emits the subject (not `Fight target …`).
4. **Kang, Temporal Tyrant:** `he connives` — `SOURCE_VERBS` includes `connives`; KeywordAction Source emit uses `source_nominative`.
5. **Madame Masque:** legendary ETB-connive emit is `When {Name} enters, {she/he} connives.` Nonlegendary stays `When this {noun} enters, it connives.`

Bonus close from peel 2: **Hire a Crew** (`then creatures you control get +1/+0 until end of turn`).

Armor Wars starter: chapter II (`Artifact spells you cast this turn cost {1} less`) was already typed. Chapters I and III need new IR (parked).

The CP stopped at remaining saga/trigger/modal templates that need new IR or have no likely additional close.

## 0.12 parks

- Armor Wars I — `You may draw a card for each artifact you control. If you do, each opponent draws a card.` (`DrawCards` has no `who` / optional; `ForEach` emit only covers `DiscardedThisTurn`)
- Armor Wars III — `X` = greatest mana value among artifacts (`XDef` / `GreatestAmong`)
- Political Triumph / Origin of the Avengers III — `put a +1/+1 counter on each creature you control` (no `QuantitySpec::Each`)
- Remaining sagas — Origin of the Avengers, Coming of Galactus, Super Hero Civil War, World War Hulk
- Epic Fight / Hulk Smash / Atlantis Attacks — modal bodies (double P/T, teamwork modes); `gap.modal_choose` still 6
- Mister Hyde mode 2 — remove a counter (no remove-counter IR)
- Nested copy still 0.12

## Verification

- Focused red/green tests covered This Saga emit, creatures-you-control pump, fight subject, he/she-connive, and closedOk for Under Siege, Black Panther, Go Nuts, Kang, and Madame Masque.
- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml`: **406 passed**.
- Release CLI build passed.
- Corpus: 281 cards, `closedOk=129`, `typedRatioAvg=0.783`, no raw/opaque smuggles.
