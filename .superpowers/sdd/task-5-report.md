# Task 5 — Payoffs CP3
Status: COMPLETE
Commits: `0f6bc6a`, `c0be157`
Scope: typed pump/grant source references plus typed damage to players and filtered targets.
Inventory: Yellowjacket pump+lifelink; Mjölnir target-creature damage; Human Torch/HYDRA target-opponent damage.
Tests: 223/223 library tests pass, including Yellowjacket, Mjölnir, and Bullseye round trips.
Build: release `mtg-compiler` build passes.
Corpus: CP2 107 closed / 174 open → CP3 108 closed / 173 open.
Delta: Yellowjacket newly closed; no closed cards regressed; opaque effects 5 → 0.
IR: no version bump; `TargetFilter.np` is additive and serde-defaulted.
Concern: newly typed damage triggers can remain open due to unrelated conditions, shells, or abilities.
Report: `.superpowers/sdd/task-5-report.md`

## Important finding fix
- Source-named triggered damage dealers are remapped to `ObjectRef::Filter` with `ObjectKind::Source`, including nested `IfYouDo`/`IfCast` effects.
- Damage emission resolves Source-kind dealers through `EmitCtx` and prints the short source name; no new `ObjectRef` variant or IR bump was needed.
- Bullseye now asserts the dealer's typed IR shape, and its golden game line records `"kind": "source"`.
- Verification: `triggered_generic` 23/23 passed; damage-specific 10/10 passed; `--lib` 226/226 passed.

## Target-opponent recipient emission fix
- Damage recipient emission now handles a single printable recipient before the `Recipient::Each` list path, making `TargetOpponent` and `TargetPlayer` reachable while preserving `Each` behavior.
- Human Torch's corpus wording supplies the focused target-opponent round-trip regression.
- Verification: focused Human Torch 1/1 passed; `triggered_generic` 24/24 passed; damage-specific 11/11 passed; `--lib` 227/227 passed.
