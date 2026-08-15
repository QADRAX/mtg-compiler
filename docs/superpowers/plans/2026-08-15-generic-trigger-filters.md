# Generic trigger filters — Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans (or implement directly when user said “go”).  
> **Goal:** Phase-1 parametric triggers per [design](../specs/2026-08-15-generic-trigger-filters-design.md).

**Architecture:** Extend `ObjectFilter` + `TriggerEvent.counter`; parse/emit NP+event; migrate flat MSH keys; promote goldens.

### Task 1: IR fields
- [ ] Add filter flags + `TriggerEvent.counter`
- [ ] Unit helpers / serde defaults

### Task 2: Emit NP + when
- [ ] `emit_object_filter_np` + parametric arms in `emit_when`
- [ ] Tests for Villain ETB / put_counter / cast Villain spell

### Task 3: Compile parse
- [ ] Replace flat `named_trigger` entries with filter builders
- [ ] Update `modal_teamwork` Hero ETB

### Task 4: Verify + promote
- [ ] `cargo test -p mtg-compiler`
- [ ] `promote-set msh` + `check-baseline msh`
