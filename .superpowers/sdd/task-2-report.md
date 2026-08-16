# Task 2 Report: Compile peels — typed `when`

## Status

DONE

## Changes

- Strengthened the enters-tapped peel test to assert a typed source
  `ReplacementEvent::EntersBattlefield`, empty choices, and `Effect::EntersTapped`.
- Added a Captain America–style enters-with-counters peel test asserting the same
  typed event and empty choices, plus the typed shield-counter effect.
- Registered the enters-with-counters unit-test module.
- Production peels already used the Task 1 replacement helpers, so no production
  behavior change was needed.

## Verification

- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml enters_tapped -- --nocapture`
  — 3 passed.
- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml enters_with -- --nocapture`
  — 1 passed.
- IDE lint check reported no errors in the changed Rust files.

## Self-review

- Confirmed neither peel writes a string `"enters"`.
- Confirmed both assertions require `ObjectRef::Source` and empty replacement choices.
- Confirmed no IR bump, promotion, Bullseye dealer, `AddMana`, or `UseLine` changes.
- Confirmed unrelated working-tree changes were left untouched.
