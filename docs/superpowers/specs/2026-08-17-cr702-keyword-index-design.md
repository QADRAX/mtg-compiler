# CR 702 keyword index (membership) + Sneak mana value

**Date:** 2026-08-17  
**Status:** Approved for planning (design locked)  
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) — pulls **M2 membership** forward from **0.13 F**; not the keyword-ID enum.  
**Branch:** `wave-e3b`  
**Companion:** [Wave E3b IR unlocks](./2026-08-17-wave-e3b-ir-unlocks-design.md)  
**Approach:** **B** — full CR 702 membership in `keywords-702.json`; valued parse remains case-by-case. Anchor peel: `Sneak {mana}`.

## Problem

`keywords-702.json` is a **subset** (~22 slugs + MSH Power-up / Teamwork). `lexicon::is_keyword` and NP `with <kw>` therefore reject real 702 names that are not in the seed list.

Elektra, Daughter of the Hand prints a real keyword line:

```text
Sneak {1}{B}{B} (You may cast this spell for {1}{B}{B} if you also return an unblocked attacker you control to hand during the declare blockers step. She enters tapped and attacking.)
```

Scryfall lists `Sneak` in `keywords[]`. The compiler still stores the paragraph as `Ability::Unknown` because:

1. `sneak` is not in the 702 catalog.
2. Valued keyword parse only understands **numeric** suffixes (`Ward {2}` → `ward_2`, `Crew 3` → `crew_3`). `{1}{B}{B}` is a mana cost, so `is_keyword_only_line` fails and wrap-unmatched emits Unknown.

Dumping Scryfall per-card `keywords[]` into the catalog would also ingest **ability words** and **701 actions**. That is forbidden (E3a honesty).

## Goal

1. `catalogs/keywords-702.json` contains **every Scryfall keyword-ability** (CR 702 index, ~222 names including Sneak, Power-up, Teamwork, Boast).
2. `lexicon::is_keyword` is true for those slugs (and existing valued numeric forms). False for ability words and 701 actions.
3. Printed `Sneak {mana}` (reminder stripped) compiles to `KeywordAbility` and emits `Sneak {mana}` (no reminder).
4. Membership does **not** change which keywords the spine stamps as face abilities (equip / flashback / convoke / 701-modeled names stay on `is_non_ability_keyword`).
5. No IR version bump. No `KeywordAbility` shape change.

## Non-goals

| Item | Owner |
|------|--------|
| Keyword **enum** / typed IDs (rest of M2) | **0.13 F** |
| Ability words as 702 (`Intangibility`, `Photographic Reflexes`, …) | **Forbidden** |
| 701 actions in 702 (`scry`, `connive`, `mill`, `fight`, …) | Stay in `keyword-actions-701.json` |
| Sneak reminder IR (return unblocked attacker; enters tapped and attacking) | Later gameplay node |
| Elektra ETB `destroy … with power 3 or less` | Separate NP peel |
| Boast activated `Boast — cost: effect` | Membership only this slice |
| Parsing every valued 702 (kicker, ninjutsu, …) | Case-by-case; only Sneak mana + existing numeric |
| Weakening `unknown_keyword` / NP `with` honesty | **Forbidden** |

## Locked decisions

| Decision | Choice |
|----------|--------|
| Scope | **B** — full 702 membership; valued parse case-by-case |
| Catalog source | Scryfall catalog [`keyword-abilities`](https://api.scryfall.com/catalog/keyword-abilities) (~222), **not** per-card `keywords[]`, **not** `ability-words`, **not** `keyword-actions` |
| IR | Keep `KeywordAbility { keyword: String }`. **No** new `cost` field |
| Sneak slug | `sneak_{1}{B}{B}` — first `_` separates base from **printed mana** (braces kept, oracle casing kept) |
| Bare Scryfall `Sneak` | Like `ward`: do **not** spine-stamp without the printed cost |
| Emit | Title of base + space + mana suffix (`Sneak {1}{B}{B}`). Numeric valued keywords keep `valued-keywords.json` `{n}` templates |
| Stamp policy | Unchanged `is_non_ability_keyword` (payment methods, additional/alt costs, cycling/crew/equip/enchant, 701 actions, tokens, power_up modeled as activated, …) |
| Packaging | Catalog CP on `wave-e3b`; **no** `irVersion` bump |
| Quality gate | Unchanged |

## Catalog

- File remains `catalogs/keywords-702.json`.
- Keys: `normalize_slug` already used by the lexicon (trim, lowercase, space/`-` → `_`). Punctuation in Scryfall names stays unless it blocks a key (`For Mirrodin!` → `for_mirrodin!`). Lookup uses the same normalize, so compile/decompile stay aligned.
- Merge: upsert by slug from Scryfall names; **keep** existing `cr` / `notes` on overlap (`power_up`, `teamwork`, `flashback`, `ward`, …). New rows may omit `cr` (Scryfall has no CR number). Do not delete keys that Scryfall dropped unless they were never real 702.
- Refresh is a checked-in JSON edit, not a runtime HTTP fetch.
- `is_keyword("sneak")` true; `is_keyword("intangibility")` false; `is_keyword("scry")` false unless someone wrongly adds it — do not add 701 names.

## Membership vs stamp

`is_keyword` = “this slug is a real 702 keyword ability.”

Spine `keyword_abilities` / `keyword_line` still only emit `KeywordAbility` when `is_stamped_keyword` is true. Expanding the index must **not** start stamping Improvise, Flashback, Equip, Connive, etc. as face keyword lines.

Keyword-only lines that are payment methods still return empty abilities (existing `is_payment_method` guard).

## Valued mana (Sneak)

`normalize_keyword_part` / `is_keyword_part` / `is_keyword` valued-suffix:

- **Numeric** (unchanged): `Ward {2}` → `ward_2`; `Crew 3` → `crew_3`; suffix all digits.
- **Mana** (new): remainder matches one or more `{…}` mana symbols and the name base is `is_keyword`. `Sneak {1}{B}{B}` → `sneak_{1}{B}{B}`.

`is_keyword("sneak_{1}{B}{B}")`: exact key miss, then `rsplit_once('_')` → base `sneak` (in catalog) + suffix `{1}{B}{B}` (mana, not digits). Treat as keyword. (`hexproof_from` stays an exact catalog key; it is not a valued split.)

`keyword_abilities_from_printed_line` must accept that slug via `is_stamped_keyword` (base `sneak` is not on the non-ability list).

Do **not** parse other mana-valued 702 this slice (ninjutsu, flashback lines, …) unless they already have a dedicated pattern.

## Elektra

After this slice:

- Ability 0: `KeywordAbility { keyword: "sneak_{1}{B}{B}" }` (reminder stripped).
- Ability 1: ETB destroy may still be untyped / un-emittable (`with power 3 or less`). **closedOk may stay false.** That is not a failure of this spec.

## Testing / acceptance

| Gate | Expectation |
|------|-------------|
| Catalog | `is_keyword` true for a sample of Scryfall 702 names including `sneak`, `living_weapon`, `boast`; false for `intangibility`, `scry` |
| Keyword line | `Sneak {1}{B}{B}` (+ reminder) → one `KeywordAbility`, emit `Sneak {1}{B}{B}` |
| Honesty | Goldens still compile; no new ability-word stamps; NP `with` still rejects non-702 tails |
| Lib | `cargo test -p mtg-compiler --lib` green |
| Elektra | Sneak paragraph not `Unknown`; do not require full `closed_ok` |

## Success criteria

1. 702 catalog is the Scryfall keyword-ability index (plus preserved notes on existing rows).  
2. Sneak mana line is typed sugar, not Unknown.  
3. Stamp/payment/701 policy unchanged.  
4. Next: Elektra NP `power N or less`, or remaining E3b IR CPs.

## Out of this spec

- E3b ChooseOne / Draw `who` / copy / XDef  
- Regenerating historical `reports/*` trees (next corpus run)  
- Runtime catalog download  
