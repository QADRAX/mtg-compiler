# MSH honest wave 4 Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Named trigger catalog + typed emitters (no raw `when.text` emit).  
**Spec:** `docs/superpowers/specs/2026-08-15-msh-honest-wave4-design.md`

## Status

**Implemented** (2026-08-15): `honestOk` 26→60, `goldenCount` 25→59, `mismatch` 0.

### Done
1. `triggered_generic::classify_trigger` — P0/P1 named events
2. `wording::emit_trigger_event` catalog + Equip / Enchant / EntersTapped / Power-up / Attach / spell Damage
3. Damage pattern restricted to whole-paragraph card-name spells
4. Refuse incomplete put/scry compounds (`and …`)
5. Unit tests + `promote-set msh` + baseline ratchet
