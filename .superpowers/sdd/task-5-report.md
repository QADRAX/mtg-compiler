# Task 5 Report — IR 0.8.1 + promote MSH

## Status

DONE

## Results

- Bumped the Rust IR constant and JSON Schema contract to `0.8.1`.
- Followed the required order: release build, `promote-set msh`, then `check-baseline msh`.
- Promotion reported `cards=281`, `honestOk=113`, `promoted=112`, and `goldenCount=114`.
- Baseline pin and live corpus both report `closedOk=113`, `goldenCount=114`; no drop explanation is required.
- Mechanically bumped all 69 fixtures skipped by honest-only promotion from `0.8.0` to `0.8.1`.
- Remaining non-`0.8.1` GameLine fixture count: 0.
- Full library suite passed: 322 passed, 0 failed. The stale Decoy Ploy modal golden cleared after promotion.
- Marked the D2 design shipped and recorded the Wave D2 exit in the 1.0 roadmap.

## Spot checks

- Think Twice has typed `useLines`: `cast_alt`, `flashback`, cost `{2}{U}`, from `graveyard`.
- Murdock's Crusade has a typed `choose` object with `count.kind = one_or_both` and `gate.kind = if_teamwork`.
- Wiccan and S.H.I.E.L.D. Flying Car contain `kind = delayed_trigger` and no `atNextEndStep`.

## Constraints

- Bullseye's activated `dealer: Filter {}` semantics are unchanged; its fixture diff is version-only.
- No `AddMana` migration was made.
- No ability-level `ResolutionKind` was added.
- Existing unrelated reports and untracked plan/spec files were not staged.

## Verification

1. Release CLI build — PASS.
2. `promote-set msh` — PASS.
3. `check-baseline msh` — PASS (`closedOk=113`, `goldenCount=114`).
4. Full `mtg-compiler --lib` tests — PASS (322 passed, 0 failed).
5. Fixture version scan — PASS (0 remaining below/non-`0.8.1`).

## Concerns

None.

## Review fixes

- Regenerated the six stale MSH modal goldens with `write-golden`; every `modal.choose` now uses the typed `ModalChoose` object.
- Regenerated Think Twice so its `cast_alt` use line carries typed `mechanism`, `CostCombo`, and `Zone` values.
- Aligned `game-line.schema.json` with the 0.8.1 `UseLine` variants and typed modal/count/gate/mode structures; targeted schema validation passes for Think Twice and Murdock's Crusade.
- String-valued `modal.choose` fixture count: 0.
- `check-baseline msh` passed (`closedOk=113`, `goldenCount=114`).
- Library tests passed: 322 passed, 0 failed.
