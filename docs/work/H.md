---
id: H
status: open
depends_on: [G, F4, F5, H0, C]
---
# H Suggest

**Goal:** the `suggest` pipeline: take the bar and gear profile, run the
search, and produce a report with honest limits and a PoB export.

**Read** (nothing else): [suggest.md](../suggest.md#pipeline),
[suggest.md](../suggest.md#output),
[suggest.md](../suggest.md#honest-limits-always-in-the-report).

**Owns:** `crates/advise/suggest/`.

**Inputs/fixtures:** `eval/` pairs (E), the optimizer (H0), problems and
thresholds (G), PoB export (C). Hit-only pairs can be checked as soon as G
and F3 merge.

**Done when** ([suggest.md](../suggest.md#done-when)):
At least 4 of 5 held-out eval pairs pass the bar. Failures are reported with
the problems they missed. A backrooms agent run on 2-3 pairs passes `check`.

**Don't touch:** `crates/advise/optimizer` (H0),
`crates/advise/{problems,gear_profile,thresholds}` (G), `crates/engine`,
`eval/` (E).
