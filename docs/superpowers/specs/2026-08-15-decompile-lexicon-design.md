# Decompile/lexicon scalability — critical fixes

**Date:** 2026-08-15  
**Status:** Execute (user: arreglar fallos más críticos)  
**Approach:** Shared lexicon (A) + single emit path

## Scope (this wave)

1. `lexicon/` shared module fed by `catalogs/*.json`
2. Payment methods, predefined token display names, irregular plurals, valued-keyword templates
3. Wire compile + decompile to the same APIs
4. Remove thin dual `emit_effect` fallback in `decompile/mod.rs`
5. Module comments + flow diagram in this doc

## Out of scope

- Join-intent IR / collapsing `looks_like_*`
- Full ObjectFilter NP unify for all effects
- Emptying every named trigger flat

## Catalogs

| File | Role |
|---|---|
| `payment-methods.json` | slug → display |
| `plurals.json` | irregular head → plural |
| `valued-keywords.json` | base → emit template with `{n}` |
| `predefined-tokens.json` | existing; use `name` for emit |
| `keywords-702.json` | existing; membership |

## Success

- No hardcoded treasure/food/improvise/Hero plurals/valued ward in wording matches
- `cargo test -p mtg-compiler` green
- Adding Clue/Junk/casualty = catalog row, not a new `match` arm in wording
- Single emit path (no thin `emit_effect` twin); mana timing / cant-spend typed on IR

## Follow-up (done in same wave)

Removing the dual emit exposed polluted `AddMana.mana` blobs (`…Activate only…`, `…can't be spent…`). Fixed in `mana_ability`: split `timing` + `cantSpendTo`; wording emits both.
