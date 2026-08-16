# MSH E3 growth CP2 — power-up compound peels

**Date:** 2026-08-16
**Branch:** `wave-e3-growth`
**IR:** `0.10.0` (unchanged)
**Artifacts:** `reports/msh-closed-2026-08-16-e3-growth-cp2/`

## Result

| Metric | CP1 | CP2 | Delta |
|---|---:|---:|---:|
| closedOk | 114 | **118** | **+4** |
| goldenCount (live) | 114 | **114** | 0 |
| `gap.power_up` | 16 | **7** | **-9** |

`check-baseline msh` passed with pin `closedOk=113`, `goldenCount=114` and live `closedOk=118`, `goldenCount=114`. No promote or baseline ratchet was run.

## Peels landed

1. **Starter — Abomination, Terrifying Titan:** `Put a +1/+1 counter on NAME. He fights up to one target creature an opponent controls.` Named hosts map to `Filter { kind: Source }` (emits the short name). `He`/`She`/`It fights` maps the subject to `ObjectRef::Source` with nominative emit.
2. **Captain Marvel:** `Put a +1/+1 counter and an indestructible counter on NAME` (existing dual-counter peel + named host).
3. **Hercules:** `Put a +1/+1 counter on NAME. He gains vigilance, indestructible, and haste until end of turn.` Grant subjects use nominative Source (`He gains`, not `him gains`).
4. **She-Hulk:** `Destroy up to one target artifact or enchantment. Put a +1/+1 counter on NAME.`
5. Compound bodies that already had atoms (`put` + draw / create / discard / return) now type through the Power-up frame once the source name is in scope.

Newly closable: **Abomination, Terrifying Titan**; **Captain Marvel, Earth's Protector**; **Hercules, Prince of Power**; **She-Hulk, Jade Defender**.

Human Torch's Power-up is now typed; the card stays open on an unrelated `emit_mismatch` (draw trigger).

The CP stopped at remaining templates that need new IR or have no likely additional close.

## 0.12 parks

- Hulk static — `Power-up abilities of other creatures you control cost {3} less to activate.` `SpellsCostLess` only models `less to cast`.
- Kang — extra turn + “power-up abilities can't be activated” that turn.
- Thanos — choose odd or even; destroy by mana-value quality.
- Nick Fury — look seven / put-from-among / optional DFC transform.
- White Tiger — named legendary token with quoted “can't be blocked by more than one creature.”
- Stature — `Put X +1/+1 counters` plus `can't be blocked if her power is 1 or less`.

Deferred (existing IR, not a 0.12 node): Hulk `Put five +1/+1 counters` (amount table is 1/2/3 only). The static still blocks a close.

## Verification

- Focused red/green tests covered the starter, dual counters, grant list, destroy-then-put, put-two-on-self, put-and-draw, and closedOk for the four new closes.
- `cargo test -p mtg-compiler --lib --manifest-path packages/rs/Cargo.toml`: **388 passed**.
- Release CLI build passed.
- Corpus: 281 cards, `closedOk=118`, `typedRatioAvg=0.768`, no raw/opaque smuggles.
