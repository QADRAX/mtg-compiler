# Task 4 Report — CP3 activated peels

## Status

DONE

## Summary

- Typed four activated templates under existing IR: each-other put-counters, targeted connive, attacking-alone pump + gain life, mill + put-from-among into hand.
- Honest emit: NP `that's {status}`, mill words 2–5, `Hero or enchantment card`, `from among those cards into your hand`.
- Parked remaining activated templates that need new IR (H3 copy/become-copy, X mana, ability-cost reduction, delayed next-cast copy).

## Measurement

- CP2: `closedOk=118`, `goldenCount=114`.
- CP3: `closedOk=123`, `goldenCount=114`.
- Delta: **+5 closedOk**; `gap.activated` 13 → **9**.
- Artifacts: `reports/msh-closed-2026-08-16-e3-growth-cp3/`.
- Pointer report: `docs/superpowers/reports/msh-e3-growth-cp3-2026-08-16.md`.

## Newly closable

- Agent Phil Coulson
- Villainous Hideout
- Crowd of True Believers
- Rick Jones, Destined Sidekick
- Monica Rambeau // Photon, Living Light (bonus from each-other NP)

## 0.12 parks

- Echo / Scientist Supreme copy activated/triggered ability (H3)
- Shuri artifact becomes copy (H3)
- Doc Samson Add X mana where X is power
- Iron Man Armor if-becomes + quoted ability
- Arnim Zola tapped token + graveyard-count activate-only
- Iron Lad reveal-if-artifact draw
- Raft Security Officer ability cost reduction
- Loki Laufeyson delayed next-cast copy
- Powerful Broker for each kind of counter

## Verification

- Starter tests failed on empty `each other` Filter / empty connive subject / unparsed `that's attacking alone` / mill put-from-among, then passed after the peels.
- Full library suite: **396 passed**, 0 failed.
- Release CLI build passed.
- `check-baseline msh`: pin 113/114, live **123/114**; passed (live above pin is expected mid-wave).
- Corpus: 281 cards, `closedOk=123`, `typedRatioAvg=0.779`, no raw/opaque smuggles.

## Scope

- No promote-set, baseline ratchet, schema change, or IR version bump.
- Preserved the unrelated modification to `.superpowers/sdd/task-1-report.md`.
- Did not stage unrelated objectref / gender / trigger-shell docs.
- Reverted accidental crate-wide rustfmt from this session; commit is peel files + reports only.
