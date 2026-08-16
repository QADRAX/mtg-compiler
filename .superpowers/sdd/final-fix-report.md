# Wave E2 Final Review Fix Report

## Status

COMPLETE

## Important fixes

- Documented Training Regimen's E2 `closedOk` gain as a known-dirty NP `"with ..."` keyword smuggle. The roadmap now assigns replacement of `"+1/+1_counters_on_them"` with typed counter placement to E3+ / F.
- Updated the dedicated mana-ability compiler to obtain its `ResolutionKind` from `activated_resolution(Some(&costs), Some(&effects))`, keeping CR 605 classification in one helper.
- Left Opponents / M.O.D.O.K. behavior unchanged.

## Verification

- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml`: passed, 345 tests; 0 failed.
- IDE diagnostics: no errors in the edited Rust or roadmap files.
- `git diff --check`: passed.

## Release

No fixtures or generated goldens changed, so no release promotion or baseline update was needed.
