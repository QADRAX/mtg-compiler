# Task 5 Report — CP4 saga / trigger / modal peels

## Status

DONE

## Summary

- Typed saga Source as `this Saga`, creatures-you-control pump Filters, fight subjects, and he/she-connive payoffs under existing IR.
- Honest emit: legendary ETB connive uses named host + pronoun; nonlegendary stays `When this {noun} enters, it connives.`
- Parked Armor Wars I/III, `QuantitySpec::Each`, double P/T, remove-counter, nested copy, and remaining saga/modal bodies.

## Measurement

- CP3: `closedOk=123`, `goldenCount=114`.
- CP4: `closedOk=129`, `goldenCount=114`.
- Delta: **+6 closedOk**.
- Gap deltas vs CP0: `gap.saga_chapter` 10 → **9**; `gap.trigger_when` 11 → **8**; `gap.trigger_whenever` 10 → **6**; `gap.modal_choose` 6 → **6**.
- Artifacts: `reports/msh-closed-2026-08-16-e3-growth-cp4/`.
- Pointer report: `docs/superpowers/reports/msh-e3-growth-cp4-2026-08-16.md`.

## Newly closable

- Avengers: Under Siege
- Black Panther, Vanguard
- Go Nuts!
- Kang, Temporal Tyrant
- Madame Masque
- Hire a Crew (bonus from creatures-you-control pump)

## 0.12 parks

- Armor Wars I — optional draw-for-each + opponents draw (`DrawCards` who/optional)
- Armor Wars III — greatest mana value among artifacts (`GreatestAmong` / `XDef`)
- Political Triumph / Origin III — put a counter on each creature (`QuantitySpec::Each`)
- Remaining sagas — Origin of the Avengers, Coming of Galactus, Super Hero Civil War, World War Hulk
- Epic Fight / Hulk Smash / Atlantis Attacks — modal mode bodies (double P/T, teamwork)
- Mister Hyde mode 2 — remove a counter
- Nested copy (H3)

## Verification

- Starter tests failed on `this enchantment` vs `this Saga` / empty creatures-you-control Filter / `Fight target` emit / `it connives` vs `he`/`she connives`, then passed after the peels.
- Full library suite: **406 passed**, 0 failed.
- Release CLI build passed.
- `check-baseline msh`: pin 113/114, live **129/114**; passed (live above pin is expected mid-wave).
- Corpus: 281 cards, `closedOk=129`, `typedRatioAvg=0.783`, no raw/opaque smuggles.

## Scope

- No promote-set, baseline ratchet, schema change, or IR version bump.
- Did not stage unrelated `.superpowers/sdd/task-1-report.md`.
- Armor Wars I/III left untyped rather than smuggling new IR.
