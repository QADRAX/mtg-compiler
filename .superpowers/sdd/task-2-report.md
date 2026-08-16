# Task 2 Report — IR + peels/emit: typed `UseLine`

## Status

DONE_WITH_CONCERNS

## Implementation

- Added typed `UseMechanism::{Flashback, BasicLandcycling, Unknown}`.
- Changed both `UseLine` variants to hold `UseMechanism`, `CostCombo`, and `Zone`.
- Added typed flashback and basic-landcycling constructors with fixed source zones.
- Migrated both compile peels to wrap parsed mana in `CostCombo::mana`.
- Added typed decompile emission through the existing cost-combo emitter.
- Kept `IR_VERSION` at `0.8.0`; fixtures and schema were intentionally not migrated.

## TDD evidence

- RED: `flashback_useline_roundtrips` failed because `CostCombo` did not satisfy the legacy `Into<String>` constructor.
- GREEN: focused `flashback` run passed 2 tests, including typed JSON roundtrip and full-card decompile roundtrip.

## Verification

- `cargo check -p mtg-compiler --manifest-path packages/rs/Cargo.toml` — passed.
- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml flashback -- --nocapture` — 2 passed.
- Full library suite — 314 passed, 1 failed.
- The sole full-suite failure is the expected stale `decoy-ploy` ModalChoose golden from Task 1/Task 5.
- IDE lint check on changed files — no errors.

## Scope review

- No ModalChoose rework, IR bump, fixture/schema migration, `at_next_end_step`, `ResolutionKind`, Bullseye, or AddMana changes.
- Pre-existing reports and untracked planning/specification documents were left unstaged.

## Concerns

- Golden fixtures and the `UseLine` schema still describe the legacy representation; Task 5 is expected to migrate them.
- Repository-wide formatting has pre-existing drift, so only scoped source lines were changed.
