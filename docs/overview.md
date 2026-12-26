# Overview

> One page. Read once. Component docs hold the details; this page only links
> to them.

## Why

A personal, non-commercial tool for PoE2 players. Its rule: **no invented
numbers.**

- **MVP (goal 3):** given an ascendancy and/or a skill, suggest a build that
  passes a measurable endgame bar on modest gear:
  - T15 maps;
  - pinnacle bosses, which come first;
  - modest gear.
- **Later (goal 1):** when patch notes drop, which starters are likely to be
  strong, and why. See [later/goal1-starters.md](later/goal1-starters.md).
- **Later (goal 2):** budgets in divines. Not designed; only an optional cost
  field is reserved.

## Anti-goals

- A number with no traceable source.
- A confident number for a mechanic the engine doesn't implement.
- Calling a build "works" when it fails the bar.
- Presenting a meta guess as fact.
- Scraping against site rules.

## Shape

```
 sources ──► snapshot (per game version, cite_ids) ──► engine (own calculator)
 (RePoE, GGG tree,                                       │ evaluate · explain · coverage
  wiki, poe.ninja)                                       ▼
                         builds (PoB import) ──► advise: problems · gear profile · optimizer
                                                         │
                                ops (status, query, import, evaluate, explain, suggest, compare, check)
                                    ├── MCP server ──► backrooms agent (the only LLM; must pass `check`)
                                    └── CLI (--json) ──► you, scripts
```

## Components

| Component | One line | Doc |
|---|---|---|
| Contracts | Shared types: Snapshot, Build, Evaluation, Evidence, traits | [contracts.md](contracts.md) |
| Data sources | Fetch, cache and version game data; build snapshots | [data-sources.md](data-sources.md) |
| Engine | Our calculator: hits, DoT, triggers, defences; coverage; explain | [engine.md](engine.md) |
| Problems and bar | What a build must solve, and the thresholds | [problems-and-bar.md](problems-and-bar.md) |
| Gear profile | Mid-tier rares + core mods; ≤2 uniques; core uniques kept | [gear-profile.md](gear-profile.md) |
| Suggest | Chassis → re-gear → optimize → evaluate → report | [suggest.md](suggest.md) |
| PoB codes | Import/export PoB codes; reverse stat translation | [pob-codes.md](pob-codes.md) |
| Answer key | PoB run once, numbers frozen as test fixtures | [answer-key.md](answer-key.md) |
| Curation | Reference and held-out eval builds | [curation.md](curation.md) |
| Agent interface | Ops, MCP, CLI, `check`, project skill, backrooms bootstrap | [agent-interface.md](agent-interface.md) |

Planning: [work-plan.md](work-plan.md). Paths and owners:
[stack-and-layout.md](stack-and-layout.md). Risks: [risks.md](risks.md). Why things are the way they are:
[decisions.md](decisions.md). What's still open:
[open-questions.md](open-questions.md). Verified facts about sources:
[research.md](research.md).

## Glossary

| Term | Meaning |
|---|---|
| **cite_id** | A pointer to a source row (repo + ref + path + key) |
| **Snapshot** | Normalized game data for one game version |
| **Coverage** | The share of a build's stats the engine understands |
| **Gate / trade-off** | A pass/fail problem / one that's maximized under the gates |
| **Chassis** | The closest reference build; sets the defence style and damage-scaling type |
| **p25** | The 25th percentile of reference builds; the default threshold |
| **Core mod / core unique** | A mod allowed above the tier cap / a unique the build's mechanism needs |
