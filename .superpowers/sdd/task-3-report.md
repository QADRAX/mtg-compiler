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
