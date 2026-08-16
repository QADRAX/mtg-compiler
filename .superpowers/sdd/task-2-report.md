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
