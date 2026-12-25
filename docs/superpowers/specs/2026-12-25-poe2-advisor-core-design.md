# PoE2 Advisor — Core Design

Date: 2026-12-25 · Status: draft for review (rev 4) · Scope: design only, nothing built yet

## What changed in rev 4

- **We write our own calculator in Rust.** PoB is no longer part of the tool.
  It is used only as an **answer key in tests**, and that is up to you (§12,
  question 1).
- **Goal 3 is organized around a list of build problems** (§8): damage,
  "don't get one-shot", recovery, ailments, "runs at all". Gates are solved
  first and trade-offs are balanced together.
- **Pinnacle-boss DPS is the main thing the optimizer maximizes.** Mapping
  clear is a gate it has to pass, not something it pushes higher.
- **Everything is Rust**, built as one binary. The LLM is called over plain
  HTTP because there is no official Rust SDK. The default model is
  `claude-opus-5-5`.

## Review guide (start here, about 10 minutes)

**In one paragraph:** the MVP is goal 3. You give an ascendancy and/or a
skill, and it suggests a build that **passes a measurable endgame bar**:
- T15 mapping is a gate;
- pinnacle-boss DPS is maximized;
- it uses modest, not "chase", gear.

How the numbers work:
- Our own **Rust engine** computes every number from game data (RePoE stat
  ids).
- The engine tells you when a build uses mechanics it doesn't support yet,
  instead of guessing.
- The bar comes from known-good builds, not from me.
- The LLM only explains, and a checker rejects any number that isn't in a
  cited source row.

Goal 1 (patch → starters) comes after and reuses the engine. Re-running a
build on old and new data becomes cheap.

**Section tags:** each heading below is marked
**[Decide]** (needs your answer), **[Check]** (a call I made that changes
what gets built) or **[Skim]** (reference, low risk).

### Needs your attention most (in order)

1. **Our own engine: scope and accuracy (§6) [Decide/Check].**
   - The size of the job:
     - PoB2's math is about 34,000 lines of Lua;
     - about 1,600 distinct stats appear on the tree;
     - about 530 appear on normal rare-item mods.
   - The MVP engine covers **hit-based attacks and spells** and the core
     defences.
   - Damage over time, minions, triggered skills and totems come later.
   - Every build gets a **coverage score**. If too much of a build is
     unsupported, it is reported as "can't evaluate yet".
   - **Your call: may PoB be used as a test-only answer key** to check our
     numbers in CI? Without it, accuracy can only be checked against in-game
     numbers you read off by hand.
2. **The problem list and the bar (§8.1) [Check].** Which problems are gates,
   which are trade-offs, and where each threshold comes from. The thresholds
   are the 25th percentile (p25) of known-good builds.
3. **"Not too expensive" (§8.2) [Decide].** Unchanged from rev 3: mid-tier
   rare mods and at most 2 uniques, none boss-only. poe.ninja has no unique
   prices that I could find.
4. **MVP cut (§11) [Check].** The engine grows one problem at a time, and
   each step is a small PR. The MVP ends with `suggest` passing the bar for
   at least 4 of 5 held-out test pairs, limited to supported archetypes.
5. **Curated builds (§9) [Check].** At least 15 known-good endgame builds,
   which I draft and you review. With our own engine they have to be
   imported from PoB codes, and that importer is part of the MVP.

### Calls I made, worth a quick look

- One Rust workspace, one binary, and the Claude API over raw HTTP (§10).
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
| Claude API from Rust | There is **no official Anthropic Rust SDK**, so we call the Messages API over HTTP. Default model `claude-opus-5-5`. |

**Consequence:** there is **no legitimate, automatic source of "what skills
and gear top players use"** for PoE2 today.

## 3. Approaches considered [Skim]

**Overall shape:** **data-first engine + LLM narrator (chosen).** Two
alternatives were dropped:
- *LLM-first RAG* invents numbers.
- *Rules only, no LLM* can't explain its reasoning.

**Calculator (rev 4):**

| | A. **Own engine, PoB as test-only answer key (chosen, pending your OK)** | B. Own engine, no PoB at all | C. Port PoB's Lua to Rust or Python |
|---|---|---|---|
| How | A Rust engine reads RePoE stat ids. In CI, reference builds are run through both engines and the build fails if they drift past a tolerance | Same engine; ground truth is in-game numbers you record by hand | Translate PoB's 34k lines |
| Pros | Measurable accuracy from day one; fast for search; no runtime dependency | Fully independent | Highest coverage soonest |
| Cons | Needs LuaJIT plus a PoB checkout in CI (dev-only) | Few data points; bugs go unnoticed | Huge job; inherits PoB's design and keeps chasing its updates |

**Language (rev 4):**

| | **All Rust, one binary (chosen)** | Rust engine + Python shell (PyO3) |
|---|---|---|
| Pros | One toolchain; fast and parallel search; a simple single binary | Official Anthropic Python SDK; easy data notebooks |
| Cons | The LLM layer is hand-written HTTP; less data-exploration tooling | Two toolchains and an FFI boundary; packaging is more complicated |

The LLM layer is small: a few tool definitions, one loop and structured
output. Doing it over HTTP is cheaper than maintaining a second language.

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
             │ read-only tools: query_data, explain_calc, get_build, …
  ┌──────────▼──────────┐
  │ LLM (Claude, HTTP)  │  structured output: claims[] → cite_ids[]
  │ + citation checker  │  rejects any number not in a tool result
  └──────────┬──────────┘
             ▼
     CLI (clap) → Markdown report + Build JSON + PoB code (export, for you to open in PoB)

  dev/CI only:  oracle harness → PoB2 headless (LuaJIT) on reference builds → compare
```

### Key rules

- **Source of truth for game mechanics:** RePoE first, then the GGG tree
  export, then the wiki (text, drop sources, notes). If RePoE and the wiki
  disagree, show both and flag it.
- **Everything is versioned by game version.** Every query and every
  calculation names a snapshot.
- **Engine numbers are citable.** Each output number carries a breakdown,
  meaning the list of contributing stat rows with their cite_ids, so the LLM
  and the report can point at exactly where a number came from.
- **The LLM calls typed read-only tools.** The final answer is structured
  JSON. A deterministic citation checker fails any number that isn't present
  in a tool result. A failed answer is retried once, then shown with the
  offending claims removed and flagged.

## 5. Data sources: fetching and caching [Skim]

| Source | Fetch | Cache/versioning | Refresh |
|---|---|---|---|
| RePoE `repoe-fork/poe2` | `git clone --filter=blob:none`; check out the commit "Export <ver>" | `data/raw/repoe/<ver>/` (read-only) → `data/snapshots/<ver>.json.zst` | New commit (poll daily) |
| GGG tree export | GitHub release tag | `data/raw/ggg-tree/<tag>/data.json` | New release |
| poe2wiki Cargo | `api.php?action=cargoquery`, paged `limit=500&offset=`, `_pageName` aliased, User-Agent `poe2-advisor/<ver> (personal tool)`, at most 1 request/second | `data/raw/wiki/<date>/<table>.jsonl` | Weekly; daily after a patch |
| Wiki patch notes | `action=parse&page=Version_<x>&prop=wikitext` | `data/raw/notes/<x>.wikitext` | New `versions` row |
| poe.ninja economy | `/poe2/api/economy/exchange/current/overview?league=…&type=Currency` (verified); uniques are a spike (§8.2) | `data/economy/<league>/<utc-ts>.json` | Daily during a league |
| GGG ladder (optional, goal 1) | OAuth `client_credentials`, `/league/<l>/ladder?realm=poe2` | `data/ladder/<league>/<ts>.json` | Every 6 hours, if credentials exist |
| PoB2 (**CI answer key only**) | Pinned tag checkout plus LuaJIT via mise | `vendor/pob/<tag>/` (gitignored) | Bump in a PR |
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

- **In:**
  - hit-based attacks and spells, including crit, attack and cast speed,
    elemental and physical conversion, and penetration/exposure;
  - skill and support per-level stats;
  - keystones that are simple flags or overrides;
  - resistances, armour, evasion, energy shield, block, max hit, life/ES
    pool, mana sustain, spirit reservation, attribute requirements.
- **Later:**
  - damage over time and ailments (ignite, poison, bleed);
  - minions, triggers and totems;
  - complex conditional uptime such as "on kill" and stacking buffs;
  - jewels with radius effects;
  - recovery over time;
  - ailment and stun avoidance.

  These are added one problem at a time (§11).

### 6.4 Accuracy

**With PoB as a CI answer key (option A, pending your OK):**
- An `oracle` test job loads each reference build in PoB2 headless with the
  same configs.
- It compares hit DPS, max hit per type, resistances and life/ES with our
  engine's numbers.
- Tolerance is 2%, config. Any build above tolerance fails CI and reports
  which stat groups differ.
- PoB never runs in the tool itself.

**Without it (option B):** a small set of in-game measurements, such as
character-sheet defences and skill tooltip damage, recorded by hand for a few
builds you play, kept in `fixtures/ingame/`. Fewer checks, and slower to
catch bugs.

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
     ItemSpec = Unique{unique_id} | Rare{base_id, mods: [{mod_id, tier, values}]}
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
- The LLM pulls out `NoteChange{entity_ref, kind, stat?, old?, new?, quote}`.
- `quote` must be a verbatim substring of the notes, and every number has to
  appear inside it.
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
| P5 | **Kill pinnacle bosses** | Hit DPS vs the pinnacle enemy model (boss resistances, penetration and damage taken) | **Main objective** | Gate at ≥ p25; **maximized** above it | Yes |
| P6 | Clear T15 maps | Hit DPS vs the T15 enemy model, plus AoE size/radius from skill stats | Gate | ≥ p25 for both | Yes |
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

### 8.2 "Not too expensive": the modest gear profile (my call)

Rare-item prices aren't knowable legitimately: the trade site has no
documented API, and we don't scrape it. Cost is controlled by **what gear is
allowed**:

- **Rares:**
  - slot templates, meaning a base type plus mod groups;
  - each mod capped at **mid tier**, for example at most the 3rd-best tier
    for the item level (tiers from RePoE `mods.json`, config);
  - normal prefix and suffix counts only.
- **Uniques:** at most N per build (default 2), and none that are:
  - boss-only or drop-restricted, using wiki `drop_monsters`,
    `is_drop_restricted` and `drop_areas` as a cited rarity proxy;
  - above a price cap, **if** a price source exists.
- **Prices:** poe.ninja PoE2 currency works, but unique types returned
  nothing. This is a **spike in M6**. If no documented source turns up, the
  report says "price not checked".
- The report lists the uniques it needs, with their drop source, and the
  rare mods it needs, with their tier, so you can judge cost yourself.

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
6. **Validate** (§6.6), **evaluate** every problem, and have the LLM write
   the explanation from the evaluation and its citations.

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
  - Disallowed uniques are replaced with a rare of the same slot carrying
    the stat groups the unique gave, where regular mods offer them.
  - There are no generic per-archetype templates in the MVP. `suggest` uses
    the chassis' trimmed items as its templates.
- **Which builds the answer key checks.** It checks both the **builds as
  imported** (from M3) and the **re-geared builds** (from M6).
  - The re-geared check needs our PoB-code export to write item text that
    PoB reads back the same. It uses RePoE `stat_translations` forward, and a
    round trip (export → PoB → same stats) is part of M6.
- **Stats are the source of truth on items.** Items store `stat_id + value`.
  `mod_id`/`tier` are filled in only when the match is unambiguous.
  - Hybrid, rune, crafted and desecrated lines that can't be matched to one
    tier are treated as **top tier** for the cap. That's conservative and
    shown in the report.

### 8.5 Honest limits

- Sheet DPS doesn't capture feel, clear speed, uptime or bugs.
- "Handles T15 and bosses" means it is **at least as good as the weaker end
  of known-good builds, on paper**. It is not a guarantee.
- Archetypes the engine doesn't support yet (damage over time, minions,
  triggers) get "can't evaluate yet" in the MVP.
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
  attacks and spells), spread across defence styles, plus at least 5 held-out
  eval builds.

**Tests:**
- Every build imports and validates, and coverage is reported.
- **Answer key (if allowed):** our engine stays within 2% of PoB on every
  reference build for the MVP problems.
- **Calibration:** at the modest profile, the reference set passes the bar
  except roughly its bottom quarter, as p25 implies.
- **`suggest`:** at least 4 of 5 held-out eval pairs pass the bar, and
  failures are reported with the problems they missed.
- The citation checker passes on every generated report: a golden test with
  the LLM stubbed, plus an optional live run.

## 10. Tech stack and repo layout [Skim]

- **Rust (stable, via mise)**, as a Cargo workspace producing one `poe2a`
  binary.
  - Libraries: `serde`/`serde_json`, `zstd`, `reqwest` (blocking or tokio),
    `clap`, `rayon` (parallel search), `thiserror`/`anyhow`.
  - Data formats: `quick-xml` + `flate2` + `base64` for PoB codes.
  - Tests: `insta` for snapshot tests.
- **Claude API over HTTP** (no official Rust SDK): the Messages API with
  user-defined tools and structured output (`output_config.format`).
  - Model `claude-opus-5-5` with adaptive thinking.
  - Server-side refusal fallbacks enabled.
  - The LLM sits behind a trait, so tests use a stub.
- **Dev/CI only:** LuaJIT (via mise) + a pinned PoB2 checkout for the answer
  key, run as a separate CI job.

```
poe2-advisor/
  Cargo.toml  mise.toml  README.md
  crates/
    sources/   repoe, ggg_tree, wiki, notes, economy, ladder   # fetch → data/raw
    snapshot/  normalize raw → Snapshot (typed), cite_ids, version index
    engine/    stats (id → Mod table), offence, defence, enemy models, breakdown, coverage
    build/     schema, validate, pob_code (import/export), stat_translations reverse
    advise/    problems, gear_profile, optimizer, [later] diff, starters
    llm/       http client, tools, cite_check, prompts/
    cli/       poe2a binary
  ref/builds/*.yaml   eval/builds/*.yaml   eval/backtest/<league>.yaml
  fixtures/           (small committed data slices, in-game measurements)
  tools/oracle/       (PoB2 headless harness: Lua bridge + compare script; CI only)
  vendor/pob/<tag>/   (gitignored)
  data/               (gitignored)
  docs/superpowers/{specs,plans}/
```

## 11. MVP and milestones (each is one or a few small stacked PRs) [Check]

| M | Delivers | Done when |
|---|---|---|
| M0 | Cargo workspace, mise (rust), CI (fmt, clippy, test) | CI passes |
| M1 | Sources + snapshot: RePoE at a version, GGG tree, wiki `items` drop fields | `poe2a snapshot build 1.0.1.2.2` is deterministic; fixtures tests |
| M2 | Build schema + PoB code import/export + reverse `stat_translations`; reference set v1 (≥15) + eval v1 (≥5) | All builds import; per-build list of unmatched lines |
| M3 | **Answer-key harness** (if approved): PoB2 headless dumps numbers for reference builds | Answer-key JSON committed per PoB tag |
| M4 | **Engine, part 1: P1 + P2 + P4** (attributes, mana, spirit, resistances, life/ES) + coverage | Within 2% of the answer key on all reference builds for these |
| M5 | **Engine, part 2: P5 + P6 + P3** (hit DPS vs pinnacle/T15 enemy models, max hit) | Within 2% on supported reference builds |
| M6 | Gear profile + thresholds (p25) + unique-price spike | Calibration test passes |
| M7 | **Goal 3:** `poe2a suggest --asc X --skill Y` (chassis → re-gear → optimize → evaluate → LLM report + cite check) | ≥4/5 held-out eval pairs pass; honest failures; checker green |
| M8+ | One problem at a time: P7 recovery, P8 ailments/stun, damage over time, minions, triggers. Then goal 1 (notes parser, data diff, starters, backtest) | Each step has its own answer-key tolerance and PR |

**MVP = M0–M7.** The engine milestones (M4, M5) are the bulk of the work.
They are split so that each PR adds one problem and is checked against the
answer key.

## 12. Open questions (for you) [Decide]

1. **PoB as a test-only answer key (§6.4)?** *Default: yes.* PoB would run in
   CI only, never in the tool. Without it we fall back to in-game numbers you
   record by hand.
2. **Is "modest gear" what you mean by not too expensive? (§8.2)** *Default:
   at most the 3rd-best mod tier, at most 2 non-chase uniques, all config.*
   Budgets in divines need rare-item pricing, which is goal 2 and has no
   legitimate source today.
3. **Bar strictness (§8.1).** *Default: p25.* A higher bar gives fewer
   suggestions that pass, but more confidence in each.
4. **Personal or commercial?** The wiki license is non-commercial. *Default:
   personal.*
5. **GGG OAuth app for ladder data.** Only goal 1 needs it. *Default: not
   needed for the MVP.*
6. **Interface.** *Default: a CLI that writes Markdown, JSON and a PoB code.*

## 13. Risks [Skim]

- **Engine scope.** The MVP covers hit builds only. Mitigation:
  - coverage scoring and "can't evaluate yet" instead of wrong numbers;
  - stat ids are implemented in order of how often they appear;
  - one problem per milestone.
- **Hidden mechanics.** Some game rules aren't visible in stat data, such as
  how stats interact or special rules that only exist in code. Mitigation:
  the answer key catches differences; each rule we discover is written down
  in `engine/` with a cite (wiki mechanic page or PoB source line, MIT).
- **Answer-key fragility** (LuaJIT, PoB lagging behind patches). This only
  affects CI. Pin the PoB tag and record which tag the answer key came from.
- **Reverse stat-translation mismatches** on PoB item text. Unmatched lines
  are listed and lower coverage.
- **Bar calibration** with too few builds or one archetype. Use at least 15
  builds across defence styles, show the sample size, and use per-archetype
  thresholds later.
- **Source drift** (RePoE or wiki schema changes). Schema checks at ingest
  fail loudly.
- **Hallucination.** The citation checker, numbers only from tool results,
  and golden tests.
- **Terms of service.** Only documented APIs, open repos and polite wiki API
  use. No getting around Cloudflare, and no unofficial endpoints.

## 14. Left to the builder [Skim]

- Exact snapshot struct shapes.
- The internal layout of the stat-id → Mod table.
- Search heuristics and time budgets.
- Prompt wording.
- The internals of the Lua bridge for the answer key.
- The coverage weighting formula, within §6.2's rules.
