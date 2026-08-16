# Wave E3a — Counter-on-filter (P1) + plural NP heads (P2)

**Date:** 2026-08-16  
**Status:** Approved for planning (design locked)  
**Roadmap:** [2026-08-16-gameplay-ir-1.0-roadmap-design.md](./2026-08-16-gameplay-ir-1.0-roadmap-design.md) — **E3a** → `irVersion` **0.9.1 → 0.10.0**  
**Branch:** `wave-e3a`  
**Approach:** Honesty-first NP. Typed counter predicate on `MatchContext`; strict CR 702 keyword gate on `with …` tails; generic plural card-type heads (no whitelist growth). Clean Training Regimen dirty close.

## Problem

After Wave E2 (`0.9.1`), Priority A match/NP honesty still blocks clean filters:

| ID | Current | Target |
|----|---------|--------|
| **P1** | NP `rsplit " with "` smuggles any space-joined phrase into `characteristics.keywords` (Training Regimen: `"+1/+1_counters_on_them"`) | Typed counter match predicate; **only** real 702 keywords may land in `keywords`; unknown `with` tails fail the NP |
| **P2** | Sentence-initial plural card types (`Artifacts you control…`, enchantments, lands, vehicles) fail capitalization / `is_card_type` unless hand-maintained whitelist (`creatures`) | Singularize-before-type-check via existing `was_plural` / `normalize_head` path — one generic fix |

**Oracle anchor (dirty close):** Training Regimen —

```text
Creatures you control with +1/+1 counters on them have trample.
At the beginning of combat on your turn, put a +1/+1 counter on target creature you control.
```

E2 closed the card by whitelisting sentence-initial `"creatures"`, which let the pseudo-keyword freeze in the golden. That is not gameplay-IR honesty.

## Goal

IR **0.10.0** such that:

1. `MatchContext` carries a typed **has-counter** predicate (counter id + minimum count, default ≥ 1)
2. NP parses `with +1/+1 counters on them` / `on it` into that predicate (not into `keywords`)
3. NP `with <kw>…` only accepts tails where every conjunct passes `lexicon::is_keyword` (CR 702 catalog already in-repo); otherwise the NP parse returns `None` (upstream → Unknown / gap — **no smuggle**)
4. Plural card-type heads work generically (`Artifacts` / `Enchantments` / `Lands` / `Vehicles` / `Creatures` / …) without growing the subtype/exception whitelist
5. Training Regimen golden has **no** `+1/+1_counters_on_them`; static grant uses typed filter + `hasCounter`
6. Full fixture `irVersion` bump to **0.10.0**; MSH promote + baseline
7. closedOk honesty-first in roadmap band **115–125**; regression below pin allowed only if documented as intentional reopen of dirty closes / pseudo-keyword goldens

## Non-goals (E3a)

| Item | Owner |
|------|--------|
| Counter / keyword **registries** as enum IDs (M2/M3) | **0.13 F** |
| P3 residual empty `Filter {}` ObjectRefs | **0.12 E3b+** |
| Corpus climb (`gap.other` / power_up / activated / saga) | **0.11 E3 growth** |
| H3 / H4 / residual H6 / X1 / X2 / X4 | **0.12 E3b+** |
| Mixing counter-on-host into `Condition::HasCounter` for static rewrite instead of NP | Rejected (Approach C) |
| Growing keyword whitelist ad hoc | Forbidden |
| Valued keyword templates beyond what `is_keyword` already accepts | Out of scope unless already catalogued |

## Locked decisions

| Decision | Choice |
|----------|--------|
| Packaging | **P1 + P2** in one bump → **0.10.0** |
| Approach | **A** — counter predicate on `MatchContext`; 702 gate on keyword `with`; plural singularize |
| Unknown `with` policy | **Strict** — fail NP (no soft keep-as-keyword; no deferred smuggle until F) |
| Counter IR home | `MatchContext` (state / match context), **not** `Characteristics` (109.3) |
| Keyword membership | Reuse `crate::lexicon::is_keyword` / `keywords-702.json` |
| closedOk | Honesty over KPI; prefer reopen dirty closes over preserving pseudo-keywords |
| Mixed tails | `with flying and +1/+1 counters on them` (or any mix of keyword + counter / unknown) → **fail** this wave (do not invent partial parses) |

## IR shapes

### MatchContext.hasCounter (P1)

```text
struct MatchContext {
  // … existing fields …
  hasCounter: Option<CounterMatch>,  // serde: skip if None
}

struct CounterMatch {
  counter: String,   // printed counter name, e.g. "+1/+1" (same string family as PutCounters)
  atLeast: i64,      // E3a always ≥ 1; field present for F/M3 growth without shape churn
}
```

- `MatchContext::is_empty` must treat `hasCounter.is_some()` as non-empty.
- E3a only needs **one** counter constraint per filter (no `Vec` yet). Multiple distinct counter requirements → fail / later wave.
- Do **not** overload `Condition::HasCounter` for NP filters; that predicate stays for condition trees (`AsLongAs`, activate-only-if, …). Filter match and condition trees share the *idea*, not the same node in E3a.

### Characteristics.keywords (P1 honesty)

- Remains the store for **702 keyword** match (“creatures with flying”).
- After parse, every keyword slug must satisfy `is_keyword`; parsers must not write non-keywords here.
- Fixture / honesty tooling already flags `unknown_keyword:` — E3a makes NP refuse to create them.

## NP parse / emit

### Order of `with` handling (parse)

On the lowercase working string, **replace** today’s blind keyword smuggle:

1. If a trailing / medial `with …` matches a **counter-on-them/it** pattern → set `hasCounter`, strip that clause, continue with head.
2. Else if `with …` splits into conjuncts (`and`-joined, no commas) and **every** conjunct is a 702 keyword → set `keywords`, strip.
3. Else if any `with` clause remains unrecognized → **return `None`** for the whole NP (do not partial-accept the head).

**Counter pattern (E3a minimum):**

| Printed fragment | IR |
|------------------|-----|
| `with +1/+1 counters on them` | `hasCounter { counter: "+1/+1", atLeast: 1 }` |
| `with a +1/+1 counter on it` | same |
| `with +1/+1 counters on it` | same |

Accept both article forms and plural/singular “counter(s)” when the counter name is a single token family like `+1/+1` (same normalization as `PutCounters`). Other counter names (`finality`, `invasion`, …) that appear as **filter** `with … counters on …` may be supported with the same shape if the regex is name-generic; do not special-case only Training Regimen if a generic pattern is cheap. Zone/effect “return … with a finality counter” remains **effect** parsing, not NP filter `with`.

### Emit

| IR | English |
|----|---------|
| `hasCounter { "+1/+1", ≥1 }` + `barePlural` / plural verb number | `with +1/+1 counters on them` |
| same + singular | `with a +1/+1 counter on it` |
| `keywords: ["flying"]` | `with flying` (unchanged join list) |

Emit order: head → controller phrase → `with` counter and/or keywords (if both ever appear in a later wave; E3a forbids mixed parse). Prefer emitting counter clause when present; keywords as today.

### Plural heads (P2)

| Change | Detail |
|--------|--------|
| Guard | Before rejecting non-whitelisted heads, singularize candidate and re-check `is_card_type` |
| `barePlural` | Set when printed head was plural (reuse / extend `was_plural`, not only `ends_with('s')`) |
| Whitelist | Do **not** add new subtype/exception words for P2; existing subtype exceptions (Hero/Villain/…) stay. Prefer removing reliance on `"creatures"` as the only plural card-type escape once singularize works |
| Capitalization | Sentence-initial `Artifacts` / `Creatures` must survive the same path as mid-sentence plurals |

## Architecture (data flow)

```mermaid
flowchart LR
  Oracle["oracle NP string"] --> Parse["np::parse"]
  Parse -->|counter with| HC["MatchContext.hasCounter"]
  Parse -->|702 with| KW["Characteristics.keywords"]
  Parse -->|unknown with| Fail["None → Unknown/gap"]
  Parse -->|plural head| Types["Characteristics.types + barePlural"]
  HC --> Emit["np::emit"]
  KW --> Emit
  Types --> Emit
  Emit --> English["closedOk English"]
```

## Error handling / honesty

- Failed NP ⇒ pattern falls through to `Unknown` / open card — **preferred** over dirty keyword close.
- Existing goldens that depended on pseudo-keywords must be rewritten or demoted; do not preserve smuggle strings in fixtures.
- `fixture_status` / honesty: Training Regimen must not report `unknown_keyword:+1/+1_counters_on_them` after the wave.

## Testing / acceptance

| Gate | Expectation |
|------|-------------|
| Unit | NP parse/emit round-trip: counter-on-them; `with flying`; reject `with +1/+1_counters_on_them`-shaped smuggle if somehow authored; reject `with foo` |
| Unit | Plural heads: `Artifacts you control`, `Enchantments you control`, `Creatures you control` → typed types + controller |
| Unit / golden | Training Regimen compile equals fixture; static filter uses `hasCounter`, not fake keyword |
| Lib | `cargo test -p mtg-compiler --lib` green |
| Set | `promote-set msh` + `check-baseline msh`; document closedOk delta |
| IR | All fixtures bumped to `0.10.0` |

## Out of wave checklist (do not sneak in)

- Registry enums for counters/keywords
- Partial parse of mixed `with` tails
- P3 empty-filter rewrites
- 0.11 catalog peels

## Success criteria

1. Design decisions above implemented and green under the gates
2. Training Regimen is a **clean** closedOk (or intentionally open with diagnostic — not dirty)
3. No new non-702 strings appear under `characteristics.keywords` from NP `with`
4. Roadmap E3a row can be marked shipped; next work is **0.11.0 E3 growth**
