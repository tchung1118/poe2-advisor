# PoE2 Advisor — Core Design

Date: 2026-12-25 · Status: draft for review (rev 9) · Scope: design only, nothing built yet

## What changed in rev 9

- **Built for many agents (§11).** The milestone list is replaced by **work
  streams in waves**, with a dependency graph and a critical path.
  - **Contracts and fixtures come first (W0)**, so up to 7–8 agents can work
    in parallel right after, including other users' backrooms agents.
  - Each item gets a self-contained brief in `docs/work/`, with rules for
    path ownership, contract changes and claiming.

## What changed in rev 8

- **Gear profile, using your rules (§8.2):**
  - mid-tier rare mods, plus 1–2 higher-tier **core mods**, which the
    optimizer puts where they add the most bossing DPS;
  - at most 2 uniques;
  - **core uniques are never left out**. The engine decides what counts as
    core, with stated tests, and core uniques are exempt from the
    boss-drop filter.

## What changed in rev 7

- **No Claude API, no built-in LLM.** You don't have API access, and the tool
  will mostly run in backrooms workspaces. The **agent in the workspace
  (Claude Code) is the only LLM**.
  - The tool itself is fully deterministic: it computes, writes templated
    reports, and checks citations.
  - The agent explains, gated by `check`.
  - No API keys, no HTTP client to Claude, no `llm` crate.
- **MCP moves to the front** (stream B, wave 1). Every later milestone is usable from a
  backrooms session as soon as it lands.
- **Goal 1's notes parser** becomes deterministic patterns plus
  agent-assisted extraction, validated by a tool (§7.0).
- **Workspace bootstrap** is one command, and the cost of a fresh workspace
  is stated (§10.1).

## What changed in rev 6

- **Backrooms is an interface (§10.1).** An agent session in a backrooms
  workspace can drive the tool through an **MCP server** (`poe2a mcp`) and a
  project skill. The no-invented-numbers rule moves into the tools: every
  result carries evidence, and the agent must pass `check` before answering.
  The CLI gets `--json` with versioned schemas on every command. A new
  milestone delivers this (stream B in rev 9).

## What changed in rev 5

- **Rust is confirmed.** I write it, and you own the math through
  `poe2a explain` (§6.7). It prints every number step by step, with the
  formula, the inputs and their sources, so you never have to read Rust to
  check a calculation.
- **Damage over time and triggered skills are in the MVP.** Minions stay
  later. The engine milestones grow from 2 to 4.
- **No dependence on PoB, even in CI.**
  - PoB is run **once, by hand**, on the known-good builds.
  - Its numbers are committed as **fixed expected values**, and tests
    compare against those files.
  - PoB is re-run only when you choose to refresh them, for example after a
    patch.

Rev 4, kept: our own calculator, the problem list (gates first, then
pinnacle-boss DPS maximized, with T15 clear as a gate), and one Rust binary
(rev 7: no built-in Claude API; the agent in the workspace is the LLM).

## Review guide (start here, about 10 minutes)

**In one paragraph:** the MVP is goal 3. You give an ascendancy and/or a
skill, and it suggests a build that **passes a measurable endgame bar**:
- T15 mapping is a gate;
- pinnacle-boss DPS is maximized;
- it uses modest, not "chase", gear.

How the numbers work:
- Our own **Rust engine** computes every number from game data (RePoE stat
  ids). It covers hits, damage over time and triggered skills.
- Every number can be explained step by step with `poe2a explain`.
- The engine tells you when a build uses mechanics it doesn't support yet,
  instead of guessing.
- The bar comes from known-good builds, not from me.
- The tool is deterministic. The **agent in your backrooms workspace** explains
  the results, and `check` rejects any number in its answer that isn't in
  the cited evidence.

Goal 1 (patch → starters) comes after and reuses the engine.

**Section tags:** each heading below is marked
**[Decide]** (needs your answer), **[Check]** (a call I made that changes
what gets built) or **[Skim]** (reference, low risk).

### Needs your attention most (in order)

1. **Engine scope and accuracy (§6) [Check].**
   - The size of the job:
     - PoB2's math is about 34,000 lines of Lua;
     - about 1,600 distinct stats appear on the tree;
     - about 530 appear on normal rare-item mods.
   - The MVP covers:
     - **hits** (attacks and spells);
     - **damage over time** (ignite, poison, bleed, and damage-over-time
       skills);
     - **triggered skills** (trigger rate, cooldown, energy);
     - the core defences.
   - **Minions and totems come later.**
   - Every build gets a **coverage score**. Unsupported mechanics make the
     result "can't evaluate yet", never a guessed number.
   - **Accuracy check:** PoB is run once, by hand, and its numbers are frozen
     into fixture files (§6.4). Is that acceptable, given "not dependent on
     PoB"? The tool and CI never run PoB.
2. **The problem list and the bar (§8.1) [Check].** Which problems are gates,
   which are trade-offs, and where each threshold comes from. The thresholds
   are the 25th percentile (p25) of known-good builds.
3. **"Not too expensive" (§8.2) [Check].** These are your rules from rev 8:
   - mid-tier rare mods, plus **1–2 core mods** at a higher tier, chosen by
     how much they add to bossing DPS;
   - at most 2 uniques;
   - **core uniques always included.** "Core" is decided by the engine: the
     unique enables the main mechanism, or removing it breaks a gate or costs
     more than 40% of bossing DPS.
   - Two readings to confirm: core mods are counted per build, and the
     2-unique limit counts core ones.
4. **Parallel work plan (§11) [Check], new in rev 9.**
   - **First, one agent does W0:** the workspace, the shared types (contracts),
     fixtures, repo rules and one brief per work item.
   - **Then wave 1 runs up to 7–8 agents at once:** ingest, the agent
     interface, PoB code import, the answer key, build curation, the engine
     core and the search framework.
   - **The engine chain is the critical path:** core → hits → DoT and
     triggers → gear profile → suggest.
   - **Other users' agents need everything to be in the repo:** a
     self-contained brief per item, path ownership per stream, contract
     changes as their own PRs.
   - **Your call (§12, question 8):** can other users' agents use GitHub
     issues to claim work? If not, we use claim files in the repo.
5. **Curated builds (§9) [Check].** At least 15 known-good endgame builds,
   which I draft and you review. With our own engine they have to be
   imported from PoB codes, and that importer is part of the MVP.
6. **Backrooms as an interface (§10.1) [Check].** My reading is "an agent in a
   backrooms workspace runs the tool via MCP and writes the answer, gated by
   `check`". Is that what you meant?

### Calls I made, worth a quick look

- One Rust workspace, one binary, no LLM inside. The backrooms agent is the
  LLM, through MCP (§10, §10.1).
- How you own the math: `poe2a explain`, one documented file per mechanic, and `docs/math/` (§6.7).
- DoT and trigger numbers are steady-state, with no ramp-up (§6.3).
- Snapshots are stored as normalized, compressed JSON and loaded into
  memory, with no database (§5, §10).
- Suggestions start from the closest known-good build and are improved by a
  parallel local search scored by our engine (§8.3).
- Reference and test builds are kept separate (§9).
- Boss and clear skills can differ, standard configs replace the guides' own settings, reference gear is trimmed in place to mid tier, and item stats are the source of truth (§8.4).
- poe2db and the trade site are never scraped (§5, §8.2).
- For goal 1, later: a notes-only first report and a version mapping (§7).

### Safe to skim

- §2: research results.
- §3: approaches.
- §4–§5: architecture and sources.
- §7: goal 1, after the MVP.
- §13–14: risks, and what's left to the builder.

## 1. Intent [Skim]

A personal tool for Path of Exile 2 players that answers two questions with
cited, real data, not invented numbers:

1. **Ascendancy/skill → build (MVP; your goal 3).** Given an ascendancy and/or
   a main skill, suggest a build to try: passive tree, key items and stats,
   and gem setup. It has to **actually work in endgame**:
   - T15 maps;
   - endgame and pinnacle bosses, which matter most to you;
   - without expensive gear.
2. **Patch → starters (after the MVP; your goal 1).** When GGG publishes
   patch notes, which starter builds are likely to be strong this patch or
   league, and why.

**Order:** these were your priorities 1 and 3. You agreed on 2026-12-25 to
build goal 3 first, because it can be measured and doesn't depend on the
patch-notes timing problem.

**Your goal 2** (budget planning for about X divine) is **not designed here**.
- Goal 3 takes a thin slice of it: the modest gear profile (§8.2).
- The schema keeps an optional cost field.
- Price data is a separate source behind a common interface.

**How you think about builds (your framing, 2026-12-25):** a build solves a
set of problems the game throws at it, such as damage and defensive layers.
The design keeps that framing and adds one rule: **the problems share one
budget**, so they're solved together, not one after another (§8).

### Anti-goals (what would count as failure even if it runs)

- Any number in an answer (damage, tier, mod value, level requirement) that
  can't be traced to a stored source row or to an engine calculation over
  such rows. **No source, no number.**
- **The engine showing a confident number for a build that uses mechanics it
  doesn't implement.** Unsupported stats must lower coverage and show up in
  the report, never be silently ignored.
- Suggesting a build as "works in endgame" when it fails the bar, or showing
  it without its failed checks.
- Presenting a guess about the meta as fact (§7).
- Scraping against a site's terms or around bot protection.

## 2. Verified research (2026-12-25) [Skim]

| Claim in the brief | Verified result |
|---|---|
| poe2wiki Cargo works like the PoE1 wiki | **Yes.** `https://www.poe2wiki.net/w/api.php?action=cargoquery&tables=…&fields=…&format=json` works, along with `action=cargotables` and `action=cargofields`. Quirk: `_pageName` must be aliased (`fields=_pageName=page`), or MediaWiki throws `MWException`. `robots.txt` disallows `/index.php`, so use `api.php`. |
| skill_gems has about 970 rows | **Now 1,279** (skill 1,279; skill_levels 13,789; skill_stats_per_level 18,658; passive_skills 9,641; items 4,233; mods 19,086; ascendancy_classes 23). There are 50 Cargo tables, including `versions`, `item_mods` and `mod_stats`. The `items` table has drop fields: `drop_monsters`, `drop_areas`, `is_drop_restricted`. |
| Wiki license | **CC BY-NC-SA 3.0 (non-commercial).** That is fine for a personal tool, and needs attribution. It blocks commercial use of wiki-derived data. |
| Patch notes | The official forum returns 403 (Cloudflare) from this container. **The wiki copies notes verbatim** into `Version_<x>` pages with `{{il|Item}}` links, and the `versions` table lists every patch since 0.1.0. The latest is 1.0.1, released 2026-12-23. |
| poe2db.tw has no API | Confirmed. There is no API or export, and I found no ToS. **Not ingested**; humans can use it to cross-check. |
| Game-file extraction | **`repoe-fork/poe2` (MIT)** publishes JSON from the game files, with **one git commit per game version** (latest "Export 1.0.1.2.2"). It covers `skill_gems.json` (1,494), `skills.json`, `mods.json`, `base_items.json`, `uniques.json`, `stat_translations/`, `ascendancies.json` and `passive_skill_trees/Default.json`. The tree file has 5,631 passives, **with stats as machine ids plus values**, for example `{"cold_damage_can_ignite": 1}`. |
| No official PoE2 tree | **Wrong: there is one.** `grindinggear/poe2-skilltree-export` is GGG's own export (tags 0.4.0 … 1.0.0). `data.json` has `classes, groups, nodes (5,630), jewelSlots, skillOverrides`. |
| PoB for PoE2 reusable | **Yes, and it's MIT** (`PathOfBuildingCommunity/PathOfBuilding-PoE2`, tags v2.5 … v2.49.3). It has `HeadlessWrapper.lua` and a "Guardian/Pinnacle Boss" enemy setting. Its size: `Calc*.lua` plus `ModParser.lua` come to **33,601 lines**; skill data is about 165,000 generated lines. **Rev 4 no longer runs it inside the tool** (§6). |
| Stat scope | Distinct stat ids: **1,600** on the passive tree, **528** on normal rare-item mods (prefixes and suffixes), **6,052** across all mods. |
| poe.ninja | `/poe2/builds` and `/swagger` return 403. The economy exchange endpoint works for `type=Currency` and `Fragments`. It **returned nothing for the unique types** I tried (`UniqueWeapon`, `UniqueArmour`, `UniqueAccessory`, `UniqueJewel`). |
| Official meta data | The GGG ladder for PoE2 gives the **top 1,000 only**, with name, level, class (which carries the ascendancy) and depth. It has no skills, gear or tree. It needs a confidential OAuth client (`service:leagues:ladder`). Character details (gear, skills, passives) are available only for the **authorizing user's own** characters. |
| MCP from Rust | The **official Rust MCP SDK** `rmcp` (`modelcontextprotocol/rust-sdk`) is maintained; crate 3.17.0, updated 2026-12-22. |
| Claude API | **Not used** (rev 7): you have no API access. The agent in the workspace does all the language work. |

**Consequence:** there is **no legitimate, automatic source of "what skills
and gear top players use"** for PoE2 today.

## 3. Approaches considered [Skim]

**Overall shape:** **deterministic data-first engine, with the workspace agent
as narrator (chosen).** Two
alternatives were dropped:
- *LLM-first RAG* invents numbers.
- *Rules only, no LLM* can't explain its reasoning.

**Calculator (rev 5):**

| | A. **Own engine, with PoB numbers frozen once as expected values (chosen)** | B. Own engine, no PoB at all | C. Port PoB's Lua to Rust or Python |
|---|---|---|---|
| How | A Rust engine reads RePoE stat ids. PoB is run once by hand; its numbers are committed as fixtures and tests compare against them | Same engine; ground truth is in-game numbers you record by hand | Translate PoB's 34k lines |
| Pros | Measurable accuracy from day one; fast for search; no runtime dependency | Fully independent | Highest coverage soonest |
| Cons | A one-time, manual PoB run per refresh; PoB can be wrong, so overrides with a source are allowed | Few data points; bugs go unnoticed | Huge job; inherits PoB's design and keeps chasing its updates |

**Language (rev 4, confirmed in rev 5):**

| | **All Rust, one binary (chosen)** | Rust engine + Python shell (PyO3) |
|---|---|---|
| Pros | One toolchain; fast and parallel search; a simple single binary | Official Anthropic Python SDK; easy data notebooks |
| Cons | Less data-exploration tooling; first build in a fresh workspace takes a few minutes | Two toolchains and an FFI boundary; packaging is more complicated |

With no LLM inside the tool (rev 7), the Python shell's main advantage, the
official SDK, no longer applies.

## 4. Architecture [Skim]

```
             ┌─────────────── ingest (offline, per game version) ───────────────┐
  RePoE git ─┤ repoe-fork/poe2 @ commit   → normalize → snapshots/<ver>.json.zst │
  GGG tree  ─┤ poe2-skilltree-export @tag → (graph + positions)                  │
  Wiki      ─┤ Cargo api.php (items drop data, text) + Version_<x> notes         │
  Economy   ─┤ poe.ninja exchange (currency; uniques if found)                   │
  Ladder    ─┤ GGG ladder (optional, needs OAuth app; goal 1 only)               │
             └──────────────────────────────────────────────────────────────────┘
                     │ every record carries Source{kind, repo/url, ref, fetched_at} → cite_id
                     ▼
  ┌─────────────────────────┐      ┌──────────────────────────────────────────┐
  │ data: in-memory Snapshot│◄────►│ engine (own calculator)                  │
  │ typed structs + indexes │      │ stat aggregation → offence/defence calcs │
  └──────────┬──────────────┘      │ → Report{numbers, breakdown, coverage}   │
             │                     └──────────────▲───────────────────────────┘
  ┌──────────▼──────────┐   import PoB codes      │ evaluate (thousands/sec, parallel)
  │ Build (schema)      │◄── (XML → stat ids) ────┤
  └──────────┬──────────┘                         │
  ┌──────────▼───────────────────────────────────┴──┐
  │ advise: problems (§8.1) · gear profile (§8.2) · │
  │ optimizer (§8.3) · [later] differ+starters (§7) │
  └──────────┬──────────────────────────────────────┘
             │ one set of read-only operations (§10.1): query, evaluate, explain, suggest, check
     ┌───────┴─────────────────┐
     ▼                         ▼
  CLI (clap, --json)      MCP server (`poe2a mcp`, stdio)
  you + scripts           the agent in your backrooms workspace (the only LLM)
     │                         │   writes the explanation, then must pass `check`
     └── templated Markdown report · Build JSON · PoB code · evidence JSON (cite_ids)

  manual, rare:  answer-key harness → PoB2 headless → fixtures/answer-key/*.json (committed)
```

### Key rules

- **Source of truth for game mechanics:** RePoE first, then the GGG tree
  export, then the wiki (text, drop sources, notes). If RePoE and the wiki
  disagree, show both and flag it.
- **Everything is versioned by game version.** Every query and every
  calculation names a snapshot.
- **Engine numbers are citable.** Each output number carries a breakdown,
  meaning the list of contributing stat rows with their cite_ids, so the agent
  and the report can point at exactly where a number came from.
- **The tool is deterministic and contains no LLM.** Its reports are templated
  from engine output.
  - Explanations come from the workspace agent, which calls typed read-only
    MCP tools.
  - The agent must pass its draft through `check`, the deterministic
    citation checker, which fails any number not present in a tool
    result's evidence.
  - On failure the agent fixes the claim or drops it. The project skill says
    to state this openly.

## 5. Data sources: fetching and caching [Skim]

| Source | Fetch | Cache/versioning | Refresh |
|---|---|---|---|
| RePoE `repoe-fork/poe2` | `git clone --filter=blob:none`; check out the commit "Export <ver>" | `data/raw/repoe/<ver>/` (read-only) → `data/snapshots/<ver>.json.zst` | New commit (poll daily) |
| GGG tree export | GitHub release tag | `data/raw/ggg-tree/<tag>/data.json` | New release |
| poe2wiki Cargo | `api.php?action=cargoquery`, paged `limit=500&offset=`, `_pageName` aliased, User-Agent `poe2-advisor/<ver> (personal tool)`, at most 1 request/second | `data/raw/wiki/<date>/<table>.jsonl` | Weekly; daily after a patch |
| Wiki patch notes | `action=parse&page=Version_<x>&prop=wikitext` | `data/raw/notes/<x>.wikitext` | New `versions` row |
| poe.ninja economy | `/poe2/api/economy/exchange/current/overview?league=…&type=Currency` (verified); uniques are a spike (§8.2) | `data/economy/<league>/<utc-ts>.json` | Daily during a league |
| GGG ladder (optional, goal 1) | OAuth `client_credentials`, `/league/<l>/ladder?realm=poe2` | `data/ladder/<league>/<ts>.json` | Every 6 hours, if credentials exist |
| PoB2 (**one-time answer key only**) | Pinned tag checkout plus LuaJIT via mise, run by hand | `vendor/pob/<tag>/` (gitignored); output committed to `fixtures/answer-key/` | Only when you choose to refresh |
| poe2db.tw | **Not ingested** | — | — |

- Raw data is never edited.
- Snapshots are rebuilt deterministically: `snapshot build <ver>` gives
  byte-identical output.
- `data/` is gitignored. A small `fixtures/` folder with a few rows from two
  versions is committed for tests.

## 6. The engine (our own calculator) [Decide/Check]

### 6.1 Model

PoE's damage and defence math is mostly **stat aggregation, then formulas**.

1. **Collect** every stat on the build, keyed by RePoE stat id with a value
   and a source, from:
   - allocated passives;
   - ascendancy nodes;
   - item base, implicit and explicit mods;
   - gem levels and quality (`skills.json` per-level stats);
   - support gems;
   - auras and buffs that are active;
   - a fixed **enemy model** (map T15 / pinnacle).
2. **Map stat ids to modifiers.** A hand-written table in the code turns each
   supported stat id into one or more `Mod{kind: base|added|increased|more|override|flag|conversion, target, conditions, value}`.
   This table **is** the engine's coverage.
3. **Evaluate formulas** per problem (§8.1):
   - **hits:** base damage → added damage → conversion → increased/more →
     crit → speed → enemy resistance/penetration → hit DPS;
   - **damage over time:** ailment or skill base → increased/more → duration
     and stacking → enemy resistance → DoT DPS;
   - **triggers:** event rate (from the engine) → energy/cooldown → trigger
     rate × damage per use;
   - **defences:** resistances, armour, evasion, energy shield, block, max
     hit taken per damage type, life/ES pool, recovery, mana and spirit
     budget, attribute requirements.
4. **Report** each number with a **breakdown** listing its contributing stats
   and cite_ids.

### 6.2 Coverage, so it doesn't guess

- Each build gets **coverage = the share of its stat lines (weighted by
  source slot) whose stat id is in the support table.**
- Unsupported stats are listed by name in the report, using RePoE
  `stat_translations` text.
- **If a stat that matters is unsupported, the build is marked "can't
  evaluate yet".** That covers stats on the main skill, its supports,
  keystones or ascendancy notables, and stats that change the damage type or
  the way damage is dealt. Coverage below the threshold (config, default 90%)
  also gives this result. No number is shown.
- Work on the engine is driven by coverage: we rank unsupported stat ids by
  how often they appear across the reference set and implement the top ones
  first.

### 6.3 MVP scope

- **In: hits.**
  - Attacks and spells, including crit, attack and cast speed, elemental and
    physical conversion, and penetration/exposure.
  - Skill and support per-level stats.
  - Keystones that are simple flags or overrides.
- **In: damage over time.**
  - Ignite, poison and bleed: chance to apply, the ailment's damage based on
    the hit, duration, stacking rules (one strongest vs stacking, per
    ailment, from data and wiki mechanics), and the share of hits that apply
    it.
  - Damage-over-time skills, both damage-over-time spells and ground
    effects, with their own base damage and duration.
  - DoT DPS is shown per type and in total, against the pinnacle and T15
    enemy models.
- **In: triggered skills.**
  - Trigger and meta skills: energy gained per event, energy cost, cooldown,
    and the trigger rate this gives (capped by cooldown).
  - The **event rate comes from the engine's own numbers** for the skill that
    causes it, for example crits per second from the hit model.
  - The triggered skill's damage per use × trigger rate gives DPS.
  - Combined DPS = main skill + triggered skills + DoT, and the breakdown
    keeps each part separate.
- **In: defences.** Resistances, armour, evasion, energy shield, block, max
  hit, life/ES pool, mana sustain, spirit reservation, attribute
  requirements.
- **Steady state, stated plainly.** DoT and trigger numbers assume combat
  that has run long enough for stacks and rates to settle. Ramp-up time is
  listed under "what this can't know".
- **Later:**
  - minions and totems;
  - complex conditional uptime such as "on kill" and stacking buffs beyond
    ailments;
  - jewels with radius effects;
  - recovery over time;
  - ailment and stun avoidance.

  These are added one problem at a time (§11).

### 6.4 Accuracy, without depending on PoB

**Frozen expected values (default):**
- PoB2 is run **once, by hand**, on the reference builds, with our standard
  configs. A small harness in `tools/answer-key/`, run with LuaJIT through
  mise, is used only when you choose to.
- It writes `fixtures/answer-key/<pob-tag>/<build>.json` with these values,
  which are committed:
  - hit DPS, DoT DPS per type, triggered-skill DPS and trigger rate;
  - max hit per damage type;
  - resistances and life/ES.
- `cargo test` compares our engine with those files. Tolerance is 2% (config).
  A miss fails the test and names the stat groups that differ.
- **Neither the tool nor CI installs or runs PoB.** It's refreshed only when
  you decide to, for example after a patch, and the file records which PoB
  tag the values came from.
- Where our engine and PoB disagree and we think PoB is wrong, the expected
  value can be **overridden with a written reason and a source** (a wiki
  mechanic page or an in-game measurement). That way the math stays ours,
  not PoB's.

**In-game measurements (always welcome):** character-sheet defences and skill
tooltip numbers you record for builds you play, kept in `fixtures/ingame/`.
They count as stronger evidence than PoB when the two disagree.

### 6.5 Importing and exporting PoB codes

PoB codes are base64 of zlib-compressed XML. They contain:
- passive hashes;
- the gem list;
- items as **mod text**.

The importer turns mod text back into stat ids by **reversing RePoE
`stat_translations`**: it matches each text template with its number slots.
Lines that don't match lower coverage and are listed in the report.

We also export a PoB code, so you can open any suggestion in PoB yourself.
This is a file format only; there is no runtime dependency on PoB.

### 6.6 Build schema (`Build`, serde, JSON)

```text
Build
  id, name, game_version            # snapshot this build is valid for
  class, ascendancy                 # ids from snapshot
  level_target                      # 90 for endgame checks
  tree: { nodes: [hash], ascendancy_nodes: [hash], weapon_set_nodes: {1:[..],2:[..]},
          jewels: [{socket_hash, item: ItemSpec}] }
  skills: [{ role: boss|clear|both|utility, gem: {id, level, quality}, supports: [{id, level}], weapon_set? }]
  gear: {slot: ItemSpec}
     ItemSpec = Unique{unique_id, core?: {reason, test}} | Rare{base_id, mods: [{stat_id, value, mod_id?, tier?, core_mod: bool}]}
  config: { enemy: map_t15 | pinnacle, active_buffs: [...], conditions: {...} }
  eval?: { per_problem: {problem_id: {value, threshold, pass, breakdown}}, coverage, unsupported: [...] }
  provenance: [cite_id]
  estimated_cost?: Cost             # reserved for goal 2
```

**Validation** before anyone sees a build:
- every id resolves in the snapshot;
- the tree is connected and within the point budget;
- supports are compatible by tag;
- the build fits the gear profile;
- coverage is at or above the threshold.

### 6.7 Owning the math (your requirement)

You want to understand and own the math, so the engine is built to be read,
not just run.

- **`poe2a explain <build> [--number bossing_dps]`** prints the calculation
  as a tree, step by step. Each step shows:
  - the formula in plain notation;
  - every input, with its value and the cited source row;
  - the result.

  For example:

  ```
  Bossing DPS (Fireball, pinnacle) = 41,230
  ├─ hit DPS        = avg hit × casts/s × (1 − enemy fire res after pen) = 28,900
  │  ├─ avg hit     = (base 112–168 [skills.json Fireball L20]) × (1 + Σincreased 2.41) × Πmore 1.69 …
  │  └─ …
  ├─ ignite DPS     = …
  └─ triggered DPS  = …
  ```
- **One file per mechanic** in `crates/engine/src/mechanics/`, for example
  `ignite.rs` and `trigger_energy.rs`. Each file starts with a doc comment
  stating:
  - the rule in words;
  - its source (a wiki mechanics page, a game-data field, or an in-game
    measurement);
  - known uncertainties.
- **`docs/math/`** collects those notes, one page per mechanic, generated
  from the doc comments. The rules can be read there without opening the
  code.
- **Golden tests per mechanic.** Small hand-computed cases, such as "200
  base, +50% increased, 20% more → 360", sit next to each formula, so every
  rule has a worked example.

## 7. Goal 1 (after MVP): what we can and can't actually know [Skim for now]

### 7.0 Timeline: the notes-only window is the main case

GGG publishes notes for a major patch about a week **before** launch. Game
files, and so RePoE, update **at** launch. The report therefore runs in
phases:

| Phase | Available | Report |
|---|---|---|
| P1 notes-only (main) | Notes + previous snapshot | Note changes are applied as **overrides on the old snapshot**, for example "Skill X damage +25%" → that gem's per-level damage × 1.25. Reference builds are re-run in **our engine**. Labeled **estimate**. |
| P2 data | New RePoE export | Exact data diff; note claims checked against data; stealth changes found; reference builds re-run on the new snapshot, giving real Δ |

Our own engine makes goal 1 simpler than in rev 3. Before/after numbers are
"same build, two snapshots" (or "snapshot plus note overrides"). There's no
need to match PoB releases to patches.

**Notes parser:**
- **Deterministic first:** `notes parse` splits the notes into numbered lines,
  resolves `{{il|…}}` links and pulls out common phrasings with patterns, for
  example "X now deals N% more", "from A to B" and "increased/reduced by N%".
  The output is `NoteChange{entity_ref, kind, stat?, old?, new?, quote, line}`.
- **Agent-assisted for the rest:** lines the patterns miss are returned
  as-is. The workspace agent proposes `NoteChange`s for them, and the
  `notes_validate` tool accepts each one only if its rules hold. Rejected
  proposals are listed, not dropped.
- Validation rules for every change, from either path: `quote` must be a
  verbatim substring of its line, and every number has to appear inside it.
- Entities are resolved through `{{il|…}}` links first, then by name.
  Anything unresolved is listed, not dropped.
- **Input:** the wiki page, or a pasted text file (`--notes-file`). The forum
  isn't scraped.

### 7.1 Version mapping (my call)

- A patch is a wiki `versions` row.
- Its snapshot is the last RePoE export for that version committed before
  the next patch date.
- Its tree is the latest GGG tag ≤ the patch's major.minor.
- The mapping can be overridden by hand.

### 7.2 What `starters` ranks (my call)

The candidates are skill+ascendancy pairs that have a reference build
(**measured** tier) or that are touched by a change (**tag-estimate** tier,
shown separately).

Scores combine:
1. Δ of the bar problems for reference builds;
2. the size of buffs and nerfs by tag;
3. gear dependence;
4. optionally, last league's ladder ascendancy share, with date and sample
   size.

Weights are config, tuned by backtesting.

### 7.3 Not knowable (stated in every report)

- What people will play, and how the league mechanic will play out.
- Which skills and gear the meta uses: there is no legitimate source.
- Feel, clear speed, bugs, and server-side changes the notes don't mention.
- Exact values for new content before RePoE updates.

### 7.4 Backtesting

Predict N-1 → N for 0.3, 0.4, 0.5 and 1.0. Compare with each league's
consensus strong starters, with a source cited for each. The metric is
precision@10. It's a sanity check, not proof.

## 8. Goal 3 (MVP): suggesting a build that actually works [Check — most important]

### 8.1 The problem list (your framing, made measurable)

A build has to solve a set of problems. Each problem has:
- how the engine measures it;
- whether it is a **gate** (pass/fail) or a **trade-off** (more is better,
  at a cost to others);
- where its threshold comes from.

**p25** means the 25th percentile of the reference set, re-run at the modest
gear profile (§8.2) with identical configs. Thresholds therefore come from
known-good builds and move with the patch. The percentile is config.

| # | Problem | Measured as (engine) | Kind | Threshold | In MVP |
|---|---|---|---|---|---|
| P1 | Runs at all | Attribute requirements met; mana sustain ≥ cost while skill is used; spirit ≥ reservations; level 90 point budget | Gate | Hard rules from game data | Yes |
| P2 | Not one-shot: resistances | Fire/cold/lightning at cap (75%) after the endgame penalty; chaos ≥ floor | Gate | Cap from data; chaos floor = p25 | Yes |
| P3 | Not one-shot: max hit | Max hit taken per damage type (phys, fire, cold, lightning, chaos) vs the pinnacle enemy model | Gate | ≥ p25 (worst type) | Yes |
| P4 | Pool | Life + ES | Gate | ≥ p25 | Yes |
| P5 | **Kill pinnacle bosses** | Combined DPS (hit + DoT + triggered) vs the pinnacle enemy model (boss resistances, penetration and damage taken) | **Main objective** | Gate at ≥ p25; **maximized** above it | Yes |
| P6 | Clear T15 maps | Combined DPS vs the T15 enemy model, plus AoE size/radius from skill stats | Gate | ≥ p25 for both | Yes |
| P7 | Not dying slowly: recovery | Life/ES regen, leech and recharge per second vs the pool | Gate | ≥ p25 | Later |
| P8 | Not locked down: ailments and stun | Freeze/stun/heavy-stun avoidance, ailment threshold | Gate | ≥ p25 | Later |
| P9 | Mobility and feel | **Not measurable.** Listed in "what this can't know" | — | — | Never |

**Order of solving (your problems share one budget):**

1. **Chassis first:** the defence style (life/armour, ES/evasion, hybrid)
   and the damage-scaling type come from the closest reference build (§8.3).
   These shape every other problem, so they aren't chosen greedily.
2. **Gates:** P1 → P2 → P3/P4 → P6, so that every gate passes.
3. **Trade-off:** maximize **P5 bossing DPS** while every gate keeps
   passing. A change that raises DPS but breaks a gate is rejected.

The report shows each problem with:
- the build's value;
- the threshold, and how many reference builds it came from;
- pass or fail;
- the breakdown;
- failures shown honestly, never hidden.

### 8.2 "Not too expensive": the modest gear profile (your rules, rev 8)

Rare-item prices aren't knowable legitimately: the trade site has no
documented API, and we don't scrape it. Cost is controlled by **what gear is
allowed**. These are your rules, with my reading in *italics*.

**Rares**
- Slot templates: a base type plus mod groups.
- **Every mod is capped at mid tier**: at most the 3rd-best tier for the
  item level (tiers from RePoE `mods.json`, config). Normal prefix and suffix
  counts only.
- **Plus 1–2 "core mods" above the cap.** *Default: 2 per build, not per
  item, at up to the best tier (all config).* They go where they matter
  most:
  - The optimizer chooses them, **ranked by how much they add to bossing DPS
    (P5)** or by how much they help a failing gate pass.
  - Typical examples are +skill levels on the weapon or a key damage mod.
    Those are examples only; the choice is computed, not hard-coded.
- The report marks each core mod ("T1 allowed: core mod #1, +X% bossing
  DPS"), so you can see where the money goes.

**Uniques**
- **Core uniques are always included.** A unique is **core** when the build's
  main mechanism depends on it. The engine checks this; I don't guess it. It
  is core if **any** of these hold:
  1. It **grants or enables** something the boss or clear skill relies on:
     it grants the skill, it is the trigger source, or it changes damage
     type or conversion in a way the main skill uses.
  2. **Removing it breaks the build.** Replace it with the best rare allowed
     in that slot and re-run the optimizer briefly. If that makes a gate
     fail, or bossing DPS fall more than **40%** (config), it is core.
  3. The **reference build the chassis came from** has it marked as core in
     `ref/builds/*.yaml`. I mark these while curating, with a reason, and
     you review them.
- Core uniques are **exempt from the chase filter**. If a boss-only unique is
  core, it stays, and the report flags it: "core unique, boss drop, likely
  expensive".
- **Other uniques:** *at most 2 uniques in total, counting core ones*, and
  none of the others may be chase (boss-only or drop-restricted, using wiki
  `drop_monsters`, `is_drop_restricted` and `drop_areas` as a cited proxy),
  or above a price cap if a price source exists.
  - If a build has more than 2 core uniques, they all stay and no other
    uniques are added. The report says why.
- **Prices:** poe.ninja PoE2 currency works, but unique types returned
  nothing. This is a **spike in stream G**. If no documented source turns up, the
  report says "price not checked".

**The report lists:**
- every unique, marked core or optional, with the reason it's core and its
  drop source;
- every rare, with mod tiers and core mods marked;

so you can judge the cost yourself.

### 8.3 Pipeline

1. **Resolve input:** ascendancy and/or skill → snapshot ids. If only one is
   given, the other side is ranked by tag synergy and by the reference set.
2. **Pick the chassis:** the closest reference build by skill tags and
   ascendancy, re-based to the current snapshot. That sets the defence style
   and damage-scaling type.
3. **Re-gear to the modest profile.**
4. **Coverage check.** If it's below the threshold, stop and report "can't
   evaluate yet", with the missing stats.
5. **Optimize in rounds** (local search, parallel with rayon; our engine
   makes thousands of evaluations cheap):
   - **Gates first:** fix failing gates by swapping gear mods, tree nodes and
     supports.
   - **Then P5:** the best support swaps, tree swaps (drop the least valuable
     node, add the best reachable one) and mod-group choices by Δ bossing
     DPS, each kept **only if all gates still pass**.
   - Stop when a round gains less than 1%, or when the time budget runs out.
6. **Validate** (§6.6), **evaluate** every problem, and write the templated
   report. In a backrooms session the agent adds the "why" from the
   evaluation, `explain` and the citations, then passes `check`.

**Output:**
- Build JSON.
- A PoB code, to open in PoB if you like.
- Markdown report:
  - the problem table;
  - required uniques and rares, with tiers;
  - gems;
  - tree summary: keystones and notables, with reasons;
  - unsupported mechanics;
  - what it can't know.

### 8.4 Settled details (my calls, from the reviewer check)

- **Boss skill vs clear skill.** Each skill group in the schema has
  `role: boss | clear | both | utility`.
  - P5 is measured on the `boss` (or `both`) skill, and P6 on the `clear` (or
    `both`) skill. They can be different skills.
  - Combined DPS from several skills, curses applied by another skill, and
    combos are **later**. Curses and exposure the build applies count only if
    they come from a supported utility skill.
- **Standard configs replace the guide's own settings.**
  - Reference builds are evaluated with **our standard configs**, not the
    settings in the guide's PoB code: level 90, the `map_t15` or `pinnacle`
    enemy, and only conditions the build provides itself in a way the engine
    supports (for example, its own charges from a supported generator).
  - Anything else is off, for example "enemy is shocked" with no shock source.
  - The answer-key harness applies the same settings in PoB.
  - This lowers the bar compared with the guides' own numbers, which is
    intended: it's a conservative bar.
- **How reference builds are re-geared: trim in place.**
  - Each reference build keeps its own item bases and mod groups. Every mod
    is capped at the profile's tier.
  - Each reference build gets the same 2 core-mod allowance and keeps its
    **core uniques** (§8.2).
  - Non-core uniques beyond what the profile allows are replaced with a rare
    of the same slot carrying the stat groups the unique gave, where regular
    mods offer them.
  - There are no generic per-archetype templates in the MVP. `suggest` uses
    the chassis' trimmed items as its templates.
- **Which builds the answer key checks.** It checks both the **builds as
  imported** (once C and D land) and the **re-geared builds** (once G lands).
  - The re-geared check needs our PoB-code export to write item text that
    PoB reads back the same. It uses RePoE `stat_translations` forward, and a
    round trip (export → PoB → same stats) is part of G.
- **Stats are the source of truth on items.** Items store `stat_id + value`.
  `mod_id`/`tier` are filled in only when the match is unambiguous.
  - Hybrid, rune, crafted and desecrated lines that can't be matched to one
    tier are treated as **top tier** for the cap. That's conservative and
    shown in the report.

### 8.5 Honest limits

- Sheet DPS doesn't capture feel, clear speed, uptime or bugs.
- "Handles T15 and bosses" means it is **at least as good as the weaker end
  of known-good builds, on paper**. It is not a guarantee.
- Archetypes the engine doesn't support yet (minions, totems) get "can't
  evaluate yet" in the MVP.
- DoT and trigger numbers are steady-state; ramp-up isn't modelled.
- Pairs with no similar reference build start from a weaker chassis and may
  fail. The report says so.
- Trees built from scratch, with no chassis, are not in the MVP.

## 9. Reference set and evaluation set [Check]

- **Reference set** `ref/builds/*.yaml`: picks the chassis, defines the p25
  thresholds and powers goal 1's "measured" tier.
- **Eval set** `eval/builds/*.yaml`: held out. `suggest` is tested on pairs
  that are not in the reference set, or by leave-one-out.

Each entry has:
- the PoB code;
- `game_version`;
- the source URL (guide or creator);
- the date collected;
- an archetype tag (attack, spell, …).

**Collection (my call):**
- I draft both sets from public guides and creators' PoB codes. We store the
  code and the link, not the guide text.
- You review them in the PR.
- MVP: at least 15 endgame builds **in archetypes the engine supports** (hit
  attacks and spells, DoT and ailment builds, trigger builds), spread across defence styles, plus at least 5 held-out
  eval builds.

**Tests:**
- Every build imports and validates, and coverage is reported.
- **Answer key (if allowed):** our engine stays within 2% of PoB on every
  reference build for the MVP problems.
- **Calibration:** at the modest profile, the reference set passes the bar
  except roughly its bottom quarter, as p25 implies.
- **`suggest`:** at least 4 of 5 held-out eval pairs pass the bar, and
  failures are reported with the problems they missed.
- **`check` golden tests:** sample answers with correct, wrong, rounded and
  missing numbers are each accepted or rejected as expected.
- Templated reports pass `check` against their own evidence, every time.
- **Agent run (manual, per milestone):** a backrooms session follows the
  project skill on 2 or 3 eval pairs. The transcript is noted in the PR. CI
  can't run an agent, and no API is needed.

## 10. Tech stack and repo layout [Skim]

- **Rust (stable, via mise)**, as a Cargo workspace producing one `poe2a`
  binary.
  - Libraries: `serde`/`serde_json`, `zstd`, `reqwest` (blocking, only for
    data fetching), `clap`, `rayon` (parallel search), `thiserror`/`anyhow`,
    `rmcp` (MCP server, stdio).
  - Data formats: `quick-xml` + `flate2` + `base64` for PoB codes.
  - Tests: `insta` for snapshot tests.
- **No LLM in the tool, and no API keys** (rev 7). The workspace agent is
  the LLM.
- **Manual, optional:** LuaJIT (via mise) + a pinned PoB2 checkout, used only
  when you refresh the frozen expected values (§6.4). Not in CI.

```
poe2-advisor/
  Cargo.toml  mise.toml  README.md  CLAUDE.md  .mcp.json
  crates/
    sources/   repoe, ggg_tree, wiki, notes, economy, ladder   # fetch → data/raw
    snapshot/  normalize raw → Snapshot (typed), cite_ids, version index
    engine/    stats (id → Mod table), offence, defence, enemy models, breakdown, coverage
    build/     schema, validate, pob_code (import/export), stat_translations reverse
    advise/    problems, gear_profile, optimizer, [later] diff, starters
    ops/       the shared read-only operations + evidence (§10.1)
    report/    templated Markdown reports + `check` (citation checker)
    mcp/       MCP server over ops (rmcp, stdio)
    cli/       poe2a binary (CLI + `poe2a mcp`)
  ref/builds/*.yaml   eval/builds/*.yaml   eval/backtest/<league>.yaml
  fixtures/           (small committed data slices, in-game measurements)
  tools/answer-key/   (PoB2 headless harness: Lua bridge; run by hand to refresh fixtures/answer-key/)
  vendor/pob/<tag>/   (gitignored)
  data/               (gitignored)
  schemas/           (versioned JSON schemas for --json output and MCP tool results)
  .claude/skills/poe2-advisor/SKILL.md   (how agents use the tools; always run `check`)
  docs/math/  docs/superpowers/{specs,plans}/
```

### 10.1 Interfaces: backrooms first (rev 6, revised in rev 7) [Check]

**What you said:** backrooms is a possible interface, and you have no Claude
API access. I read that as: **an agent session in a backrooms workspace
(Claude Code, like this one) drives the tool.** It runs the operations,
reads the results and writes the answer. **That agent is the only LLM in the
system.** If you meant something else, for example backroomsd posting
reports, say so in review.

**One core, two front ends.** Both call the same read-only operations:

| Operation | What it returns |
|---|---|
| `status` | Snapshots on disk, game version, data freshness |
| `query` | Gems, mods, passives, uniques by id or name, with cite_ids |
| `import` | PoB code → Build JSON + coverage + unmatched lines |
| `evaluate` | Build → per-problem table (§8.1) with values, thresholds, pass/fail |
| `explain` | Build + number → the calculation tree (§6.7) |
| `suggest` | Ascendancy/skill → Build + evaluation + PoB code + templated report (long-running, with a time budget) |
| `compare` | Two builds, or one build on two snapshots → Δ per problem |
| `check` | A Markdown answer + evidence JSON → citation check result |
| `notes_parse` / `notes_validate` | Goal 1, later: deterministic note parsing, and validation of agent-proposed changes (§7.0) |

1. **MCP server** (`poe2a mcp`, stdio, official Rust MCP SDK `rmcp`). This
   is **the main interface**.
   - The repo ships `.mcp.json`, so Claude Code in a backrooms workspace sees
     the tools automatically.
2. **CLI** for you, scripts and debugging.
   - Every command has `--json` with **versioned schemas** in `schemas/`.
   - Never interactive; meaningful exit codes; progress goes to stderr.
   - Without an agent you still get the full templated report. You just
     don't get a prose "why".

**The agent keeps the no-invented-numbers rule** through the tools:

- Every tool result includes `evidence`: each number with its cite_id and
  source.
- The agent must run `check` on its draft before showing it. `check` fails
  any number not present in the evidence. The agent fixes the claim or drops
  it, and says so.
- A **project skill** (`.claude/skills/poe2-advisor/SKILL.md`) tells agents:
  - how to bootstrap the workspace (below);
  - which tools to call for which question;
  - to always run `check`;
  - to show failed problems and "can't evaluate yet" honestly;
  - never to fill gaps from memory or general game knowledge.

  A short project `CLAUDE.md` points to it.

**What a fresh backrooms workspace needs** (checked in this container):

- **One bootstrap command**, `scripts/bootstrap` (a POSIX shell script),
  which the skill tells the agent to run first. It does:
  `mise trust && mise install` → `cargo build --release` →
  `poe2a snapshot fetch` if no snapshot exists.
  - The Rust toolchain installs through mise into the shared `/cache/mise`,
    so it's set up once for all workspaces.
  - **The cargo crate cache and the build are per workspace**, so the first
    build takes a few minutes. Keeping dependencies lean (no tokio; blocking
    `reqwest`) keeps it short.
- **Data directory:** `POE2A_DATA`, default `~/.local/share/poe2a`. It isn't
  `/cache`, which other workspaces use and shouldn't be rewritten.
  - The snapshot is fetched from GitHub and the wiki on first use, at a
    polite rate. This takes about a minute and is repeated in each new
    workspace.
  - Sharing snapshots between workspaces is an open question (§12).
- pathofexile.com is behind Cloudflare from here (403), so patch notes come
  from the wiki or a pasted file.
- `suggest` respects `--time-budget` (default 60 s) so agent tool calls don't
  hang.
- No secrets are needed for the MVP. GGG ladder OAuth, if ever used, comes
  from env vars and is never stored in the repo or in memory.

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
  use issues (§12, question 8). **Fallback, entirely in the repo:**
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

## 12. Open questions (for you) [Decide]

1. **PoB numbers frozen once as expected values (§6.4)?** *Default: yes.*
   PoB is run by hand, never by the tool or CI. Where we think PoB is wrong,
   a sourced override wins. Without it, we fall back to in-game numbers you
   record by hand.
2. **Modest gear, as you defined it (§8.2).** Two readings to confirm:
   - *Core mods: 2 per build, not per item.*
   - *Unique limit: 2 in total, counting core ones.*

   Core uniques are always kept.
3. **Bar strictness (§8.1).** *Default: p25.* A higher bar gives fewer
   suggestions that pass, but more confidence in each.
4. **Personal or commercial?** The wiki license is non-commercial. *Default:
   personal.*
5. **GGG OAuth app for ladder data.** Only goal 1 needs it. *Default: not
   needed for the MVP.*
6. **Interface (§10.1).** *Default: an MCP server for the agent in your
   backrooms workspace, plus a CLI; no LLM inside the tool.* Is "an agent in a
   backrooms workspace drives the tool" what you meant?
7. **Sharing snapshots between workspaces.** Each new workspace fetches game
   data again (about a minute) and builds again (a few minutes). *Default:
   accept that.* A shared, read-only snapshot location would need a place
   you're happy for every workspace to write to once. `/cache` is meant for
   tool caches, not for this.
8. **How agents claim work (§11.5).** *Default: GitHub issues, one per brief.*
   Can other users' backrooms agents create, assign and comment on issues in
   this repo? If not, we use claim files in the repo (`status:` in each
   brief, changed by a small PR).
9. **Who reviews and merges other users' PRs?** *Default: you, as the repo
   owner.* Agents run the repo's review loop before opening PRs. You merge,
   or you name co-maintainers.

## 13. Risks [Skim]

- **Engine scope.** The MVP covers hits, DoT and triggers, but not minions or
  totems. Mitigation:
  - coverage scoring and "can't evaluate yet" instead of wrong numbers;
  - stat ids are implemented in order of how often they appear;
  - one problem per milestone.
- **Hidden mechanics.** Some game rules aren't visible in stat data, such as
  how stats interact or special rules that only exist in code. Mitigation:
  the answer key catches differences; each rule we discover is written down
  in `engine/` with a cite (wiki mechanic page or PoB source line, MIT).
- **Answer-key staleness** (PoB lagging behind patches, or PoB being wrong).
  The values are frozen, so nothing breaks; they can go out of date. Record
  the PoB tag, refresh after patches, and use sourced overrides when PoB is
  wrong.
- **DoT and trigger complexity** (stacking rules, energy, cooldown
  interactions). One mechanic per file, with its source and golden tests;
  hand-checked examples for each; ramp-up excluded and stated.
- **Reverse stat-translation mismatches** on PoB item text. Unmatched lines
  are listed and lower coverage.
- **Bar calibration** with too few builds or one archetype. Use at least 15
  builds across defence styles, show the sample size, and use per-archetype
  thresholds later.
- **Source drift** (RePoE or wiki schema changes). Schema checks at ingest
  fail loudly.
- **The agent ignores the rules.** The tool can't force an agent to call
  `check`. Mitigation: the project skill, plus `evidence` on every result, and
  reports that are complete without the agent. If the agent skips `check`,
  you can still run `poe2a check` on its answer yourself.
- **Fresh-workspace cost.** A first build plus a data fetch takes a few
  minutes. Mitigation: lean dependencies, one bootstrap command, and open
  question 7 about sharing.
- **Terms of service.** Only documented APIs, open repos and polite wiki API
  use. No getting around Cloudflare, and no unofficial endpoints.

## 14. Left to the builder [Skim]

- Exact snapshot struct shapes.
- The internal layout of the stat-id → Mod table.
- Search heuristics and time budgets.
- The internals of the Lua bridge for the answer key.
- The coverage weighting formula, within §6.2's rules.
