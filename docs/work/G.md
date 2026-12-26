---
id: G
status: open
depends_on: [F2, F3, F4, F5, C, D, E]
---
# G Gear profile and the bar

**Goal:** problems, thresholds, the "not too expensive" gear profile and
core-unique detection, with the standard configs.

**Read** (nothing else): [problems-and-bar.md](../problems-and-bar.md#thresholds),
[problems-and-bar.md](../problems-and-bar.md#calibration-test),
[gear-profile.md](../gear-profile.md#rares).

**Owns:** `crates/advise/{problems,gear_profile,core_detect,thresholds}`,
`config/standard.toml`.

**Inputs/fixtures:** `fixtures/` builds; reference builds from E, PoB round
trip from C, expected values from D. G can start developing once F2, F3 and
E merge; it is done only after F4, F5, C and D merge too.

**Done when** ([gear-profile.md](../gear-profile.md#done-when-stream-g)):
- Core-unique detection on the reference builds matches the `core_uniques`
  marks from curation.
- The calibration test passes
  ([problems-and-bar.md](../problems-and-bar.md#calibration-test)).
- Re-geared reference builds pass the PoB round trip
  ([answer-key.md](../answer-key.md#which-builds)).

**Don't touch:** `crates/engine` (F), `crates/build` (C), `ref/` (E),
`crates/advise/{optimizer,suggest}` (H0, H).
