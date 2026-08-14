# MSH Corpus Layer B — Implementation Plan

> Spec: `docs/superpowers/specs/2026-08-14-msh-corpus-layer-b-design.md`

**Goal:** Local bulk ingest + `corpus --set msh` reports (gitignored); triage-ready gaps-topk.

**Architecture:** I/O in CLI; core `compile`/`validate` unchanged.

## Tasks

1. CLI `ingest-bulk` — download oracle_cards + meta.json (gitignored path)
2. CLI `corpus --set msh` — resolve MSH oracle-unique via search id index / set cache, compile, write reports
3. Update `fixtures/corpora/README.md` + optional committed baseline note after first run
