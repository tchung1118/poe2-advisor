---
id: C
status: open
depends_on: [W0]
---
# C PoB codes

**Goal:** import and export Path of Building codes, translate stats back to
snapshot ids, and validate builds.

**Read** (nothing else): [pob-codes.md](../pob-codes.md#import),
[pob-codes.md](../pob-codes.md#export),
[contracts.md](../contracts.md#build-produced-by-ch-consumed-by-the-engine-advise-and-ops).

**Owns:** `crates/build/` (`pob_code`, `stat_reverse`, `validate`).

**Inputs/fixtures:** `fixtures/builds/*.json` and `fixtures/snapshot-mini/`.
Real reference and eval builds come from E once merged; until then keep
those round-trip tests `#[ignore]`.

**Done when** ([pob-codes.md](../pob-codes.md#done-when)):
All reference and eval builds import, each with a per-build list of
unmatched lines. Round-trip tests pass.

**Don't touch:** `crates/types` (contract PR), `crates/engine`,
`ref/` and `eval/` (E).
