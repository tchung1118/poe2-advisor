# poe2-advisor

Suggests Path of Exile 2 builds that hold up in the endgame (T15 maps and
pinnacle bosses) on modest gear. Every number is computed by our own engine
from real game data and cites its source.

**Status:** design approved in parts; nothing built yet.

## What it does (MVP)

- **Input:** an ascendancy and/or a main skill.
- **Output:**
  - a passive tree, gear (mid-tier rares, a few core mods, core uniques) and
    gem setup;
  - a pass/fail table of the problems the build has to solve, with
    resistances, max hit and pinnacle-boss DPS as the main ones;
  - a PoB code you can open yourself.
- **Explain:** `poe2a explain` prints any number as a step-by-step
  calculation with cited inputs.
- **Use it from a backrooms agent session through MCP**, or run the CLI
  directly.

Later: **patch notes → likely strong starters** (goal 1), and budget planning
in divines (goal 2).

## Quickstart (after the first milestones land)

```sh
scripts/bootstrap
poe2a suggest --asc <Ascendancy> --skill "<Skill>"
poe2a explain <build.json> --number bossing_dps
```

## Docs

- Start at [docs/overview.md](docs/overview.md).
- Agents: read [AGENTS.md](AGENTS.md) first.
- Decisions: [docs/decisions.md](docs/decisions.md). Open questions:
  [docs/open-questions.md](docs/open-questions.md).

## Data and credits

Game data comes from [RePoE (poe2)](https://github.com/repoe-fork/poe2)
(MIT), [GGG's passive tree export](https://github.com/grindinggear/poe2-skilltree-export)
and [poe2wiki.net](https://www.poe2wiki.net) (CC BY-NC-SA 3.0, so this
project is non-commercial). Path of Building (MIT) is used only to produce
frozen reference numbers for tests.
