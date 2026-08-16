# Task 4 Report — IR 0.9.0 + promote MSH

## Status

DONE

## Commit

- `1d83cc3 feat(ir): 0.9.0 SpendRestriction + Source dealers; promote MSH`

## Results

- Bumped the Rust IR constant and JSON Schema contract to `0.9.0`.
- Release build passed.
- `promote-set msh` found `honestOk=113`, promoted 112 set fixtures, and retained `goldenCount=114`.
- Mechanically bumped the 69 fixtures skipped by promotion. All 181 `fixtures/cards/**/game-line.json` files now declare `irVersion: 0.9.0`; remaining `0.8.1` count is zero.
- Explicitly refreshed non-honest Ronin, Shang-Chi, Villainous Hideout, and Hawkeye fixtures without changing their golden status.
- `check-baseline msh` passed: pin and live both report `closedOk=113`, `goldenCount=114`.
- Full library suite passed: 339 passed, 0 failed.
- Marked the E1 design Shipped and recorded C5 + H5 as shipped in the roadmap; H3/H4/H6/X2/X4/remaining X1/X6-abilities remain in E2+.

## Spot-checks

- Avengers Tower and Ronin use typed `spendOnly.kind = "or"`.
- Castle Doom uses typed `spendOnly.kind = "cast_spell"`.
- Shang-Chi uses typed `spendOnly.kind = "activate_ability"`.
- Villainous Hideout uses typed `spendOnly.kind = "or"`.
- Hydraulic Helper uses typed `cantSpendTo.kind = "cast_spell"` with a nonartifact filter.
- Bullseye's activated damage and Hawkeye's Explosive mode use `dealer.kind = "source"`.
- Corpus audits found zero string-valued `spendOnly` / `cantSpendTo` fields and zero empty-filter damage dealers.

## Concerns

- None. The baseline held at the required 113.
- Unrelated Task 1 report edits and untracked objectref/gender/trigger-shell docs were not staged or committed.

## Final-review fix (E1 js tree)

- `game-line-md.mjs` now renders typed `spendOnly` / `cantSpendTo` as `kind=<variant>` plus a short filter summary instead of `[object Object]`.
- Commit: `fix(js): render typed SpendRestriction in game-line markdown`
- Verified via Node smoke check on Castle Doom, Avengers Tower, and Hydraulic Helper fixtures; no `[object Object]` in tree output. Legacy string restrictions still render quoted.
