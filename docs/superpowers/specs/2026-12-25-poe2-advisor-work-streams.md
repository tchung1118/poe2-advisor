# PoE2 Advisor — Work Streams and Parallelism

Date: 2026-12-25 · Companion to [the core design](2026-12-25-poe2-advisor-core-design.md) (split out because of size). Section numbers are kept as §11.x. Other § references point into the core design.

## 11. Work streams, order and parallelism (rev 9) [Check — most important]

**Your goal:** several backrooms agents work on this at once, possibly
agents belonging to **other users**. That shapes the plan in three ways:

- **Agents share nothing but the GitHub repo.** Other users' agents don't
  see this conversation, my workspace or my memory. Everything an agent
  needs must be **in the repo**: this spec, the plan, `CLAUDE.md`, and one
  **self-contained brief per work item**.
- **Contracts first.** Shared types and formats are written and merged
  **before** anything runs in parallel. After that, each stream builds
  against committed **fixtures**, never against another stream's unmerged
  code.
- **Streams own separate files** so they don't collide: one crate per
  stream, and inside the engine one file per mechanic.

### 11.1 Dependency graph

```
                                  W0  Foundation + contracts  (serial, 1 agent, first)
                                   │
   ┌──────────────┬──────────────┬─┴────────────┬──────────────┬──────────────┬──────────────┐
   ▼              ▼              ▼              ▼              ▼              ▼              ▼
 A Ingest      B Agent        C PoB codes    D Answer key   E Curation     F1 Engine      H0 Search
 (sources,     interface      import/export  harness        ref + eval     core (mods,    framework
 snapshot)     (ops, MCP,     + reverse      (PoB headless, builds         aggregation,   (vs a toy
               CLI, check,    stat transl.)  Lua, manual)   (+ your        breakdown,     objective)
               skill)                                       review)        coverage,
   │              │              │              │              │           enemy models)
   │              │              └──────┬───────┴──────┬───────┘              │
   │              │                     ▼              ▼                      │
   │              │              real builds      expected values              │
   │              │              imported         per build                    │
   │              │                     └──────┬───────┘                      │
   │              │                            ▼  (validation input)          │
   │              │              ┌─────────────┴──────────────┬───────────────┘
   │              │              ▼                            ▼
   │              │        F2 Defences (P1–P4)          F3 Hits (P5/P6 hit part)
   │              │              │                            │
   │              │              │               ┌────────────┴────────────┐
   │              │              │               ▼                         ▼
   │              │              │         F4 DoT / ailments          F5 Triggers
   │              │              │         (needs hit damage)         (needs hit/crit rates)
   │              │              └───────────────┴──────────┬──────────────┘
   │              │                                         ▼
   └──────────────┴────────────────────────────────►  G Gear profile + core detection
                                                        + p25 thresholds (needs E)
                                                            │
                                                            ▼
                                                      H Suggest (H0 + G + engine)
                                                            │
                                                            ▼
                                                      MVP check in a backrooms session
  Off the critical path, any time after W0:  J1 notes parse/validate (goal 1);  later J2 differ (needs A)
```

**Critical path:** W0 → F1 → F3 → F4/F5 → G → H. Everything else runs
beside it. The engine (F1–F5) is the longest chain, so it should get the
strongest agents and the earliest start.

### 11.2 Waves (what can run at the same time)

| Wave | Items (one agent each) | Can start when | Max agents |
|---|---|---|---|
| **0** | **W0 Foundation** | Now (after plan approval) | 1 |
| **1** | A Ingest · B Agent interface · C PoB codes · D Answer key · E Curation · F1 Engine core · H0 Search framework · (J1 notes, optional) | W0 merged | 7–8 |
| **2** | F2 Defences · F3 Hits | F1 merged. They can **develop** against fixtures right away; their "within 2%" check needs C + D + E merged | 2 (+ wave-1 stragglers) |
| **3** | F4 DoT · F5 Triggers · G Gear profile | F4/F5: F3 merged. G: F2 + F3 + E merged | 3 |
| **4** | H Suggest integration → MVP check | G + F4 + F5 merged (for DoT and trigger pairs; hit-only pairs can be checked after F3) | 1–2 |
| Later | P7 recovery · P8 ailments/stun · minions · totems · goal 1 (J2 differ, starters, backtest) | MVP | many |

### 11.3 W0 Foundation (serial, must come first)

W0 is small, but everyone builds on it, so it gets reviewed carefully. It
contains:

- **The Cargo workspace with every crate created as an empty stub**: types,
  sources, snapshot, engine, build, advise, ops, report, mcp, cli. After W0,
  no stream needs to edit the root `Cargo.toml` except to add a dependency
  to its own crate.
- **`types` crate, the contracts.** These are the only cross-stream
  interfaces:
  - `Snapshot` (gems, skills per level, mods with tiers, passives with stat
    ids, uniques, base items, stat translations, monster stats), `Source`,
    and `cite_id`;
  - `Build` (§6.6), `Evaluation`/`ProblemResult`, `Breakdown` (the explain
    tree), `Evidence`, `Coverage`;
  - the `Engine` trait (`evaluate(build, snapshot, config) -> Evaluation`)
    and the `Ops` trait (§10.1);
  - the expected-values file format (D's output), the `ref/`/`eval/` YAML
    format (E's output), and standard configs plus enemy-model parameter
    names.
- **JSON schemas** generated from those types into `schemas/`.
- **Fixtures**:
  - a small hand-made `fixtures/snapshot-mini/` (a few gems, mods, passives,
    one unique, a monster-stats row), written to the `Snapshot` contract;
  - 2 or 3 hand-made builds in `Build` JSON;
  - 1 sample expected-values file.

  Every stream can test against these on day one.
- **Repo rules for agents:**
  - `CLAUDE.md` (how to bootstrap, test and publish; "build against
    fixtures, not other streams' branches");
  - `CONTRIBUTING.md` (one stream per PR stack, contract-change process);
  - CI (fmt, clippy, test) and `scripts/bootstrap`.
- **Work-item briefs** (§11.5), one per item in waves 1–4.

### 11.4 Rules that keep parallel agents out of each other's way

1. **Ownership by path.** Each stream owns its crate and its folders, for
   example E owns `ref/` and `eval/`, and D owns `tools/answer-key/` and
   `fixtures/answer-key/`. A PR that touches another stream's paths needs
   that stream's go-ahead.
2. **Contract changes are their own PR.**
   - Only `types` and `schemas/` change in it, with a note on who's
     affected.
   - Additive changes (a new optional field) merge quickly.
   - Breaking changes need agreement from the affected streams.
3. **The engine is split by file so its streams don't conflict.**
   - Each mechanic lives in `engine/src/mechanics/<name>.rs` and **registers
     its own stat ids** with a registry; there's no central stat table to
     fight over.
   - F2–F5 add new files and rarely touch shared ones.
4. **Fixtures before integration.**
   - A stream proves its work against fixtures first.
   - Integration tests that need another stream's real output (for example
     F3 checking real reference builds within 2%) are marked `#[ignore]`
     until those inputs merge, then switched on in a small follow-up PR.
5. **Stacks stay inside a stream.** A stream's PRs are stacked on each other
   and based on `main`. Cross-stream work always goes through `main`.
6. **Network politeness with many agents.**
   - Only stream A hits the wiki or GitHub hard, at 1 request/second.
   - Others use fixtures or a snapshot built once with
     `poe2a snapshot fetch`.
7. **No private context.** Decisions are recorded in the repo, in the spec,
   a brief or a PR description, never only in one user's memory or chat.

### 11.5 Work-item briefs and claiming

- **Each item has a brief** in `docs/work/<id>.md`. It is self-contained:
  - goal and scope;
  - the contracts it uses;
  - the paths it owns;
  - inputs and fixtures;
  - its "done when";
  - what not to touch;
  - links to the spec sections.

  An agent from any user can start from the brief alone.
- **Claiming:** *default: GitHub issues*, one per brief, claimed by
  assignment or a comment. That only works if the other users' agents can
  use issues (core design §12, question 8). **Fallback, entirely in the repo:**
  - a `status:` field at the top of each brief, updated by a small PR
    (`open → claimed by <user> → in review → done`);
  - one file per item, so claims don't conflict.
- **Done** means: merged, CI green, the brief's checks pass, and
  `docs/math/` is updated for engine items.

### 11.6 What each item delivers ("done when")

| Item | Owns | Done when |
|---|---|---|
| W0 | workspace, `types`, `schemas/`, `fixtures/snapshot-mini/`, CLAUDE.md, CONTRIBUTING.md, CI, `scripts/bootstrap`, `docs/work/` | All crates compile; schemas generated; every brief written; bootstrap works in a fresh workspace |
| A Ingest | `sources/`, `snapshot/` | `poe2a snapshot fetch/build 1.0.1.2.2` is deterministic and matches the `Snapshot` contract; schema checks at ingest |
| B Agent interface | `ops/`, `mcp/`, `cli/`, `report/`, `.mcp.json`, `.claude/skills/` | A backrooms session can bootstrap, `query`, and pass `check`, using fixtures + a stub engine |
| C PoB codes | `build/` (pob_code, reverse stat translation, validate) | Import and export round-trip on fixtures, plus a per-build list of unmatched lines |
| D Answer key | `tools/answer-key/`, `fixtures/answer-key/` | Expected values for every E build, with standard configs applied in PoB; PoB tag recorded |
| E Curation | `ref/`, `eval/` | ≥15 reference + ≥5 eval builds (hit, DoT, trigger; spread across defence styles); sources and core-unique marks; **you've reviewed them** |
| F1 Engine core | `engine/` core: mod model, aggregation, registry, breakdown, coverage, enemy models (from RePoE `default_monster_stats.json`), the `explain` renderer | Golden tests for aggregation; `explain` tree on fixtures; `docs/math/` pages generated |
| F2 Defences | `engine/src/mechanics/{attributes,mana,spirit,resistances,armour,evasion,energy_shield,block,max_hit}.rs` | Within 2% on all reference builds |
| F3 Hits | `engine/src/mechanics/{hit,crit,speed,conversion,penetration}.rs` | Within 2% on hit builds |
| F4 DoT | `engine/src/mechanics/{ignite,poison,bleed,dot_skill}.rs` | Within 2% on DoT builds |
| F5 Triggers | `engine/src/mechanics/{trigger_energy,cooldown,trigger_rate}.rs` + combined DPS | Within 2% on trigger builds |
| H0 Search | `advise/optimizer` | Local search with gate constraints on a toy objective; time budget respected; parallel |
| G Gear profile | `advise/{gear_profile,core_detect,thresholds}` | Core-unique detection on reference builds matches E's marks; calibration test passes |
| H Suggest | `advise/suggest`, `suggest` op | ≥4/5 eval pairs pass; honest failures; a backrooms agent run passes `check` |
| J1 Notes (optional) | `advise/notes` | Patterns + `notes_validate` on past `Version_*` pages |

**MVP = W0 through H.** With 7–8 agents in wave 1, the elapsed time is set
by the engine chain (F1 → F3 → F4/F5), not by the total amount of work.

