# Task 2 Report — X6 Resolution on Abilities + CR 605 Heuristic

Status: DONE_WITH_CONCERNS

## Implemented

- Added `resolution: ResolutionKind` to spell, activated, triggered, static, and replacement abilities.
- Preserved compact JSON defaults: stack resolution is omitted for spell/activated/triggered abilities; static-continuous resolution is omitted for static/replacement abilities.
- Added `compile/resolution.rs` with the CR 605 mana-ability heuristic.
- Classified dedicated mana patterns as `ManaAbility` and generic activated abilities through the heuristic.
- Updated all ability constructors and exhaustive patterns so the crate compiles.
- Added serialization and parser classification tests.

## Verification

- `cargo check -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml`
  - PASS
- Targeted resolution tests:
  - `activated_mana_ability_serializes_resolution` — PASS
  - `static_default_resolution_is_omitted` — PASS
  - `activated_draw_uses_the_stack` — PASS
  - `parses_basic_mana` — PASS
- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml -- --nocapture`
  - 344 PASS, 1 FAIL
  - The sole failure is `golden_harnesses_compile_equal_game_line`: expected goldens omit the newly emitted `"resolution": "mana_ability"` field.

## Concerns

- Golden fixtures remain stale until Task 3 promotes the new IR shape and bumps `irVersion`, as explicitly deferred by the task brief.
- No golden fixtures or `irVersion` values were changed.
# Task 2 Report: Emit SpendRestriction

## Status

IMPLEMENTED — focused tests pass; full library suite is blocked by the pending Wave E fixture migration.

## Commit

- `bd1f788 feat(emit): reconstruct SpendRestriction English`

## Results

- Added honest English emission for `SpendRestriction::CastSpell`, `ActivateAbility`, and `Or`.
- Preserved corpus wording for Avengers Tower, Ronin, Hydraulic Helper, and creature-source activation restrictions.
- `Unknown`, unsupported activation keywords, empty `Or`, and simultaneous `spendOnly`/`cantSpendTo` return `None`.
- Integrated emitted restrictions into `emit_add_mana` for both “Spend this mana only to …” and “This mana can't be spent to …”.

## TDD

### RED

- Added the four brief-required tests before production changes.
- `emit_avengers_tower_spend` failed as expected: actual `None`, expected reconstructed restriction English.

### GREEN

- Implemented `emit_spend_restriction`, the arm emitter, and `emit_add_mana` integration.
- Fresh focused run: Avengers Tower, Ronin, Hydraulic Helper, and unknown-restriction tests all passed.

## Tests

- Focused emit tests: 4 passed, 0 failed.
- Full library suite: 332 passed, 1 failed.
- IDE diagnostics on both edited files: no errors.

## Concerns

- `golden_harnesses_compile_equal_game_line` still expects Avengers Tower's old string `spendOnly`, while Task 1 now compiles the typed object. Updating/promoting Wave E fixture goldens is outside Task 2.
- Workspace-wide `cargo fmt --check` is not clean because the branch contains broad pre-existing formatting drift; Task 2's newly added sections were aligned with rustfmt output.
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

## Review fixes

- **P1 fixed:** `compile_multiface` already aggregated face use lines before Task 2, but parent commit `51c0073` did not emit use lines during decompile. Task 2 commit `cd66ff0` added the graph-wide emit loop, introducing the duplication. `UseLine` now carries an optional `faceIndex`; multiface compile assigns it and multiface decompile emits only the matching face's use lines. A two-face regression verifies flashback appears only on its source face.
- **P2 fixed:** added basic-landcycling constructor JSON round-trip coverage and a typed decompile assertion for `Basic landcycling {2}`.
- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml use_line -- --nocapture` — 5 passed.
- `cargo check -p mtg-compiler --manifest-path packages/rs/Cargo.toml` — passed.
- Full library suite — 317 passed, 1 failed. The sole failure remains the pre-existing stale `decoy-ploy` ModalChoose golden assigned to Task 5.
- IDE lint check on changed Rust files — no errors.
- No IR version bump, fixture/schema promotion, `at_next_end_step`, or `ResolutionKind` changes.

## Important review fix: honest SpendRestriction emission

- Tightened `emit_spend_arm` to emit only the six canonical corpus filter shapes: artifact, nonartifact, Hero, Villain, Equipment, and creature-source restrictions.
- All canonical shapes now require the exact object kind and characteristic fields, with no zone, context, selection, `anyOf`, or other characteristic constraints.
- Equip emission now additionally requires the default empty `source_filter`; constrained equip sources return `None`.
- Removed generic `np_filter` fallback emission for typed spend restrictions so unsupported or enriched filters cannot silently lose constraints.
- Added negative coverage for extra types, subtypes, `notTypes`, context, selection, `anyOf`, and non-empty equip source filters.

### Review-fix TDD evidence

- RED: `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml emit_spend_ -- --nocapture` — 3 failed as expected before the fix.
- GREEN: the same command — 3 passed after canonical-shape matching was added.

### Review-fix verification

- Focused Task 2 emit tests (the four original tests plus three new negative tests, run individually in a PowerShell loop) — 7 passed, 0 failed.
- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml spend -- --nocapture` — 14 passed, 0 failed.
- IDE diagnostics on both edited Rust files — no errors.
- `rustfmt --check` remains blocked by broad pre-existing formatting drift in both files; the review-fix sections themselves follow rustfmt layout.
