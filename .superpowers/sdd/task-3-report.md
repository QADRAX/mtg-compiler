# Task 3 Report — H5 empty dealer → Source

## Status

DONE_WITH_CONCERNS

## Commit

- `e32386e fix(compile): remap empty damage dealers to Source on activate/modal`

## Implementation

- Exported `triggered_generic::apply_source_refs` as `pub(crate)`.
- Applied source-reference remapping after activated effect parsing and connive fixup.
- Applied source-reference remapping to each modal mode's parsed effects before constructing the mode.
- Added activated Bullseye and modal Hawkeye regression tests.
- Did not change `irVersion`, promotion state, or `SpendRestriction`.

## TDD Evidence

### RED

`cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml becomes_source -- --nocapture`

Result: exit 101; both new tests failed because the damage dealer was an empty `ObjectRef::Filter` instead of `ObjectRef::Source`.

### GREEN

`cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml becomes_source -- --nocapture`

Result: 2 passed, 0 failed.

## Full Library Suite

`cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml`

Result: 337 passed, 1 failed. The sole failure is the pre-existing Avengers Tower golden mismatch: current compilation emits the typed `SpendRestriction` object while its fixture still expects the old string-valued `spendOnly`. This task did not modify `SpendRestriction` or fixtures.

## Checks

- IDE lint check reported no errors in the four changed Rust files.
- Unrelated working-tree reports and plan/spec files were not staged or committed.

## Concerns

- The full library suite remains blocked by the unrelated Avengers Tower `SpendRestriction` golden mismatch.

## Important Review Finding Follow-up

- Added `apply_empty_damage_dealer_source_refs`, which remaps only empty-filter
  `Damage.dealer` references and recurses through `Conditional`, `DelayedTrigger`,
  and `IfCast` effect lists.
- Activated and modal parsing now use the dealer-only helper; triggered parsing
  continues to use the broader `apply_source_refs` behavior.
- Added an activated PutCounters regression proving an empty named recipient
  remains an `ObjectRef::Filter`.

### RED

`cargo test -p mtg-compiler --lib activated_named_counter_recipient_stays_filter -- --nocapture`

Result: exit 101; the new regression failed because the activated counter
recipient was incorrectly remapped to `ObjectRef::Source`.

### GREEN

`cargo test -p mtg-compiler --lib becomes_source -- --nocapture`

Result: 2 passed, 0 failed.

`cargo test -p mtg-compiler --lib activated_named_counter_recipient_stays_filter -- --nocapture`

Result: 1 passed, 0 failed.

`cargo test -p mtg-compiler --lib compile::patterns::activated_generic::tests -- --nocapture`

Result: 6 passed, 0 failed.

### Full Library Suite

`cargo test -p mtg-compiler --lib`

Result: 338 passed, 1 failed. The sole failure remains the pre-existing Avengers
Tower golden mismatch described above.

### Checks

- IDE lint check reported no errors in the four changed Rust files.
- Workspace formatting checks remain blocked by pre-existing formatting drift,
  including in files already modified before this follow-up.
