# Data sources and snapshots (`crates/sources`, `crates/snapshot`)

> Fetch, cache and version game data, and build `Snapshot`s.
> Owner: stream A · Depends on: [contracts.md](contracts.md) · Facts and
> quirks: [research.md](research.md) · Budget: 8 KB

## Precedence

**For game data:** RePoE (game files) → GGG tree export → wiki (text, drop
sources, notes). If RePoE and the wiki disagree, keep both and flag the
difference.

**Other sources:** poe.ninja (currency prices; unique prices if found) and the
GGG ladder (goal 1, optional) are listed in the table below.

**Nothing beyond the table is ingested.** poe2db.tw and the trade site never are.

## Sources

| Source | Fetch | Raw cache | Refresh |
|---|---|---|---|
| RePoE `repoe-fork/poe2` | `git clone --filter=blob:none`; check out the commit "Export <ver>" | `$POE2A_DATA/raw/repoe/<ver>/` | New commit (poll daily) |
| GGG tree export | Release tag download | `raw/ggg-tree/<tag>/data.json` | New release |
| Wiki Cargo | `api.php?action=cargoquery`, `limit=500&offset=`, `_pageName` aliased, UA `poe2-advisor/<ver> (personal tool)`, **≤1 request/second** | `raw/wiki/<date>/<table>.jsonl` | Weekly; daily after a patch |
| Wiki notes (goal 1) | `action=parse&page=Version_<x>&prop=wikitext` | `raw/notes/<x>.wikitext` | New `versions` row |
| poe.ninja economy | `/poe2/api/economy/exchange/current/overview?league=…&type=Currency` | `economy/<league>/<ts>.json` | Daily during a league |
| GGG ladder (goal 1, optional) | OAuth `client_credentials`, credentials from env only | `ladder/<league>/<ts>.json` | Every 6 hours |

## Snapshot build

- `poe2a snapshot fetch` gets the raw data. `poe2a snapshot build <ver>`
  turns raw data into `snapshots/<ver>.json.zst`.
- **Deterministic:** the same raw input gives byte-identical output.
- Raw data is read-only.
- **Schema checks at ingest:** unexpected RePoE or wiki shapes fail loudly.
- Every record gets a `Source` and a `cite_id` ([contracts.md](contracts.md)).

## Version mapping

- A **patch** is a wiki `versions` row.
- Its snapshot is the **last RePoE export for that version committed before
  the next patch's date**.
- Its tree is the **latest GGG tag ≤ the patch's major.minor**.
- The index lives at `snapshots/index.json` and can be overridden by hand.

## Network etiquette

- Only this stream hits the network hard.
- Tests use `fixtures/`, never the network.
- Licence: wiki data is non-commercial ([open-questions.md](open-questions.md),
  Q4).

## Done when (stream A)

- `poe2a snapshot fetch` and `poe2a snapshot build 1.0.1.2.2` are
  deterministic and match the `Snapshot` contract.
- Schema checks run at ingest.
- `fixtures/` gains small data slices from **two game versions**, for the
  goal 1 diff later.
