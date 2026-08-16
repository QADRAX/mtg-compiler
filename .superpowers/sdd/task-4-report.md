# Task 4 Report: IR 0.8.0 + promote MSH

## Status

DONE

## Commit

- `dd20f19 feat(ir): 0.8.0 typed ReplacementEvent; promote MSH`

## Results

- Bumped the Rust IR constant and JSON Schema contract to `0.8.0`.
- Release build passed; `promote-set msh` promoted 112 cards.
- Baseline passed with `closedOk=113` and `goldenCount=114`.
- Pym Technologies spot-check has typed `when.kind = "enters_battlefield"` and no string `"when": "enters"`.
- Regenerated retained Depower/Ronin and core Bonesplitter/Pacifism compile goldens after the version bump.
- Full library suite passed: 312 passed, 0 failed.
- Marked the D1 design Shipped and recorded the D1 exit in the 1.0 roadmap.

## Constraints

- Bullseye dealer semantics are unchanged; its regenerated golden changes only `irVersion`.
- No `AddMana`, `UseLine`, modal, or other D2 behavior was implemented.
- Unrelated working-tree reports and plan/spec files were left untouched.

## Concerns

- None. `closedOk` held at the expected 113.

## Final-review fix (I1)

- Mechanically updated the remaining 65 `fixtures/cards/**/game-line.json` files from `irVersion` `0.7.0` to `0.8.0`; no gameplay shapes changed.
- Remaining fixture `irVersion` `0.7.0` count: 0.
- `check-baseline msh` passed: pin and live both `closedOk=113`, `goldenCount=114`.
- Full library suite passed: 312 passed, 0 failed.
