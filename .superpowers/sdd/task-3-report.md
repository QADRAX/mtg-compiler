# Task 3 Report — IR 0.10.0 + E3a clean close

## Status

DONE_WITH_CONCERNS

## Summary

- Added a compile-path characterization test proving Training Regimen produces `GrantKeyword("trample")` to a creature filter with typed `CounterMatch { counter: "+1/+1", at_least: 1 }`.
- Bumped Rust `IR_VERSION`, the GameLine schema const/description, and all 181 checked-in GameLine fixtures to `0.10.0`.
- Built the release CLI, promoted the MSH corpus, demoted stale pseudo-keyword goldens, and pinned the honest live baseline.
- Marked the E3a design shipped and moved the roadmap's next work to `0.11.0` E3 growth.

## Training Regimen clean close

The promoted Training Regimen golden is closed and contains:

- `context.hasCounter.counter == "+1/+1"`
- `context.hasCounter.atLeast == 1`
- an empty/omitted `characteristics.keywords` list for the subject filter
- no `"+1/+1_counters_on_them"` anywhere in the fixture

The static ability grants real keyword `trample`; the triggered counter-placement ability remains typed.

## Honesty-first baseline result

- Previous E2 pin: `closedOk=115`, `goldenCount=116`.
- E3a live/pin: `closedOk=113`, `goldenCount=114`, cards `281`.
- `promote-set msh`: `honestOk=113`, `promoted=112`, `goldenCount=114`.
- Cruel Alliance was intentionally reopened because `mana_value_3_or_less` is not a CR 702 keyword.
- Murdock's Crusade was intentionally reopened because `toughness_4_or_greater` and `mana_value_4_or_greater` are not CR 702 keywords.
- Both stale goldens were demoted via `compileGolden: false`; no pseudo-keyword smuggle was reintroduced.

## Tests and verification

- Characterization test: 1 passed, 0 failed.
- Pre-promotion library run: 360 passed, 3 failed as expected from the version bump, stale goldens, and Cruel Alliance's former honesty assertion.
- Release CLI build: passed.
- Final library suite: 364 passed, 0 failed.
- Final `check-baseline msh`: pin and live both `closedOk=113`, `goldenCount=114`; passed.
- Fixture version audit: all 181 GameLine fixtures use `0.10.0`; none remain on `0.9.1`.
- Touched Rust files pass direct `rustfmt --check`; IDE diagnostics report no errors.
- Workspace-wide `cargo fmt --all -- --check` still fails on broad pre-existing formatting drift outside Task 3.

## Scope and documentation

- Updated the E3a design status to Shipped (`0.10.0`).
- Updated roadmap status, shipped wave row, baseline history, resolved Training Regimen note, P1/P2 completion, and next wave.
- Preserved unrelated modifications to `.superpowers/sdd/task-1-report.md`.
- Did not stage unrelated trigger-shell, gameplay-objectref, or grammatical-gender plans/specs.

## Concerns

- The intentional honesty correction lowers both baseline counters by two. This is documented and guarded by a test that keeps Cruel Alliance and Murdock's Crusade open until their comparison filters are typed.
- Repository-wide rustfmt drift remains, but all Rust files touched by Task 3 pass direct formatting checks.

## Final review fixes

- Gated parsed `hasCounter` names through the counter catalog after stripping either `a ` or `an `.
- Added regressions rejecting `three +1/+1`, `two or more quest`, and `an oil`; `oil` is not present in `catalogs/counters.json`.
- Preserved the typed Training Regimen / `+1/+1` path and extracted the duplicated counter emit clause.
- TDD evidence: all three new regressions failed before the parser fix, then the NP parser tests passed (40 passed).
- Final library suite: 367 passed, 0 failed.
- Final `check-baseline msh`: pin/live both `closedOk=113`, `goldenCount=114`; passed.
- IDE diagnostics found no errors in the touched Rust files. Direct `rustfmt --check` still reports pre-existing formatting drift in both files; no broad reformat was applied.
