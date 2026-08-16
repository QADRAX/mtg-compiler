# Task 1 Report — Typed replacement IR

## Status

DONE

## Implementation

- Added `ReplacementEvent` with typed `EntersBattlefield { who: EventSubject }` and `Unknown` variants.
- Added `ReplacementChoice` with `Color`, `CreatureType { type_name }`, and `Unknown` variants.
- Changed `Ability::ReplacementEffect.when` from `String` to `ReplacementEvent`.
- Added optional `choices: Vec<ReplacementChoice>` serde output, omitted when empty.
- Added `Ability::enters_tapped_replacement` and `Ability::enters_with_counters_replacement` helpers.
- Migrated enters-tapped and enters-with-counters peels, decompile construction/matching, and all MSH golden replacement fields.
- Updated fixture-status traversal to inspect typed replacement events and their event subjects.
- Kept `IR_VERSION` at `0.7.0`; the version bump remains Task 4.

## TDD evidence

The prescribed serde tests were added first. The focused RED run failed with the expected missing `ReplacementEvent`, `ReplacementChoice`, and `choices` compiler errors. After implementing the IR and migrations, both focused tests passed.

## Verification

- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml enters_battlefield_replacement_roundtrips -- --nocapture` — 1 passed.
- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml replacement_choice_color_roundtrips -- --nocapture` — 1 passed.
- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml` — 305 passed, 0 failed.
- `cargo check -p mtg-compiler --manifest-path packages/rs/Cargo.toml` — passed.
- Searches found no remaining Rust `when: "enters".into()`, `when == "enters"`, or fixture `"when": "enters"` values.
- IDE lint check reported no errors.

## Self-review

- Confirmed the replacement predicate is a dedicated type rather than `TriggerPred`.
- Confirmed empty choices are omitted from JSON and round-trip correctly.
- Confirmed `ReplacementEvent::Unknown` does not match an English-emitting decompile arm.
- Confirmed unrelated scope (IR version, AddMana, UseLine, modal, Bullseye, and M.O.D.O.K. static behavior) was not changed.
- Confirmed pre-existing unrelated working-tree files were not staged or modified by this task.

## Concerns

None.

## Important review fixes

- Restricted replacement English emission to empty `choices` and a source event subject; unsupported typed semantics now return `None`.
- Added negative emit tests for non-empty choices and a non-source subject.
- Updated fixture-status traversal so `ReplacementChoice::Unknown` records the `"unknown"` leftover, with a focused classification test.
- RED: `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml` — 305 passed, 3 expected failures.
- Focused GREEN: `does_not_emit_replacement` — 2 passed; `replacement_unknown_choice_is_skip` — 1 passed.
- Full GREEN: `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml` — 308 passed, 0 failed.
- IDE lint check reported no errors in the changed Rust files.
