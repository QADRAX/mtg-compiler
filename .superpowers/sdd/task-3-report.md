# Task 3 Report — IR 0.9.1 + MSH promotion

## Status

COMPLETE

## Release and baseline

- Bumped Rust `IR_VERSION` and the GameLine schema const/description to `0.9.1`.
- Promoted MSH with the release CLI.
- Baseline passed at `closedOk=115`, `goldenCount=116`.
- This is a +2 ratchet from the Wave E1 baseline (`closedOk=113`, `goldenCount=114`).
- Promotion refreshed 114 MSH goldens; the remaining 67 fixtures were mechanically version-bumped.
- All 181 checked-in `fixtures/cards/**/game-line.json` files now declare `irVersion: 0.9.1`.

## Spot-checks

- **M.O.D.O.K.:** “Designed Only for Killing” is a typed `static_ability` containing `modify_pt`; its filter has `"controller": "opponents"`. The fixture has no Unknown node or diagnostic for that paragraph.
- **Mana resolution:** A.I.M. Labs’ `{T}: Add {U} or {B}` ability emits `"resolution": "mana_ability"`.
- **Default stack resolution:** M.O.D.O.K.’s non-mana activated “Mental Organism” ability omits `resolution`, preserving the `UsesStack` default.
- **Opponents controller:** M.O.D.O.K.’s creature filter serializes `"controller": "opponents"`.

## Verification

- Pre-promotion full library run: 343 passed, 2 failed as expected on stale 0.9.0/pre-promotion fixtures.
- Release build: passed.
- `promote-set msh`: passed (`honestOk=115`, `promoted=114`, `goldenCount=116`).
- `check-baseline msh`: passed with live values matching the new pin (`closedOk=115`, `goldenCount=116`).
- Final full library suite: 345 passed, 0 failed.
- Final fixture audit: 181 total, 0 with a version other than `0.9.1`.
- IDE diagnostics reported no errors in the edited source, schema, or documentation files.

## Documentation

- Marked the Wave E2 design Shipped.
- Updated the IR 1.0 roadmap with the E2 `0.9.1` release, closed opponents-control H6 slice, closed X6 ability rollout, and remaining E3+ scope.

## Concerns

- None at implementation time. Unrelated objectref, grammatical-gender, and trigger-shell plans/specs remain outside this task and must not be staged.
