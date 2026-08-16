# Task 3 Report — CP2 power-up compound peels

## Status

DONE

## Summary

- Typed Power-up compound bodies under existing IR: named-host put-counters, `He fights`, dual counters, grant-keyword lists, and destroy-then-put.
- Nominative Source emit (`He fights` / `He gains`) plus named-host emit (`on Abomination`) so those abilities round-trip.
- Parked remaining Power-up templates that need new IR (ability cost reduction, extra turn, odd/even MV, dig+transform, named token quote, X counters).

## Measurement

- CP1: `closedOk=114`, `goldenCount=114`.
- CP2: `closedOk=118`, `goldenCount=114`.
- Delta: **+4 closedOk**; `gap.power_up` 16 → **7**.
- Artifacts: `reports/msh-closed-2026-08-16-e3-growth-cp2/`.
- Pointer report: `docs/superpowers/reports/msh-e3-growth-cp2-2026-08-16.md`.

## Newly closable

- Abomination, Terrifying Titan
- Captain Marvel, Earth's Protector
- Hercules, Prince of Power
- She-Hulk, Jade Defender

## 0.12 parks

- Hulk static ability-activation cost reduction
- Kang extra turn
- Thanos odd/even mana-value destroy
- Nick Fury look/put-from-among/transform
- White Tiger named legendary token quote
- Stature `Put X` + power-gated unblockable

## Verification

- Starter test failed on empty named-host Filter, then passed after source-name remap + `He fights` → Source.
- Abomination closedOk failed on `Fight …` vs `He fights …`, then passed after nominative fight emit.
- Hercules closedOk failed on accusative grant subject, then passed after nominative `emit_effect_to(Source)`.
- Full library suite: **388 passed**, 0 failed.
- Release CLI build passed.
- `check-baseline msh`: pin 113/114, live **118/114**; passed (live above pin is expected mid-wave).
- Corpus: 281 cards, `closedOk=118`, `typedRatioAvg=0.768`, no raw/opaque smuggles.

## Scope

- No promote-set, baseline ratchet, schema change, or IR version bump.
- Preserved the unrelated modification to `.superpowers/sdd/task-1-report.md`.
- Did not stage unrelated objectref / gender / trigger-shell docs.
