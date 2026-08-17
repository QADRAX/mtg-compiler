# MSH corpus — post E3 growth exit (IR 0.11.0)

**Date:** 2026-08-16  
**Branch:** `wave-e3-growth`  
**IR:** **0.11.0**  
**Command:** `node packages/js/mtg-scryfall/scripts/corpus.mjs --set msh --out reports/msh-closed-2026-08-16-e3-growth-exit`

| Metric | Value |
|--------|------:|
| Cards | 281 |
| closedOk | **129** |
| % of 281 | **45.9%** |
| open | **152** |
| goldenCount (baseline live) | **130** |
| typedRatioAvg | 0.783 |
| withClause / withOpaqueEffect / withRaw | 0 / 0 / 0 |

**Baseline pin:** `fixtures/corpora/baselines/msh.json` — `closedOk: 129`, `goldenCount: 130` (**45.9%** of 281). Pin matches live (`check-baseline msh` ok).

**Artifacts:** `reports/msh-closed-2026-08-16-e3-growth-exit/` (gitignored)

## Checkpoint ladder (this wave)

| CP | Focus | closedOk | Δ |
|----|--------|--------:|--:|
| CP0 | post-E3a snapshot | 113 | — |
| CP1 | untyped / other | 114 | +1 |
| CP2 | power_up | 118 | +4 |
| CP3 | activated | 123 | +5 |
| CP4 | saga / trigger / modal | 129 | +6 |
| Exit | IR 0.11.0 + promote | **129** | +16 vs CP0 |

Aspirational roadmap band for 0.11 was **180–230**. Honest Actual is **129**. Quality gate unchanged; remaining volume parked rather than smuggled.

## Top gap shapes (exit)

| count | shape | sample cards |
|---:|---|---|
| 119 | `gap.other` | ant-man-s-army, avengers-assemble, baron-helmut-zemo, black-widow-super-spy, bruce-banner-the-incredible-hulk |
| 11 | `gap.no_diagnostics` | crossbones-malicious-mercenary, depower, hero-in-training, human-torch-johnny-storm, justice-vance-astrovik |
| 9 | `gap.activated` | arnim-zola-bio-fanatic, doc-samson-super-psychiatrist, echo-perceptive-prodigy, iron-lad-diverging-destiny, iron-man-armor |
| 9 | `gap.saga_chapter` | armor-wars, origin-of-the-avengers, the-coming-of-galactus, the-super-hero-civil-war, world-war-hulk |
| 8 | `gap.trigger_when` | crimson-operative, elektra-daughter-of-the-hand, red-guardian-super-soldier, secret-invasion, super-villain-lockup |
| 7 | `gap.power_up` | hulk-gamma-goliath, kang-the-conqueror, nick-fury-agent-of-s-h-i-e-l-d, stature-size-shifter, thanos-the-mad-titan |
| 6 | `gap.modal_choose` | atlantis-attacks, avengers-disassembled, call-damage-control, epic-fight, hulk-smash |
| 6 | `gap.trigger_whenever` | fin-fang-foom, iron-fist-living-weapon, kid-loki, the-serpent-society, the-thing-ben-grimm |
| 5 | `gap.ability_word` | ghost-spectral-saboteur, hawkeye-master-marksman, reptil-dinomorpher, taskmaster-mercenary-mimic |
| 4 | `gap.static_as_long_as` | beast-erudite-aerialist, doctor-doom, killmonger-scourge-of-wakanda, undercover-skrull |

`untyped effect` still **54** (CP0: 55). Highest remaining volume is catalog + IR-blocked templates, not a missing honesty gate.

## 0.12 park list

Do **not** force these under existing IR:

| Family | Park | Why |
|--------|------|-----|
| Choice / Or | Ant-Man's Army Food **or** Treasure | no exclusive `Effect::Or` |
| Draw recipient | `Target player draws four cards` | `DrawCards` has no non-default recipient |
| Token filter | Attacking creature tokens have first strike | no positive token predicate |
| Additional cost | discard a card **or** pay {M} | `AdditionalCost` cannot carry `CostCombo::Or` |
| Power-up | Hulk static ability-activation cost reduction | `SpellsCostLess` is cast-only |
| Power-up | Kang extra turn; Thanos odd/even MV; Nick Fury look/transform; White Tiger quoted token; Stature `Put X` | missing nodes |
| H3 | Echo / Scientist Supreme copy ability; Shuri artifact-becomes-copy; nested copy | `CopySpec` nested abilities |
| Activated | Doc Samson Add X (power); Iron Man Armor becomes+quote; Arnim Zola; Iron Lad reveal-if-type; Raft cost reduction; Loki delayed next-cast copy; Powerful Broker for-each-kind | XDef / CondPred / cost-reduction / delayed copy |
| Saga | Armor Wars I (optional draw-for-each + opponents draw); Armor Wars III (`GreatestAmong`); Origin / Galactus / Civil War / World War Hulk remainders | `DrawCards` who/optional; `XDef`; chapter bodies |
| Quantity | Political Triumph / Origin III put a counter on **each** creature | no `QuantitySpec::Each` |
| Modal | Epic Fight / Hulk Smash / Atlantis Attacks mode bodies | double P/T, teamwork leftovers |
| Other | Mister Hyde remove-a-counter | no remove-counter IR |

**Next work:** **0.12.0 E3b+** (H3/H4/residual H6/X*/P3 as templates demand + peels they enable). Residual 0.11.x hotfix only if a peel continues under existing IR.
