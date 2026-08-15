# MSH honest wave 5 — self-name triggers + tipable clause families

**Date:** 2026-08-15  
**Status:** Approved (execute — user: “go for 100% aplica la siguiente oleada”)  
**Goal:** Raise MSH `honestOk` by classifying self-name triggers and converting high-volume clause paths to typed IR + emitters.  
**Companion:** [wave 4](./2026-08-15-msh-honest-wave4-design.md)

## Decisions

| Decision | Choice |
|---|---|
| Self-name triggers | Named events (`etb_named`, …) with **subject** in `when.text` (operand only — not full raw when) |
| Put-on-name | `ObjectRef::Filter { text }` + emit text |
| Multi gains UEOT | Allow `and`-joined keywords in `try_gains_keyword_ueot` |
| Tap | New `Effect::Tap { filter }` for short forms |
| Out | Full `complex`/investigate/teamwork; opaque legendary creates |

## Success

`honestOk`/`goldenCount` up; `mismatch` ~0; no `event=raw` emit.
