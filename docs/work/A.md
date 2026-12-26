---
id: A
status: open
depends_on: [W0]
---
# A Ingest

**Goal:** fetch game data from the allowed sources and build deterministic,
versioned `Snapshot`s.

**Read** (nothing else): [data-sources.md](../data-sources.md#sources),
[data-sources.md](../data-sources.md#snapshot-build),
[contracts.md](../contracts.md#snapshot-produced-by-a-consumed-by-everyone).

**Owns:** `crates/sources/`, `crates/snapshot/`, and the real two-version
data slices added under `fixtures/`.

**Inputs/fixtures:** `fixtures/snapshot-mini/` (synthetic; shows the shape).
You are the only stream that fetches heavily: at most 1 request/second to
the wiki ([data-sources.md](../data-sources.md#network-etiquette)).

**Done when** ([data-sources.md](../data-sources.md#done-when-stream-a)):
- `poe2a snapshot fetch` and `poe2a snapshot build 1.0.1.2.2` are
  deterministic and match the `Snapshot` contract.
- Schema checks run at ingest.
- `fixtures/` gains small data slices from two game versions, for the goal 1
  diff later.

**Don't touch:** `crates/types` (open a contract PR instead), the engine,
the CLI front end (B), or other streams' fixtures.
