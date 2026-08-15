# Effect `String` field gaps

**Date:** 2026-08-15  
**Companion:** [Keyword actions + Effect string typing](../specs/2026-08-15-keyword-actions-effect-typing-design.md)

Inventory of remaining bare `String` / keep-text fields on `Effect` after waves 1–3 of that design. Each row is a model gap (lost tag) until typed.

| Field / kind | Proposed target | Owner |
|--------------|-----------------|--------|
| `AddMana.mana` / `spend_only` / `cant_spend_to` | mana / restriction AST | costs / mana IR (leave string) |
| `PutCounters.counter` | catalog id (`p1p1`, …) via `lexicon::normalize_counter` | wave 3 seed present; normalize-on-write deferred (do not mark unknown as `opaque_effect`) |
| `GrantKeyword.keyword` | catalog-checked 702 id | wave 3 radar `lexicon.unknown_keyword` |
| `GrantAbility.text` | nested `Ability[]` | effect-semantic-CR |
| `CreateToken.text` | omit when blueprint present | typed-effect-depth |
| `ReturnToBattlefield.what` | `ObjectRef` | follow-on tip wave |
| `CounterSpell` / `SearchLibrary` / `Return` / `LookOrReveal` / `Copy` | zone actions / ObjectMatch | effect-semantic-CR |
| `ChooseNewTargets.for_what` | `ObjectRef` | tip wave |
| `SpellsCostLess.spells` / `amount` | filter + mana | later |
| `OpponentsCantCast.during` | phase / step enum | later |
| `TransformPermanent.text` | residual → typed transform | later |
| `Attach.to` | `ObjectRef` / `EffectTo` | tip wave |
| `MaySacrificeOrDiscard.sacrifice` / `discard` | `ObjectFilter` | NP wave |
| `MayPay.cost` | mana string (OK) | leave |
| `IfCast.text` | residual only | cast-modifiers (done) |
| `BecomesCopy` / `Becomes` / `VariablePump` / `Continuous` | TypeChange / XDef / Duration | effect-semantic-CR |
| `Clause.verb` / `text` | last-resort opaque | keep |

**Closed in waves 1–3:** Scry/Surveil/Connive/Investigate → `KeywordAction`; Fight/Damage dealer / CantBeBlocked subject → `ObjectRef`; Discard/Sacrifice/LoseLife who → `Recipient`; LookAtTop/ReturnToHand zone → `Zone`; GainControl.duration → `Duration`.
