# Task 2 Report — CP1 untyped-effect peels

## Status

DONE

## Summary

- Landed three existing-IR templates: subject-prefixed draw, conditional gain life after `if you control`, and the dual teamwork counter-unless spell.
- Added honest target-spell emission so the already typed counter effect survives the compile soft gate.
- Newly closed **We Say Thee Nay!**; Hero in Training and King T'Challa gained typed effects but remain open on unrelated residuals.
- Parked four candidates that require missing recipient/filter/cost-choice expressivity; did not add new IR or bump `IR_VERSION`.

## TDD evidence

- `you_draw_a_card_uses_default_draw_recipient`: failed as `Unknown`, then passed with `DrawCards { amount: 1 }`.
- `conditional_gain_life_if_you_control_another_hero`: failed as `Unknown`, then passed with `Conditional(Controls)` + `GainLife`.
- `dual_counter_unless_teamwork_spell_closes`: failed with `Untyped` because `CounterSpell(target spell)` was not emit-complete, then passed after the target-spell emitter peel.

## Measurement

- CP0: `closedOk=113`, `goldenCount=114`.
- CP1: `closedOk=114`, `goldenCount=114`.
- Delta: **+1 closedOk**.
- `gap.other`: 122 → 119; `untyped effect`: 55 → 53.
- Artifacts: `reports/msh-closed-2026-08-16-e3-growth-cp1/`.
- Pointer report: `docs/superpowers/reports/msh-e3-growth-cp1-2026-08-16.md`.

## Verification

- Focused tests passed.
- Full Rust library suite: **371 passed, 0 failed**.
- Release CLI build passed.
- `check-baseline msh` passed: pin 113/114, live 114/114.
- Corpus completed for all 281 cards with no raw/opaque smuggles.
- IDE diagnostics reported no errors in touched Rust files.

## Scope

- No promote-set, baseline ratchet, schema change, or IR version bump.
- Preserved the unrelated modification to `.superpowers/sdd/task-1-report.md`.

## Review fix (2026-08-16) — Controls emit

| Finding | Fix |
|---------|-----|
| `CondPred::Controls` had no `emit_condition` arm; `try_if_you_control` IR could not decompile | Added You-control arm in `decompile/wording/static_grant.rs` via `np::emit` (`you control {noun}`) |
| Parse-only test | Added `emit_if_you_control_preserves_control_filter` (RED: emit `None`; GREEN: text contains `control another hero`) |
| CP1 report blamed Hero in Training on trigger classification | Trigger was already typed. After emit, remaining gap is `emit_mismatch` (`draw a card, then if you control…` vs oracle period) |

**Post-fix verification**

- Focused emit test: RED then GREEN.
- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml`: **372 passed**, 0 failed.
- `check-baseline msh`: pin 113/114, live **114/114** (closedOk unchanged).
- Hero in Training still open; closedOk did not climb.

**Fix commit:** `fix(decompile): emit CondPred::Controls for CP1 if-you-control`
# Task 2 Report — P2 plural card-type heads (proper-name guard)

**Status:** DONE  
**Branch:** `wave-e3a`  
**Commit:** `9e2f2fd` — `fix(np): singularize plural card-type heads before proper-name guard`

## Summary

Sentence-initial capitalized plural card-type heads (`Artifacts you control`, `Enchantments you control`) now parse as typed filters instead of being rejected as proper names. Added `singular_card_type_head` helper; proper-name guard allows any recognized singular/plural card type; `was_plural` derives from plural card-type forms plus known subtype plurals.

## TDD cycle

1. **RED** — Added 4 unit tests. `parse_artifacts_you_control_sentence_initial` and `parse_enchantments_you_control_sentence_initial` failed (`try_parse` returned `None`). `parse_proper_name_still_rejected` already passed.
2. **GREEN** — `singular_card_type_head` maps singular/plural card types; guard uses it instead of hardcoded `"creatures"` whitelist; `was_plural` uses `s.ends_with('s') && singular_card_type_head(s).is_some()` for card types.
3. **PASS** — All 4 Task 2 tests green; 37/37 `np::parse::tests` green.

## Changes

| File | Change |
|------|--------|
| `np/parse.rs` | `singular_card_type_head` helper; proper-name guard checks it; `was_plural` driven from card-type plural table + subtype plurals; 4 new tests |

## Test adaptation

Brief tests used `parse(...).expect("parse")` / `.is_none()`, but public `parse()` returns `ObjectFilter`. Tests call `try_parse()` for strict Option semantics — same intent as brief, required for compile correctness (per Task 1 adjudication).

## Self-review

- **Scope:** Task 2 only — no IR_VERSION bump, no fixture promote, no `static_generic::looks_static` expansion.
- **Guard:** `Killmonger` still rejected; Hero/Villain/Merfolk/Soldier/Alien/Robot/Gamma subtype exceptions preserved.
- **`creatures` whitelist removed:** card types now routed through `singular_card_type_head`.
- **Compile note:** Brief's `other if is_card_type(other) => Some(other)` arm dropped — lifetime incompatible with `&'static str` return; all card types already covered by explicit match arms.

## Concerns

- None blocking. Cargo test filter in brief accepts only one TESTNAME; ran tests individually or with `sentence_initial` filter.

## Verification commands

```powershell
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml sentence_initial -- --nocapture
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml parse_creatures_you_control_still_works -- --nocapture
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml parse_proper_name_still_rejected -- --nocapture
cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml np::parse -- --nocapture
```

All Task 2 named tests pass; full `np::parse` module 37/37.

## Review fix (2026-08-16)

| Finding | Fix |
|---------|-----|
| `normalize_head` did not singularize planeswalkers/battles/instants/sorceries — they became subtypes | `normalize_head` now delegates all card types to `singular_card_type_head` first |
| `was_plural` / `bare_plural` relied on `ends_with('s')` — missed irregular plurals like `sorceries` | Added `is_plural_card_type_head` (`sing != lower` from same table); used for `was_plural` and bare permanent |

**Post-fix tests:** 39/39 `np::parse::tests` pass (+2 new: `parse_planeswalkers_you_control_sentence_initial`, `parse_sorceries_bare_plural`).

**Fix commit:** `c42d4ee` — `fix(np): singularize all plural card-type heads for types+barePlural`
