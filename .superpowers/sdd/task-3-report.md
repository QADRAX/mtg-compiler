# Task 3 Report — Delete `at_next_end_step` → `DelayedTrigger`

## Status

DONE_WITH_CONCERNS

## Implementation

- Removed the end-step boolean from `Effect::ReturnToBattlefield`.
- Parsed end-step return wording as `DelayedTrigger` with `TriggerPred::at(Instant::next_end_step())`.
- Emitted delayed returns with the original trailing end-step clause.
- Preserved sentence joining for exile followed by a delayed return.
- Migrated the Wiccan and S.H.I.E.L.D. Flying Car golden graphs to the typed delayed trigger.
- Kept `IR_VERSION` at `0.8.0`.

## TDD evidence

- RED: the new emitter test failed to compile because the legacy boolean was still required.
- GREEN: delayed-return parse, emit, and exile/join tests all pass (3 tests).

## Verification

- Full library suite: 318 passed, 1 failed before the final join test was added.
- The sole failure is the pre-existing stale `decoy-ploy` ModalChoose golden assigned to Task 5.
- Focused delayed-return tests: 3 passed.
- `git diff --check`: passed.
- IDE lint check on changed Rust files: no errors.
- Zero `at_next_end_step` / `atNextEndStep` matches under `packages/` and `fixtures/`.

## Scope review

- No IR 0.8.1 bump or promotion.
- No Modal, UseLine, ResolutionKind, Bullseye dealer, or AddMana changes.
- Pre-existing reports and untracked planning/specification documents were left unstaged.

## Concerns

- The full suite remains blocked only by the unrelated stale `decoy-ploy` golden.
# Task 3 Report: Emit — match typed `when`

## Status

DONE

## Commit

- `15803cc test(decompile): cover typed replacement event emit`

## Changes

- Verified the existing emit arms match only typed
  `ReplacementEvent::EntersBattlefield` events with the source subject and empty
  replacement choices.
- Added explicit coverage proving `ReplacementEvent::Unknown` does not emit.
- Added positive typed enters-with-counter coverage for the existing Captain
  America wording.
- Confirmed existing tests cover typed enters-tapped English and non-empty
  choices returning `None`.
- No production change was required.

## Verification

- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml -- decompile::wording -- --nocapture`
  — 46 passed, 0 failed.
- `git diff --cached --check` passed before commit.
- IDE lint diagnostics reported no errors in the changed test file.
- Search found no legacy `when: "enters"` construction in the wording tests.

## Constraints

- No IR bump or fixture promotion.
- No Bullseye, `AddMana`, or `UseLine` changes.
- Unrelated working-tree changes were left untouched.

## Concerns

- Workspace-wide `cargo fmt --check` remains non-zero because of pre-existing
  formatting drift across many files; the only rustfmt suggestion in the added
  test was applied before commit.
