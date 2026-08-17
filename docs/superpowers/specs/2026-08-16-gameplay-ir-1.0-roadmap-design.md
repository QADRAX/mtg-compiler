# Gameplay IR 1.0.0 — language-decoupled roadmap

**Date:** 2026-08-16  
**Status:** Decisions locked. **Wave A** merged (`0.5.0`). **Wave B** Cost IR merged (`0.6.0`). **Wave C** May / You do shipped (`0.7.0`). **Wave D** shipped through D2 (`0.8.1`). **Wave E1** shipped C5 + H5 (`0.9.0`). **Wave E2** shipped opponents-control + ability `ResolutionKind` (`0.9.1`). **Wave E3a** shipped counter-filter honesty + plural NP heads (`0.10.0`). **Wave E3 growth** shipped catalog peels (`0.11.0`, Actual closedOk **129** / 45.9% of 281); next is **0.12.0 E3b+**.
**Goal:** Reach `irVersion` **1.0.0** where GameLine is **100% gameplay** (no English in the graph) **and** MSH **closedOk = 281/281 (100% of set)**. Decompile alone owns style; oracle validates emit via closedOk.

**Related:**
- [gameplay-objectref-design](./2026-08-16-gameplay-objectref-design.md) (Source / SameAs — shipped through 0.4.0)
- [source-this-retirement-design](./2026-08-16-source-this-retirement-design.md) (**Wave A** — merged, 0.5.0)
- [cost-ir-wave-b-design](./2026-08-16-cost-ir-wave-b-design.md) (**Wave B** — merged, 0.6.0)
- [may-you-do-wave-c-design](./2026-08-16-may-you-do-wave-c-design.md) (**Wave C** — shipped, 0.7.0)
- [wave-d1-typed-replacements-design](./2026-08-16-wave-d1-typed-replacements-design.md) (**Wave D1** — shipped, 0.8.0)
- [wave-d2-modal-useline-delayed-design](./2026-08-16-wave-d2-modal-useline-delayed-design.md) (**Wave D2** — shipped, 0.8.1)
- [wave-e1-spend-restriction-dealer-design](./2026-08-16-wave-e1-spend-restriction-dealer-design.md) (**Wave E1** — shipped, 0.9.0)
- [wave-e2-opponents-resolution-design](./2026-08-16-wave-e2-opponents-resolution-design.md) (**Wave E2** — shipped, 0.9.1)
- [wave-e3a-counter-filter-plural-np-design](./2026-08-16-wave-e3a-counter-filter-plural-np-design.md) (**Wave E3a** — shipped, 0.10.0)
- [wave-e3-growth-catalog-climb-design](./2026-08-16-wave-e3-growth-catalog-climb-design.md) (**Wave E3 growth** — shipped, 0.11.0)
- [wave-e12-residual-unlocks-design](./2026-08-18-wave-e12-residual-unlocks-design.md) (**Wave E12** — shipped **0.12.1**)
- [wave-f-domain-taxonomy-design](./2026-08-18-wave-f-domain-taxonomy-design.md) (**Wave F** — approved, → **0.13.0**)
- [cr-mapping](./2026-08-14-cr-mapping.md) (CR → GameLine; gap review)
- [cr-trigger-gametime](./2026-08-15-cr-trigger-gametime-design.md) (603 / GameTime)

## North star

| IR may contain | IR must not contain |
|----------------|---------------------|
| Rules identity (source, targets, filters, zones, events) | Printed pronouns / demonstratives / “how it was spelled” |
| Typed costs, effects, conditions, triggers | Free-English `extra` / `when: String` / template kinds named after English |
| Structured mana, counters, keywords as domain values | Oracle sentence fragments as the model |
| Honest `Unknown` *without* embedded English (gap marker only) | `Unknown` used as a bag for leftover oracle text |

**Authoring test:** given only typed GameLine + face characteristics, a designer can invent a legal card shape; emit produces English; no field requires pasting oracle prose.

**Rules test:** every gameplay node maps to a CR concept (or an explicit catalog ID for 701/702/122 vocabulary); no node exists only to echo English.

## Target architecture (1.0 high level)

Gameplay graph only. Wording (pronouns, `this N`, name vs legendary) lives in compile/decompile context, not in IR nodes.

```mermaid
flowchart TB
  subgraph face["Face / ObjectState"]
    Char["characteristics<br/>types · subtypes · legendary<br/>P/T · colors · gender hint"]
  end

  GL["GameLine"]
  PL["playLines[]"]
  UL["useLines[]"]
  Obj["asPermanent / asSpell"]
  Ab["abilities[]  CR 113"]

  GL --> face
  GL --> PL
  GL --> UL
  PL --> Obj
  Obj --> Ab

  subgraph resolve["ResolutionKind  X6"]
    RS["UsesStack"]
    RM["ManaAbility"]
    RSA["SpecialAction"]
    RST["StaticContinuous"]
  end

  PL -.tag.-> resolve
  UL -.tag.-> resolve
  Ab -.tag.-> resolve

  subgraph abil["Ability shapes"]
    Sp["SpellAbility"]
    Act["ActivatedAbility"]
    Tr["TriggeredAbility"]
    St["StaticAbility"]
    Rep["Replacement / Prevention"]
  end

  Ab --> Sp & Act & Tr & St & Rep

  Act --> Cost
  Sp --> Cost
  Tr --> Pred["TriggerPred × GameTime<br/>603 · delayed · reflexive When-you-do"]
  Tr --> Cond["Condition"]
  St --> Cond
  Act --> Instr["ActivationInstructions"]

  subgraph costbox["Cost / Action atoms  B–C"]
    Cost["Cost Combo<br/>All · Or"]
    Atoms["Mana · Tap · Sacrifice · Discard · PayLife · …"]
    Action["Action<br/>same atoms, CR tag ≠ Cost"]
    Cost --> Atoms
    Action --> Atoms
  end

  Act --> Eff
  Sp --> Eff
  Tr --> Eff
  St --> Eff

  subgraph eff["Effects  609–616"]
    Eff["Effect[]"]
    May["May(Action)"]
    YouDo["YouDoFollowup When|If"]
    Cont["Continuous + layer"]
    Eff --> May & YouDo & Cont
  end

  May --> Action
  YouDo --> Eff

  subgraph refs["Object identity  A"]
    OR["ObjectRef"]
    Src["Source"]
    Tgt["Target + filter"]
    Flt["Filter"]
    Same["SameAs + DiscourseRole"]
    OR --> Src & Tgt & Flt & Same
  end

  Eff --> OR
  Pred --> OR
  Cost --> OR

  subgraph lex["Domain lexicon  F"]
    ManaAST["ManaCost AST"]
    Kw["Keyword / Counter / Type IDs"]
  end

  Cost --> ManaAST
  Eff --> Kw
  Char --> Kw

  subgraph out["Outside gameplay IR"]
    Wording["WordingCtx / ParseCtx<br/>her · this creature · NAME"]
    Diag["diagnostics · coverage"]
  end

  Char -.-> Wording
  OR -.-> Wording
  GL --> Diag
```

**Read top → bottom:** face + play/use lines → object → abilities tagged with how they resolve → costs/actions/triggers → effects → object refs. Lexicon IDs replace free English. Emit reads face + `Source` (+ wording ctx) to rebuild oracle.

## Locked decisions (all waves)

These are **defaults for implementation and for agents**. Do not re-ask unless closedOk or CR evidence forces a documented revision. Wave-local specs may refine *shapes*, not reopen these.

### Global principles

| Decision | Locked choice |
|----------|----------------|
| IR vs wording | Graph = gameplay / CR only. Pronouns, demonstratives, name-vs-`this N`, ability-word flash = **emit** (+ face hints). |
| Style authority | **Oracle + closedOk**. Emit hypotheses follow reverse-engineered MTG style; if closedOk drops, **fix emit**, never reintroduce English into IR. |
| CR authority | Single-card IR maps to CR concepts. Match simulation (stack resolution engine, SBAs across objects, multiplayer) stays **out**. |
| Migration style | **Big-bang per wave** at IR bump (no long dual-read of deleted arms). |
| Wave order | Strict **A → B → C → D → E → F → G**. No B+ until A merged (unless explicit spike). |
| IR bumps | **A 0.5** · **B 0.6** · **C 0.7** · **D 0.8.x** · **E 0.9.x** · **0.10 E3a** · **0.11 growth** · **0.12 E3b** · **0.13 F** · **1.0.0** (= prose gate + MSH 281/281) |
| `Unknown` | Gap marker only — **no oracle text payload** by G. |
| Face identity | `name` / `typeLine` / characteristics OK on face; not ability wording. |
| Gender | Stays on `ObjectState` as **wording hint** only (not a CR 109.3 characteristic). |
| Ability words (`Avian Telepathy —`) | **Presentational**: may remain on ability for emit; **not** required for CR validation (M7). |
| Agent questions | Ask only for true CR conflicts, closedOk evidence that breaks a locked row, or new inventory not listed here. |

### Object identity & deixis (Wave A + shipped SameAs)

| Decision | Locked choice |
|----------|----------------|
| Ability source | Always `ObjectRef::Source` (effects, `who`, conditions, trigger subjects). |
| Delete | `ObjectRef::This`, `EventSubject::SourceName` (A / 0.5.0). |
| Deixis | `SameAs { DiscourseRole, ObjectMatch }` (shipped). Expand roles from corpus (`CreatedByEffect` already). |
| Targets | `ObjectRef::Target { filter }` (CR 115). |
| Non-source filters | `ObjectRef::Filter` — never as substitute for `Source`. |
| Emit `Source` cascade | **Effect / operand / dealer paths only:** (1) gender Some → her/him/it · (2) legendary → short name · (3) else `this {source_noun}` from types/subtypes · (4) else `it`. Zone specials (e.g. “this card” from GY) in emit only. |
| Trigger-subject emit | **Does not** use the effect-operand gender cascade. Oracle prints `Whenever NAME…` / `Whenever this creature…`, not `Whenever her…`. Trigger subject wording stays name / typed this-N style (`emit_source_trigger_np`). |
| Temporal “this” | `TurnWhich::This` / “this turn” **unchanged** — not ObjectRef. |
| Helpers | Prefer `ObjectRef::source()` / `EventSubject::source()` only — no `this()` / `source_name()` aliases (A cleanup). |

### Costs, actions, May / You do (Waves B–C)

| Decision | Locked choice |
|----------|----------------|
| Cost atoms | Shared vocabulary: Mana, Tap, Sacrifice{filter}, Discard{filter}, PayLife, Exile, … |
| Combinators | `All` = comma-separated payment; `Or` = choose one payment/action branch. |
| Cost vs Action | **Same atoms**, different CR tag. Paying an activated/cast cost ≠ optional action in a trigger payoff. |
| 118 categories | Keep distinct: additional (118.8) ≠ alternative (118.9) ≠ payment methods (convoke/delve/…). |
| Kill | `ActivationCosts.extra: [String]`, `MaySacrificeOrDiscard`, string `MayPay`. |
| May | `May { action: Action }`. |
| You do | `YouDoFollowup { timing: When \| If, effects }`. **When** = reflexive triggered (603.12); **If** = same-resolution condition. |
| Bullseye pattern | Shared `Or(Sacrifice(artifact), Discard(nonland))` as may-action **and** activation cost; damage dealer/`who` = `Source`. |

### Resolution / stack (X6, Waves D–E)

| Decision | Locked choice |
|----------|----------------|
| First-class tag | `ResolutionKind`: `UsesStack` \| `ManaAbility` \| `SpecialAction` \| `StaticContinuous`. |
| Ability kind unchanged | Mana ability stays `ActivatedAbility` or `TriggeredAbility` + `ResolutionKind::ManaAbility` — **not** a different Ability kind. |
| Play land | `PlayLine::play_land` + `SpecialAction`. |
| 605 | Derive/validate with CR mana-ability tests; not “adds mana” alone. |
| Rollout | **D**: tag play/use lines. **E2**: tag abilities (**shipped 0.9.1**). |

### Triggers, replacements, links, zones (Waves D–E)

| Decision | Locked choice |
|----------|----------------|
| Trigger spine | Only `TriggerPred` × GameTime — delete legacy `"when": "enters"`. |
| Delayed | Explicit delayed/next-instant framing (603.7) in **D**. |
| Replacement | Typed replaced-event + effects; no `when: String`. “As … enters” = replacement (614.12), **not** ETB trigger. |
| Prevention | Typed nodes (615) in **E**. |
| Modal | Typed choose quantifier (700.2) — no free-string `choose`. |
| UseLine | Typed mechanism + Cost atoms — no string cost/from. |
| `functionsIn` (113.6) | Typed `Zone[]`. **D** if needed on play/use permissions; **E** on abilities (default home). |
| Links (607) | `linkGroup` / `linkedTo` in **E**. `SameAs` remains deixis, not a substitute for link identity. |

### Effects, continuous, keywords (Wave E)

| Decision | Locked choice |
|----------|----------------|
| Empty dealers/hosts | Prefer `Source` (or real filter) — no empty `Filter {}` for source. |
| CopySpec | Nested `Ability` / keyword IDs — not prose ability strings. |
| KeywordAction | Prefer real Effect/cost/grant atoms; opaque KeywordAction only as temporary gap. |
| Continuous | Typed operands + layer field where relevant; no English remainder. |
| Mana restrictions | Typed spend-only / can’t-spend (not free strings). |

**Corpus cases parked for E (do not hotfix in B/C):**

| Card / snippet | Gap | Why E |
|----------------|-----|-------|
| **M.O.D.O.K.** — `Designed Only for Killing — Creatures your opponents control get -1/-1.` | **Closed in E2:** typed `ModifyPt` with `ControllerRef::Opponents`; no Unknown for this paragraph | Opponents-control slice of **H6** ✅; broader continuous cleanup remains E3+ |
| Bullseye activated `dealer: Filter {}` | Empty filter standing in for source | **H5** (already listed) |

### Lexicon & taxonomy (Wave F)

| Decision | Locked choice |
|----------|----------------|
| Types / subtypes / status | Closed enums or lexicon-backed IDs. |
| Keywords (702) / counters (122) | Registry IDs. |
| Mana cost | Mana **AST** (not only `"{2}{B/R}"` string). |
| Payment / additional / reduction | Fully typed conditions — no `condition: String`. |

### Process & gates (Wave G + every wave)

| Decision | Locked choice |
|----------|----------------|
| Per-wave exit | Lib green + `promote-set msh` + `check-baseline`; closedOk ≥ prior unless emit fix documented. |
| 1.0 hard gate | CI audit: no prose-shaped strings under abilities/effects/costs/triggers; C/H/X closed or Explicit Unknown gap; ObjectRef (and peers) schema-enforced beyond Rust serde. |
| Spec depth | Waves B+ get a detailed design **at wave start**; this table is not reopened without changelog. |

## CR alignment (2026-08-16 review)



Cross-check of this roadmap vs Comprehensive Rules and [cr-mapping](./2026-08-14-cr-mapping.md). Canvas companion: `ir-1.0-cr-alignment` in the workspace canvases folder.

### Already aligned or on-track

| CR | Topic | Notes |
|----|-------|--------|
| 113.3a–d | Ability kinds | `spell` / `activated` / `triggered` / `static` match |
| 109 / 115 | Objects, source, targets | `Source` / `Target` / `Filter` / `SameAs`; Wave **A** finishes `This` / `SourceName` |
| 603 + GameTime | Trigger spine | `TriggerPred` is correct; C8 clears legacy string `when` |
| 101–104 / 405 / 508–510 / 704 / 800+ | Match engine | Explicitly **out** of single-card IR (OK) |

### Wave B / C — CR correctness constraints

**Wave B (CR 118 / 202):**

- Cost atoms (`Mana`, `Tap`, `Sacrifice{filter}`, `Discard{filter}`, …) + `All` / `Or` are correct for **paying** costs (activated, cast additional, etc.).
- Keep CR categories distinct: **118.8 additional** ≠ **118.9 alternative** ≠ **payment methods** (convoke/delve) — fold into typed Cost IR without collapsing them.
- Optional “you may sacrifice…” inside a **trigger payoff** is often an optional **action** (e.g. 701.17 sacrifice as action), not an activated **cost**. Share atoms across Cost and Action; do not pretend every May is a Cost.

**Wave C (CR 603.12 reflexive triggers):**

- “**When** you do, …” creates a **reflexive triggered ability** — model as a triggered follow-up (`TriggerTiming::When` + event “you did that action”), not a string template and not a thin boolean on `IfYouDo`.
- “**If** you do, …” is a same-resolution condition — distinct from When.
- Delete `MaySacrificeOrDiscard` / string `MayPay`; compose `May(action)` + `YouDoFollowup { timing: When \| If, effects }`.

### CR gaps added to this roadmap (X1–X5)

Previously missing from the smell list; required before claiming 1.0 is rules-complete for single-card IR:

| ID | CR | Gap | Target | Wave |
|----|-----|-----|--------|------|
| X1 | 113.6 | Zone of function (`functionsIn`) | Typed `Zone[]` on abilities / play permissions | **E** (abilities); **D** if play/use needs it |
| X2 | 607 | Linked abilities beyond deixis | `linkGroup` / `linkedTo` (exile↔cast, etc.) | **E** |
| X3 | 603.7 | Delayed triggers | `triggered` + delayed/next-instant framing | **D** |
| X4 | 615 | Prevention effects | Typed prevention nodes (no English `when`) | **E** |
| X5 | 614.12 | “As … enters” replacements | Replacement with choice slots; ≠ ETB trigger | **D** (with C6) |
| X6 | 116 / 305 / 602 / 605 | Stack participation | `ResolutionKind` | **D** play/use · **E** abilities |

### X6 — ResolutionKind (uses stack?)

CR distinguishes *how* something resolves, independent of English and often independent of “is this an activated ability?”:

| ResolutionKind | Uses stack? | Examples (CR) |
|----------------|-------------|-----------------|
| `UsesStack` | Yes | Cast spell (601); most activated (602); most triggered (603) |
| `ManaAbility` | No | Activated/triggered mana abilities (605 / 113.4) |
| `SpecialAction` | No | Play a land (116 / 305); other special actions |
| `StaticContinuous` | N/A | Static abilities (113.3d); continuous/replacement live as rules objects, not stack items |

**IR direction:** tag abilities and play lines with `ResolutionKind` (or equivalent). An activated ability that is a mana ability is still `ActivatedAbility` + `ManaAbility` resolution — do not collapse it into a different ability kind. `PlayLine::play_land` → `SpecialAction`.

Derive/validate from CR criteria where possible (605 tests for mana abilities); do not infer solely from “adds mana” wording without the full 605 checks.

## Smell inventory (complete)

### Critical — English / template kinds in the graph

| ID | Smell | Target shape |
|----|-------|----------------|
| C1 | `ObjectRef::This`, `EventSubject::SourceName` | `ObjectRef::Source` + emit cascade |
| C2 | `ActivationCosts.extra: [String]` | Typed cost atoms + `All` / `Or` |
| C3 | `MaySacrificeOrDiscard { sacrifice, discard: String }` | `May` + cost/action composition |
| C4 | `MayPay { cost: String }` | `May` + typed `Cost` / action |
| C5 | `AddMana.spend_only` / `cant_spend_to: String` | Typed mana restrictions |
| C6 | `ReplacementEffect.when: String` | Typed replacement event / intervening-if |
| C7 | `UseLine` mechanism/cost/from as `String` | Typed alternative/special action costs |
| C8 | Legacy trigger `"when": "enters"` (untyped) | `TriggerPred` only |

### High — weak composition / ad-hoc kinds

| ID | Smell | Target shape |
|----|-------|----------------|
| H1 | `IfYouDo` tied to template `May*` | Reflexive When / conditional If follow-up (603.12) |
| H2 | `Modal.choose: String` (`one`, `up_to_that_many`, `one_or_both_if_teamwork`, …) | Typed choose quantifier / modal frame (700.2) |
| H3 | `CopySpec.abilities: Vec<String>` | Nested `Ability` / keyword refs, not prose |
| H4 | `KeywordAction` as opaque bridge | Prefer real `Effect` / cost / keyword grant atoms (701) |
| H5 | Empty `Filter {}` dealers / hosts (e.g. Bullseye **activated** `dealer`) | `Source` (or explicit filter). ETB dealers already Source after A. |
| H6 | Underspecified `Continuous` / static remnants | Layered continuous effects with typed operands (611/613) |

### CR structure gaps (X)

| ID | Smell | Target shape |
|----|-------|----------------|
| X1 | No `functionsIn` / zone-of-function | `Zone[]` on ability / play line (113.6) |
| X2 | Weak linked-ability identity | `linkGroup` / `linkedTo` (607); SameAs is deixis only |
| X3 | No delayed-trigger frame | Delayed `TriggerPred` / next-instant (603.7) |
| X4 | Prevention under-modeled | Typed prevention (615) |
| X5 | “As enters” vs ETB trigger conflation risk | Replacement choice slots (614.12) |
| X6 | Stack vs no-stack only via ad-hoc `mana` flags | `ResolutionKind`: UsesStack / ManaAbility / SpecialAction / StaticContinuous |

### Medium — free-string domain vocabulary (close for 1.0)

| ID | Smell | Target shape |
|----|-------|----------------|
| M1 | `types` / `subtypes` / `supertypes` / `status` as open strings | Closed enums or lexicon-backed IDs |
| M2 | `keywords: Vec<String>` | Keyword ID enum / registry (702) |
| M3 | `counter: String` | Counter kind ID (122) |
| M4 | `mana_cost: String` (`"{2}{B/R}"`) | Mana cost AST (202) |
| M5 | `Payment.mode` / `payment_methods` strings | Typed payment / methods (118) |
| M6 | `AdditionalCost` / `CostReduction.condition: Option<String>` | Typed conditions |
| M7 | Ability-word `name: Option<String>` on abilities | Presentational channel *outside* gameplay validation, or drop from gameplay IR |

### Low / honest gaps

| ID | Smell | 1.0 rule |
|----|-------|----------|
| L1 | `Ability` / `Effect` / `EventExpr` / activation `Unknown` | Allowed only as **gap marker** — no oracle text payload |
| L2 | Diagnostics `snippet` / `oracleParagraph` | Stay in diagnostics, never gameplay nodes |
| L3 | Face `name` / `typeLine` on GameLine root | Face identity OK; not ability wording |

## Version ladder → 1.0.0

Each wave ends with: lib green, MSH `promote-set` + `check-baseline`, closedOk not regressed without documented oracle-backed emit fixes. IR bump at wave end.

**Versioning policy (post-E2):** after `0.9.1`, minors jump **`0.10.0` → `0.11.0` → `0.12.0` → …** (readable milestones, not `0.9.2`/`0.9.3`). **`1.0.0` signs both** (a) prose-free gameplay IR hard gate and (b) **MSH closedOk = 281/281 (100% of set)**. No “post-1.0 catalog finish” for MSH — if a card is still open, it is not yet 1.0.

| Wave | IR | Scope | Closes |
|------|-----|--------|--------|
| **A** | 0.4 → **0.5.0** ✅ | Source-only ability source; delete `This` / `SourceName`; emit style cascade; A cleanup | **C1**; H5 where touched |
| **B** | 0.5 → **0.6.0** ✅ | Cost IR | C2, parts C4/C7/M5/M6 |
| **C** | 0.6 → **0.7.0** ✅ | May / You do | C3, C4, H1 |
| **D** | 0.7 → **0.8.1** ✅ | D1 replacements **0.8.0**; D2 modal/UseLine/delayed/play ResolutionKind **0.8.1** | C6, C7, C8, H2, X3, X5, (X6 play) |
| **E1** | → **0.9.0** ✅ | SpendRestriction; empty dealers → Source | C5, H5 |
| **E2** | → **0.9.1** ✅ | Opponents control; ability ResolutionKind | H6 slice, X6 abilities |
| **E3a** | → **0.10.0** ✅ | Counter-on-filter (P1) + plural NP heads (P2); clean Training Regimen | P1, P2 |
| **E3 growth** | → **0.11.0** ✅ | Corpus checkpoints: top `gap.other` / activated / power_up / saga / trigger payoffs (existing IR) | Catalog growth (Actual **129**, not 180–230) |
| **E3b+** | → **0.12.0** ✅ | H3/H4/residual H6/X1/X2/X4/P3 as templates demand + more peels | H3, H4, residual H6, X2, X4, (X1), P3 |
| **E12 residual** | → **0.12.1** ✅ | E3b park closure: activation cost reduction, draw-for-each, replacement counters, Armor Wars saga | [e12-residual spec](./2026-08-18-wave-e12-residual-unlocks-design.md) |
| **F** | → **0.13.0** | Domain taxonomy: mana AST, counter/keyword/type registries; payment conditions; ability-word policy | [F spec](./2026-08-18-wave-f-domain-taxonomy-design.md) — **in progress** |
| **G + set finish** | → **1.0.0** | Prose audit + schema hard gate **and** MSH **closedOk 281/281** | L1–L3 + residual; **100% of set** |

Minor bumps inside a wave (e.g. `0.11.1`) are allowed for hotfix/promote; the table shows the **exit** IR that advances the ladder.

## MSH closedOk ladder — version → % of set

**Set size:** 281 oracle-unique MSH cards.  
**Primary KPI:** `closedOk` (compile + honest emit round-trip).  
**Latest report:** [`msh-post-e3-growth-2026-08-16`](../reports/msh-post-e3-growth-2026-08-16.md).

### One finish line at 1.0.0

| Goal | Meaning | IR |
|------|---------|-----|
| **100% gameplay IR** | No English in the graph; Unknown only as empty gap marker; CI prose audit | **1.0.0** |
| **100% MSH closedOk** | All **281** cards closedOk | **1.0.0** (same release — **signed together**) |

Until 1.0, prefer open + diagnostic over dirty closes (Training Regimen lesson). At 1.0, remaining “hard” mechanics must be typed or Explicit Unknown **without** English payload — and still emit-closed only if oracle round-trips; otherwise they block 1.0.

### History (shipped)

| IR | Wave | closedOk | % of 281 |
|----|------|--------:|--------:|
| **0.5.0** | A | ~104→113 band | ~37–40% |
| **0.6.0**–**0.9.0** | B–E1 | **113** | 40.2% |
| **0.9.1** | E2 | **115** | **40.9%** (open **166**) |
| **0.10.0** | E3a | **113** | **40.2%** (open **168**; honesty-first reopen) |
| **0.11.0** | E3 growth | **129** | **45.9%** (open **152**; +16 vs 0.10.0; below aspirational 180–230) |

### Forward path (planning bands)

| IR | Wave | closedOk band | % of 281 | Role |
|----|------|-------------:|--------:|------|
| **0.10.0** | E3a | **113 shipped** | **40.2%** | Honesty NP; Training Regimen clean; two pseudo-keyword closes reopened |
| **0.11.0** | E3 growth | **129 shipped** (band was 180–230) | **45.9%** | Catalog peels under existing IR; remaining volume IR-blocked → **0.12** |
| **0.12.0** | E3b+ | **230–260** | 82–93% | IR unlocks (H3/H4/…) + peels they enable |
| **0.13.0** | F | **260–280** | 93–99% | Domain registries; ability-word policy |
| **1.0.0** | G + set finish | **281** | **100%** | **Signed:** prose-free IR **and** full MSH closedOk |

```text
MSH closedOk → 281 = 100% @ 1.0.0

  281 |                              *======== 1.0.0 SIGN ========*
      |                         ..../
  260 |                   0.13 F
      |              ..../
  230 |         0.12 E3b (planning)
      |
  129 | * 0.11.0 E3 growth Actual (aspirational 180 missed)
  115 | * 0.9.1 E2
      +------------------------------------------------→ IR
        0.9.1   0.10   0.11   0.12   0.13   1.0.0
```

### How to use this table

1. Each wave exit: record Actual closedOk / %; ratchet baseline pin; bump to the wave’s exit IR.  
2. Volume leftover after **0.11** = residual catalog + **0.12** IR when templates need new nodes.  
3. **Do not declare 1.0.0** until `closedOk == 281` **and** G audit (no prose-shaped gameplay fields) is green.  
4. If a single card blocks 1.0, either type it, Explicit-Unknown + honest emit strategy that still round-trips, or document a temporary pin exception — default is **block 1.0**.

### Wave A (detail) — merged

See [source-this-retirement-design](./2026-08-16-source-this-retirement-design.md) + **Locked decisions → Object identity**.

**Shipped:** delete `ObjectRef::This` / `EventSubject::SourceName`; compile remaps this/SourceName → `Source`; effect-operand emit cascade; IR **0.5.0**; MSH goldens + baseline pin; A cleanup commit (`source()` helpers, delete `emit_object_ref_np`, schema `$defs.ObjectRef` oneOf).

#### Wave A exit notes (minors → roadmap ownership)

These were the post-A review minors. Status after A cleanup; open items stay owned by later waves — **do not reopen as Wave B work**.

| Minor (review wording) | Meaning | Roadmap home | Status after A |
|------------------------|---------|--------------|----------------|
| `this()` / `source_name()` aliases still compile to Source | Rust helpers kept old names while IR kinds were already `Source` | Hygiene under **A** (Object identity) | **Done (A cleanup)** — only `source()` remains |
| Schema ObjectRef kinds description-only; rejection serde-only | JSON Schema did not structurally reject `this` / `source_name` / old deixis kinds | **A** added `$defs.ObjectRef` oneOf; full corpus schema wiring + CI prose audit remains **G** | **Partial** — kinds locked in `$defs`; Effect fields still loosely typed until G |
| `emit_object_ref_np(Source) → None` | NP emit path lacked `EmitCtx`, so Source could not emit | Emit under **A** (cascade applies everywhere Source is an effect operand) | **Done (A cleanup)** — all paths use `emit_object_ref(..., ctx)` |
| Trigger subjects skip gender | Trigger `who: Source` emits name / this-N, not her/him | **Locked** (Object identity → Trigger-subject emit). Not a smell; oracle-backed | **By design** — do not “fix” with effect cascade |
| Bullseye activated `dealer: Filter {}` | Activated damage still uses empty filter; ETB `who` / ETB dealer already `Source` | Smell **H5** → Wave **E**; Bullseye cost/May frames → **B/C** | **Open for E** (identity). Cost `extra` / `may_sacrifice_or_discard` → **B/C** |

**Bullseye split (do not conflate):**

| Layer | Current | Closes in |
|-------|---------|-----------|
| ETB `who` / ETB damage `dealer` | `Source` | **A** ✅ |
| Activated damage `dealer: Filter {}` | Empty filter standing in for source | **E** (H5) |
| `may_sacrifice_or_discard` + `if_you_do` + activated `extra: ["Sacrifice…"]` | English/template cost-action | **B** (atoms/`extra`) + **C** (May / When you do) |

### Wave B (detail) — Cost IR (CR 118) — shipped 0.6.0

**Detail SSOT:** [cost-ir-wave-b-design](./2026-08-16-cost-ir-wave-b-design.md).  
**Plan:** [cost-ir-wave-b](../plans/2026-08-16-cost-ir-wave-b.md).  
**Branch:** merged to `main` (was `cost-ir-wave-b`).

**Shipped:** `CostAtom` / `CostCombo`; activated `costs: CostCombo` (killed `extra`); typed play-line `Payment` / `PaymentMethod` / `additional[]` / `reductions[]`; `ActionAtom`/`ActionCombo` wrappers (unused until C); schema Combo SSOT; IR **0.6.0**; MSH promote + baseline pin **closedOk 113**.

#### Wave B exit notes (minors → roadmap ownership)

| Item | Meaning | Roadmap home | Status |
|------|---------|--------------|--------|
| Ronin “Sacrifice an Equipment attached to Ronin” | Activated cost → `CostAtom::Unknown` | Honest gap / richer NP later | **Accepted** (Unknown, no English) |
| Depower `if it targets an attacking creature` | Reduction `Condition::Unknown` → emit drops if-clause | Typed CondPred / M6 leftovers | **Open** — improve when condition coverage expands (not C) |
| M.O.D.O.K. Mental Organism | `PayLife` + named connive → `Source` | Follow-up on B branch | **Done** (post-B fix) |
| M.O.D.O.K. Designed Only for Killing | Static `-1/-1` opponents | **E** (H6 / NP `your opponents control`) | **Parked for E** |
| Bullseye activated `dealer: Filter {}` | Still empty filter | **E** (H5) | **Open for E** |
| `MaySacrificeOrDiscard` / `MayPay` / `IfYouDo` | Template May frames | **C** | **Open for C** |

### Wave C (detail) — May / You do (CR 603.12) — shipped 0.7.0

**Detail SSOT:** [may-you-do-wave-c-design](./2026-08-16-may-you-do-wave-c-design.md).
**Plan:** [may-you-do-wave-c](../plans/2026-08-16-may-you-do-wave-c.md).  
**Branch:** `may-you-do-wave-c`.

Compositional (not `YouDoFollowup` facade):

```text
Effect::May { action: ActionCombo }
Effect::Conditional { condition: DidPrecedingMay, effects }
Effect::DelayedTrigger { when: TriggerPred(YouDidPrecedingMay), effects }
```

Bullseye ETB: `May(Or(Sacrifice, Discard))` + `DelayedTrigger(When you do → Damage, dealer: Source)`.  
Activated Or cost already Combo from B; activated empty dealer remains **E**.  
Delete `MaySacrificeOrDiscard` / `MayPay` / `IfYouDo`.

**Shipped:** compositional `May` + `Conditional` / `DelayedTrigger`; old May* / `IfYouDo` kinds deleted; IR **0.7.0**; MSH goldens + baseline pin. Branch merged to `main`.

### Wave D1 (detail) — Typed replacements — shipped 0.8.0

**Detail SSOT:** [wave-d1-typed-replacements-design](./2026-08-16-wave-d1-typed-replacements-design.md).  
**Branch:** `wave-d-replacements`.

`ReplacementEffect.when: ReplacementEvent` (`EntersBattlefield` + `Unknown`); `choices: Vec<ReplacementChoice>` for 614.12 (empty in MSH); delete string `"enters"`; IR **0.8.0**. D2 owns UseLine / modal / delayed library.

**Shipped:** typed replacement events and choice slots; MSH goldens promoted; baseline held at **closedOk 113 / goldenCount 114**; full library suite green (**312 passed**). Full fixture `irVersion` bump to 0.8.0.

### Wave D2 (detail) — Modal / UseLine / Delayed / ResolutionKind — shipped 0.8.1

**Detail SSOT:** [wave-d2-modal-useline-delayed-design](./2026-08-16-wave-d2-modal-useline-delayed-design.md).  
**Branch:** `wave-d-replacements` (same branch as D1; merge after D2).

Typed `ModalChoose`; typed `UseLine` (`UseMechanism` + `CostCombo` + `Zone`); migrate `at_next_end_step` → `DelayedTrigger(at(next_end_step))`; `ResolutionKind` on play lines; IR **0.8.1**.

**Shipped:** typed modal choose and UseLine structures; compositional delayed next-end-step triggers; play-line `ResolutionKind`; MSH goldens promoted; baseline held at **closedOk 113 / goldenCount 114**; full library suite green (**322 passed**). Every checked-in GameLine fixture now declares `irVersion` **0.8.1**.

### Wave E1 (detail) — SpendRestriction + Source dealers — shipped 0.9.0

**Detail SSOT:** [wave-e1-spend-restriction-dealer-design](./2026-08-16-wave-e1-spend-restriction-dealer-design.md).
**Branch:** `wave-e`.

**Shipped:** typed `SpendRestriction` on `AddMana` (C5); empty damage dealers remapped to `ObjectRef::Source` on activated/modal paths (H5); IR **0.9.0**; all GameLine fixtures version-bumped; MSH goldens promoted; baseline held at **closedOk 113 / goldenCount 114**. **E2** owns the opponents-control H6 slice and X6 on abilities; E3+ retains H3, H4, broader H6, X2, X4, and remaining X1.

### Wave E2 (detail) — Opponents + ability ResolutionKind — shipped 0.9.1

**Detail SSOT:** [wave-e2-opponents-resolution-design](./2026-08-16-wave-e2-opponents-resolution-design.md).  
**Branch:** `wave-e2`.

**Shipped:** `ControllerRef::Opponents` parses/emits “your opponents control”; M.O.D.O.K. “Designed Only for Killing” is a typed static `ModifyPt`; `ResolutionKind` now covers abilities with CR 605 mana detection and quiet defaults; IR **0.9.1**; every GameLine fixture version-bumped; MSH goldens promoted; baseline ratcheted to **closedOk 115 / goldenCount 116**. This closes the opponents-control slice of H6 and X6 on abilities. **E3+** retains H3, H4, broader continuous H6 work, X2, X4, and remaining X1.

**Resolved in E3a (Training Regimen):** its filter now uses typed `MatchContext.hasCounter` for `+1/+1` (at least one), and `characteristics.keywords` no longer contains `"+1/+1_counters_on_them"`. The same strict `with …` gate intentionally reopened and demoted Cruel Alliance and Murdock's Crusade instead of retaining mana-value/toughness pseudo-keywords; the `0.10.0` baseline therefore records **closedOk 113 / goldenCount 114**, down from 115/116 with an explicit honesty-first exception.

### Wave E3a (detail) — Counter filter + plural NP — shipped 0.10.0

**Detail SSOT:** [wave-e3a-counter-filter-plural-np-design](./2026-08-16-wave-e3a-counter-filter-plural-np-design.md).  
**Branch:** `wave-e3a`.

**Shipped:** typed `hasCounter` on NP `with … counters`; strict CR 702 keyword gate; plural card-type heads; Training Regimen clean; IR **0.10.0**; baseline **closedOk 113 / goldenCount 114**.

### Wave E3 growth (detail) — Catalog climb — shipped 0.11.0

**Detail SSOT:** [wave-e3-growth-catalog-climb-design](./2026-08-16-wave-e3-growth-catalog-climb-design.md).  
**Branch:** `wave-e3-growth`.  
**Exit report:** [msh-post-e3-growth-2026-08-16](../reports/msh-post-e3-growth-2026-08-16.md).

**Shipped:** catalog peels under existing IR (CP1 untyped, CP2 power_up, CP3 activated, CP4 saga/trigger/modal); IR **0.11.0**; all GameLine fixtures version-bumped; MSH goldens promoted; baseline ratcheted to **closedOk 129 / goldenCount 130** (**45.9%** of 281; open **152**; wave **+16** vs 113). Quality gate unchanged. Aspirational band **180–230** was not reached — remaining volume is IR-blocked or residual catalog, not a honesty-gate miss.

**0.12 park (do not smuggle):**

| Need | Examples |
|------|----------|
| H3 nested copy | Echo / Scientist Supreme copy ability; Shuri artifact-becomes-copy |
| `Effect::Or` / cost Or | Ant-Man Food or Treasure; additional cost discard-or-pay |
| Draw recipient / who | Target player draws four; Armor Wars I opponents draw |
| Token / Each / XDef | Attacking creature tokens; put a counter on **each**; Armor Wars III greatest MV; Doc Samson Add X |
| Ability-cost reduction | Hulk Power-up static; Raft Security Officer |
| Other nodes | Kang extra turn; Thanos odd/even; Nick Fury transform; White Tiger quoted token; Stature Put X; delayed next-cast copy; remove-counter; modal double P/T; remaining saga chapters |

**E3b+** owns H3, H4, residual H6, X1/X2/X4, P3, and peels those nodes enable.

### Post-E2 backlog (next steps — park here, do not hotfix ad hoc)

Tracked after Wave E2 final review + corpus triage. Prefer a **named slice** (E3a / E3b …) at wave start rather than drive-by peels.

#### Priority A — match / NP honesty (blocks clean 1.0 filters)

| ID | Issue | Target | Owner |
|----|--------|--------|-------|
| **P1** | NP `with …` smuggles non-keywords into `characteristics.keywords` (Training Regimen: `+1/+1_counters_on_them`) | Typed counter predicate on `ObjectMatch` / `MatchContext` (e.g. hasCounter `+1/+1` ≥ 1); refuse unknown “with” tails as Unknown/gap — **do not grow keyword whitelist** | **0.10 E3a ✅** → reinforced by **0.13 F/M2** + **1.0** prose audit |
| **P2** | Sentence-initial plural card types still fail capitalization / `is_card_type` guard (`Artifacts you control…`, enchantments, lands, vehicles) while singulars + hand-maintained whitelist (`creatures`) work | Route guard through existing `was_plural` / singularize-before-type-check — one generic fix, not more whitelist words | **0.10 E3a ✅** |
| **P3** | Residual empty `Filter {}` ObjectRefs (PutCounters hosts, GrantAbility.to, XDef.of, Iron Fist grant-body dealer) | Prefer `Source` or real filters; grant-body dealers may need “enchanted creature” deixis, not ability Source | **0.12 E3b+** |

#### Priority B — Wave E3+ smells (roadmap table)

| ID | Smell | Notes |
|----|--------|-------|
| **H3** | `CopySpec.abilities: Vec<String>` | Nested `Ability` / keyword refs |
| **H4** | Opaque `KeywordAction` bridge | Prefer real Effect/cost/grant atoms where corpus allows |
| **H6 residual** | Continuous / static beyond opponents-control | Layers 611/613 growth; not only M.O.D.O.K. |
| **X1** | `functionsIn` / zone-of-function on abilities | 113.6 |
| **X2** | Link groups (607) | Beyond deixis `SameAs` |
| **X4** | Prevention (615) | Typed nodes |

#### Priority C — Wave F / 1.0 (domain + hard gate)

| ID | Issue | Owner |
|----|--------|-------|
| **M2 / M3** | Keywords + counters as registry IDs — rejects pseudo-keywords like P1 | **0.13 F** |
| **M1 / M4–M7** | Types/subtypes enums, mana AST, payment/additional conditions, ability-word policy | **0.13 F** |
| **G audit** | CI: no prose-shaped strings under abilities/effects/costs/triggers; schema contracts for `resolution` / `ControllerRef` | **1.0.0** |
| **Schema docs** | `game-line.schema.json` still loose (`additionalProperties`); document `Opponents` / ability `resolution` when tightening | **1.0.0** (or opportunistic earlier) |
| **MSH 281/281** | Full-set closedOk | **1.0.0** (signed with G) |

#### Priority D — corpus / tooling (not IR bumps)

| ID | Issue | Notes |
|----|--------|-------|
| **D1** | Ability-word pollution into face `keywords` (Hawkeye Net/Explosive/…) | Presentational vs 702; often **M7** / policy |
| **D2** | Partial Unknown cards still valuable (Shang-Chi, Villainous Hideout, Hawkeye incomplete frames) | Close when peels exist; do not force closedOk |
| **D3** | Repo-wide `cargo fmt` / clippy drift | Not a wave gate; clean when touching files |
| **D4** | Stale docs rows (e.g. `effect-string-gaps.md` still listing AddMana spend strings) | Refresh when next E/F doc pass runs |

**Suggested order:** **0.12 E3b+** → **0.13 F** → **1.0.0** (prose gate + **281/281**). **0.10 E3a** and **0.11 E3 growth** are shipped.

#### Corpus gaps → wave home (MSH post-E2 report)

Source: `reports/msh-closed-2026-08-16-wave-e2/gaps-topk.md` (closedOk **115** / open **166**).  
These are **diagnostic buckets**, not new smells. Most closedOk gains come from **effect/trigger peels** (catalog growth), not from inventing new IR waves. Map before picking the next slice:

| Gap shape (count) | What it usually means | Roadmap home | ClosedOk leverage |
|-------------------|----------------------|--------------|-------------------|
| `gap.other` (**121**) — esp. `untyped effect` (~55) | Missing effect peels / compound sentences; catch-all | **Catalog growth** under E3+ (effect_text + patterns); split templates only when a CR-shaped IR hole appears (then H3/H4/H6/X*) | Highest volume; pick top templates per checkpoint, not one mega-wave |
| `gap.power_up` (**16**) | Marvel “Power-Up” / once-per-game frames | **E3+ catalog** (limits already exist); IR only if limits/emit insufficient | High, localized |
| `gap.activated` (**13**) | Activated peels incomplete (cost reduction, copy ability, X-mana, become copy, …) | **E3+ catalog**; some touch **H3** (copy) / **H4** / cost **M6** later | Medium–high |
| `gap.saga_chapter` (**10**) | Saga chapter peels / plan effects | **E3+ catalog** (SagaChapter exists); effects inside chapters = same as `gap.other` | Medium |
| `gap.trigger_when` / `whenever` / `at` (**10+10+3**) | Shell OK, payoff or event incomplete | Continue **trigger-shell payoffs** style work under E3+; incomplete `EventExpr` = trigger catalog | Medium; already partially invested |
| `gap.no_diagnostics` (**8**) | Emit mismatch / soft fail without opaque diag | **Tooling + honesty** (D / G); investigate case-by-case | Low count, high confusion |
| `gap.ability_word` (**6**) | Ability word + body not peeled; face keyword pollution | Body → E3+ peels; pollution → **F / M7** (D1) | Low–medium |
| `gap.modal_choose` (**5**) | Choose frame typed in D2; **mode effects** still Unknown | **E3+ catalog** (mode payoffs), not reopen H2 | Medium on those cards |
| `gap.static_as_long_as` / `static_pump` (**4+2**) | Continuous / conditional static | **H6 residual** (+ **P2** if plural subject fails) | Medium; ties to E3a/E3b continuous |
| `gap.spell_effect` (**2**) | Spell ability effects | **E3+ catalog** | Low |
| `gap.boast` / `sneak` (**1+1**) | Keyword-action-like special frames | Prefer **H4** / keyword catalog; Explicit Unknown OK until corpus force | Low |
| `gap.replacement` (**1**) | Replacement peel gap | **D1 leftovers** / replacement catalog growth | Low |

**How to schedule (do not invent Wave “Gaps”):**

1. **0.10 E3a** — honesty NP (**P1/P2**) ✅.  
2. **0.11 growth checkpoints** — chew `gap.other` / `activated` / `power_up` / saga / triggers ✅ (Actual 129).  
3. **0.12 E3b** — IR only when templates need H3/H4/H6/X*/P3.  
4. **0.13 F** — domain registries / ability words.  
5. **1.0.0** — G audit **and** `closedOk == 281` (signed together).

**Anti-pattern:** treating `gap.other` as one feature. It is a **queue of templates**; each checkpoint closes a handful under the current IR.

### Waves E3+–G

Detailed specs at wave start **refine shapes only**; do not reopen **Locked decisions** without a changelog row. Contract: none of **C / H / X / M / L** dropped before 1.0.0.

## Bullseye acceptance (end state vignette)

After A–C (minimum) and fully by 1.0:

- `who` / `dealer` = `Source` (no `source_name`, no empty `Filter`)
- No `may_sacrifice_or_discard`, no `extra: ["Sacrifice…"]`
- One typed `Or(Sacrifice, Discard)` shared by may-action and activation cost
- “When you do” is a reflexive follow-up (When), not a template kind
- Emit reconstructs oracle English; closedOk holds

## Non-goals until after 1.0

- Perfect CR coverage of every obscure mechanic (may remain `Unknown` **gap** without English)
- Runtime solvers: 608 resolution engine, 704 SBA across objects, 613 full layer engine, 616 multi-object replacement order
- Replacing face name/type line as card identity
- Multilingual emit (English-first emit is fine; IR stays language-neutral)

## Success criteria for 1.0.0

1. Schema + rust IR: no gameplay field typed as free English for costs, triggers, replacements, may-frames, or modal choose  
2. Corpus audit script fails CI if prose-shaped strings appear under abilities/effects/costs/triggers  
3. Authoring test: construct Bullseye-class cards from typed nodes only  
4. **MSH `closedOk == 281` (100% of set)** — pin in `fixtures/corpora/baselines/msh.json`; never by reintroducing English into IR  
5. `Unknown` nodes carry no oracle text payload  
6. CR checklist: every C/H/X item closed or Explicit Unknown gap; M items registry-backed  

**1.0.0 is signed only when (1–3, 5–6) and (4) are all true.**

## Implementation order

1. Roadmap **Locked decisions** are the SSOT for agents  
2. **Wave A** — done (`0.5.0`)  
3. **Wave B** — done (`0.6.0`)  
4. **Wave C** — done (`0.7.0`)  
5. **Wave D1 / D2** — done (`0.8.0` / `0.8.1`)  
6. **Wave E1 / E2** — done (`0.9.0` / `0.9.1`)  
7. **0.10.0 E3a** — done (P1 + P2)
8. **0.11.0 E3 growth** — done (catalog peels; Actual closedOk **129**)  
9. **0.12.0 E3b+** — done (**0.12.0**)  
10. **0.12.1 E12** — done (E3b park closure)  
11. **0.13.0 F** — domain registries / M1–M7 (**in progress**)  
12. **1.0.0** — G audit **+** MSH **281/281**  

See **MSH closedOk ladder** + **Post-E2 backlog** + **Corpus gaps → wave home**.

