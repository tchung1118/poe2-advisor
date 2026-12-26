---
id: E
status: open
depends_on: [W0]
---
# E Curation

**Goal:** collect the reference and eval builds the engine, the bar and the
MVP check are measured against.

**Read** (nothing else): [curation.md](../curation.md#sets),
[curation.md](../curation.md#mvp-targets),
[curation.md](../curation.md#collection-rules).

**Owns:** `ref/`, `eval/` (and `eval/backtest/` for goal 1).

**Inputs/fixtures:** `fixtures/ref-sample.toml` shows the file shape.
Follow the collection rules for sources; every build needs a source.

**Done when** ([curation.md](../curation.md#done-when)):
The targets are met, every build imports
([pob-codes.md](../pob-codes.md)), and the user has approved the PR.

**Don't touch:** `crates/build` (C), `tools/answer-key/` (D),
`config/standard.toml` (G).
