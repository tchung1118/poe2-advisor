# PoE2 Advisor — Core Design

Date: 2026-12-25 · Status: draft for review · Scope: design only, nothing built yet

## Review guide (start here, about 10 minutes)

**In one paragraph:** code produces every number and the LLM only explains
it. A checker rejects any number in an answer that isn't in a cited source
row. The data comes from game-file extracts (RePoE), GGG's official tree
export and the wiki, with Path of Building run headless as the calculator.
For goal 1 the honest limit is that **no legitimate source shows what skills
and gear the meta uses**. The tool can say what changed and how that affects
known builds, but it can't say what people will play.

**Section tags:** each heading below is marked
**[Decide]** (needs your answer), **[Check]** (a call I made that changes
what gets built) or **[Skim]** (reference, low risk).

### Needs your attention most (in order)

1. **Is goal 1 framed right? (§7.0, §7)** Notes come out about a week before
   launch, but game data only updates *at* launch, so the first starter
   report has to work **from the notes alone**. It is labeled as an estimate
   and gets sharper as data (P2) and PoB (P3) arrive. If you expected exact
   numbers on notes day, that isn't possible, and this is the place to say so.
2. **The four open questions (§12) [Decide].** The ones that matter most:
   - *Personal or commercial?* Commercial use removes the wiki data (its
     license is non-commercial).
   - *Will you register an app with GGG?* Without it there's no popularity
     data at all, even ascendancy shares.
   Each question has a default if you don't answer.
3. **What "likely strong" is scored on (§7, score inputs a–d) [Check].** It
   uses PoB before/after numbers for known builds, the size of buffs and
   nerfs by tag, how much the build depends on specific gear, and optionally
   last league's ladder shares. Is that the right idea of "strong starter"
   for you? For example, should league-start cost or how smooth it is to
   level matter more?
4. **MVP cut (§11) [Check].** MVP is M0–M6, meaning goal 1 end to end. Goal 3
   (`suggest`) is M7, right after. If you'd rather see goal 3 sooner, the
   order can be swapped.
5. **Curated builds (§9) [Check].** The quality depends on a hand-picked set
   of known-good builds, which I'd draft from cited guides and you'd review.
   That review work falls on you.

### Calls I made, worth a quick look

- How a patch maps to a data version (§7.0.1).
- Computing before/after numbers by running two PoB releases (§7.0.2).
- `starters` ranks only pairs that have a known build or are touched by a
  change, not all 1,279 × 23 (§7.0.3).
- Reference builds and test builds are kept separate (§9).
- Python + DuckDB + Claude, CLI first (§10).
- poe2db is never scraped (§5).

### Safe to skim

§2 (research results, already summarized above), §3 (approaches; B is
chosen), §4–§6 (architecture, sources, schema), §8 (goal 3 mechanics), §13–14.

## 1. Intent [Skim]

A personal tool for Path of Exile 2 players that answers two questions with
cited, real data, not invented numbers:

1. **Patch → starters (priority 1).** When GGG publishes patch notes, which
   starter builds are likely to be strong this patch or league, and why
   (which concrete changes help or hurt them).
2. **Ascendancy/skill → build (priority 3).** Given an ascendancy and/or a main
   skill, suggest a build to try: passive tree, key items and stats, and skill
   gem and support setup.

Priority 2 (builds for a budget of about X divine) is **not designed here**.
The architecture only has to leave room for it: price data is a separate
source behind the same interface, and the build schema has an optional cost
field.

### Anti-goals (what would count as failure even if it runs)

- Any number in an answer (damage, tier, mod value, level requirement) that
  can't be traced to a stored source row. **No source, no number.**
- Presenting a guess about the meta as fact. The tool must label how
  confident it is and what evidence it used (§7).
- Scraping against a site's terms or around bot protection (Cloudflare 403s,
  closed APIs).

## 2. Verified research (2026-12-25) [Skim]

| Claim in the brief | Verified result |
|---|---|
| poe2wiki Cargo works like the PoE1 wiki | **Yes.** `https://www.poe2wiki.net/w/api.php?action=cargoquery&tables=…&fields=…&format=json` works, along with `action=cargotables` and `action=cargofields`. Quirk: `_pageName` must be aliased (`fields=_pageName=page`), or MediaWiki throws `MWException`. `Special:CargoExport` also works, but `robots.txt` disallows `/index.php`, so use `api.php`. |
| skill_gems has about 970 rows | **Now 1,279** (skill 1,279; skill_levels 13,789; skill_stats_per_level 18,658; passive_skills 9,641; items 4,233; mods 19,086; ascendancy_classes 23). There are 50 Cargo tables in total, including `versions`, `item_mods`, `mod_stats`, `passive_skill_stats`. |
| Wiki license | **CC BY-NC-SA 3.0 (non-commercial).** That is fine for a personal or non-commercial tool, and needs attribution. It blocks commercial use of wiki-derived data. |
| Patch notes | Official notes are on the pathofexile.com forum, which returns 403 (Cloudflare) from this container. **The wiki copies them verbatim** into `Version_<x>` pages (for example `Version_1.0.1`, released 2026-12-23), with `{{il|Item}}` links, and the `versions` Cargo table lists every patch since 0.1.0. |
| poe2db.tw has no API | Confirmed: there's no API or export, only a privacy page with no ToS found. `robots.txt` blocks only `/marked` and `/markdown_history`. It is **used only for humans to cross-check, not ingested.** Everything it shows comes from game files that RePoE already extracts. |
| Game-file extraction | **`repoe-fork/poe2` (MIT)** publishes JSON extracted from the GGPK, including `skill_gems.json` (1,494 entries), `skills.json`, `mods.json`, `base_items.json`, `uniques.json`, `stat_translations/`, `passive_skill_trees/Default.json` and `ascendancies.json`. It makes **one git commit per game version** (latest is "Export 1.0.1.2.2", 2026-12-24). The git history is a ready-made, versioned record of game data. `PyPoE` (GPL-3) is the upstream extractor; we don't need to run it. |
| No official PoE2 tree | **Wrong: there is one.** `github.com/grindinggear/poe2-skilltree-export` is GGG's own export (releases 0.4.0, 0.5.2, 0.5.5, 1.0.0; last pushed 2026-12-23). `data.json` has `classes, groups, nodes (5,630), jewelSlots, skillOverrides`, and the repo includes assets. It has no license file, but GGG publishes it for tool developers through its developer docs. |
| PoB for PoE2 reusable | **Yes.** `PathOfBuildingCommunity/PathOfBuilding-PoE2` is MIT and active (pushed 2026-12-24). It ships `src/HeadlessWrapper.lua`, which runs PoB without a GUI under LuaJIT, plus `src/Data/` (Gems, Skills, Mods, Uniques…), `src/TreeData/` per version (0_1 … 1_0) and `src/Export/`. Community projects (for example `pob-mcp`) already drive it headless. |
| poe.ninja builds API closed | **Confirmed.** `/poe2/builds` returns 403 (Cloudflare) and `/swagger` returns 403. `/poe2/api/data/index-state` returns 200 and lists `buildLeagues`/`economyLeagues`, but the build data itself is internal. The economy API is still usable later for goal 2. |
| Official meta data | GGG API `GET /league/<league>/ladder?realm=poe2` gives **only the top 1,000** entries, with rank, character `name/level/class` (class carries the ascendancy) and `depth`. It has **no skills, gear or tree.** It needs the `service:leagues:ladder` scope, which needs a **confidential client** (`client_credentials`), which needs an app registered with GGG. `GET /character/poe2/<name>` does include equipment, skills and passive hashes, but only for the **authorizing user's own** characters (`account:characters`). |

**Consequence:** there is **no legitimate, automatic source of "what skill and
gear the top players use"** for PoE2 today. Ascendancy share in the top 1,000
is the only official popularity signal, and only once the league is running.

## 3. Approaches considered [Skim]

| | A. LLM-first RAG | B. **Data-first engine + LLM narrator (chosen)** | C. Pure rules/stat engine, no LLM |
|---|---|---|---|
| How | Index wiki, notes and guides; the LLM writes answers with citations | Versioned data store + PoB headless calculator + deterministic patch differ; the LLM only plans, retrieves via tools and explains, and every number comes from a tool result | Hand-written scoring of skills from data diffs and PoB output |
| Pros | Fastest to demo | Numbers are checkable; answers are reproducible; suggested builds get validated by PoB | Fully deterministic |
| Cons | Invents numbers; hard to validate | More upfront plumbing | Can't turn notes into reasoning ("this support now fits this skill"); brittle |

B fits the "cite, don't invent" requirement. A can't meet it. C can't produce
the "why".

## 4. Architecture [Skim]

```
            ┌──────────────── ingest (offline, per game version) ────────────────┐
 RePoE git ─┤ repoe-fork/poe2 @ commit  → normalize → snapshot/<ver>/*.parquet    │
 GGG tree  ─┤ poe2-skilltree-export @tag → normalize → snapshot/<ver>/tree        │
 Wiki      ─┤ Cargo (api.php) + Version_<x> notes → snapshot/<ver>/wiki_*, notes  │
 PoB2      ─┤ PathOfBuilding-PoE2 @tags, one checkout per patch                  │
 Ladder    ─┤ GGG ladder API (optional, needs OAuth app) → ladder/<league>/<ts>   │
            └────────────────────────────────────────────────────────────────────┘
                      │ every row carries Source{kind, url/repo, ref, fetched_at}
                      ▼
   ┌───────────────────────────┐   ┌─────────────────────────┐
   │ data layer (DuckDB views  │◄──│ differ: snapshot A vs B │──► ChangeSet (structured)
   │ over per-version parquet) │   │ + patch-note parser     │    each change cites both
   └──────────┬────────────────┘   └─────────────────────────┘    data rows + note line
              │
   ┌──────────▼──────────┐   ┌────────────────────────────┐
   │ build schema (Build)│◄─►│ calculator: PoB2 headless  │  import/export PoB codes,
   │ pydantic models     │   │ (LuaJIT subprocess, JSON)  │  compute DPS/EHP, validate
   └──────────┬──────────┘   └────────────────────────────┘
              │
   ┌──────────▼──────────────────────────────────────────┐
   │ advisor services                                    │
   │  • starters(patch) → ranked list + evidence (goal 1)│
   │  • suggest(ascendancy?, skill?) → Build (goal 3)    │
   │  • [later] budget(build, divines) ← economy source  │
   └──────────┬──────────────────────────────────────────┘
              │ tools (read-only): query_data, get_changes, calc_build, …
   ┌──────────▼──────────┐
   │ LLM layer (Claude)  │  tool use only; output = JSON with citation ids;
   │ + citation checker  │  checker rejects any number not in a tool result
   └──────────┬──────────┘
              ▼
        CLI (typer) → Markdown report        [later: small web UI]
```

### Key rules

- **Source of truth for game mechanics:** RePoE (game files) first, then the
  GGG tree export, then the wiki (for human-readable text, acquisition and
  patch notes). PoB2 data is used for calculation only. When RePoE and the
  wiki disagree, show both and flag it.
- **Everything is versioned by game version** (`1.0.1.2.2`-style string from
  RePoE, mapped to the wiki `versions` patch, for example `1.0.1`). A query
  always names a snapshot.
- **The LLM never sees raw scraping**. It calls typed tools over the data
  layer. Each tool result row has a `cite_id`. The final answer is structured
  JSON (claims[] → cite_ids[]). A deterministic **citation checker** pulls
  every number out of the prose and fails the answer if it doesn't appear in
  the cited rows. A failed answer is retried once, then shown with the
  offending claims removed and flagged.

## 5. Data sources: fetching and caching [Skim]

| Source | Fetch | Cache/versioning | Refresh trigger |
|---|---|---|---|
| RePoE `repoe-fork/poe2` | `git clone --filter=blob:none`; `git checkout <commit>` for each version (commit message "Export <ver>") | `data/raw/repoe/<ver>/` (read-only) → `data/snapshots/<ver>/*.parquet` | New commit on master (poll the GitHub API daily) |
| GGG tree export | GitHub release tag download | `data/raw/ggg-tree/<tag>/data.json` | New release |
| poe2wiki Cargo | `api.php?action=cargoquery`, paged with `limit=500&offset=`, `_pageName` aliased, User-Agent `poe2-advisor/<ver> (personal tool)`, at most 1 request/second | `data/raw/wiki/<date>/<table>.jsonl`, linked to the nearest game version by date | Daily while a patch is fresh, otherwise weekly |
| Wiki patch notes | `action=parse&page=Version_<x>&prop=wikitext`; the list of patches comes from the `versions` table | `data/raw/notes/<x>.wikitext` | When a new `versions` row appears |
| PoB2 | `git worktree` per release tag, picked by patch date (§7.0.2) | `vendor/pob/<tag>/` (gitignored) | `poe2a pob fetch` when a new tag appears |
| GGG ladder (optional) | OAuth `client_credentials`; `/league/<l>/ladder?realm=poe2`, 1,000 entries | `data/ladder/<league>/<utc-ts>.parquet` | Every 6 hours during a league, if credentials exist |
| poe.ninja economy (later, goal 2) | Documented economy endpoints | `data/economy/…` | Not in MVP |
| poe2db.tw | **Not ingested.** Links only, for a human to check | — | — |

Raw data is never edited. Normalized snapshots are rebuilt from raw data by a
deterministic job, so `rebuild --version X` gives byte-identical output.
`data/` is git-ignored. A small `data/fixtures/` (a few rows per table from
two versions) is committed for tests.

## 6. Build schema (`Build`, pydantic v2, JSON-serializable) [Skim]

```text
Build
  id, name, game_version            # snapshot this build is valid for
  class, ascendancy                 # ids from snapshot ascendancy table
  level_target                      # e.g. 70 (starter), 90 (mapping)
  tree: PassiveTree
     nodes: [node_hash]             # GGG export hashes
     ascendancy_nodes: [node_hash]
     weapon_set_nodes: {1: [...], 2: [...]}
     jewels: [{socket_hash, item: Item}]
  skills: [SkillGroup]
     main: bool
     gem: {id, level, quality}      # id = RePoE skill gem id
     supports: [{id, level}]
     slot/weapon_set: optional
  gear: {slot: ItemSpec}            # slot ∈ PoB2 InventorySlots
     ItemSpec = {unique_id?} | {base_id, required_mods: [ModReq], priority}
     ModReq = {stat_id | mod_group, min?, why}
  key_stats: [{stat_id, target, why}]   # e.g. resistances capped, +skill levels
  pob_code?: str                    # round-trippable export
  calc?: CalcResult                 # filled by calculator: dps, ehp, res, life/es, warnings
  provenance: [cite_id]             # where every choice came from
  estimated_cost?: Cost             # reserved for goal 2; unused in MVP
```

A build has to pass **validation** before anyone sees it:

- Every id resolves in the snapshot named by `game_version`.
- The tree is connected from the class start and within the point budget for
  `level_target`.
- Gems are compatible (support tags against skill tags, using RePoE data).
- PoB2 imports it without errors, and `calc` is filled in.

## 7. Goal 1: what we can and can't actually know [Check — most important]

### 7.0 Timeline: the notes-only window is the main case (decision) [Check]

GGG publishes notes for a major patch about a week **before** launch. Game
files, and so RePoE, only update **at** launch, and PoB2 follows a few days
later. "When patch notes come out" is therefore mostly a **notes-only**
problem. The report runs in phases, and each phase replaces the one before
it:

| Phase | Available | Report quality |
|---|---|---|
| P1 notes-only (main) | Notes text + previous snapshot + previous PoB | Changes pulled out of the notes and applied to *old* data: "Skill X damage +25%" becomes an estimated PoB Δ, made by patching the old numbers wherever the note states a number. Labeled **estimate**. |
| P2 data | RePoE export for the new version | Exact data diff; note claims checked against data; stealth changes found |
| P3 calc | PoB2 release for the new version | Real PoB Δ for reference builds |

The **notes parser** is therefore a first-class part (M3), not a fallback.

- The LLM pulls out `NoteChange{entity_ref, kind(buff|nerf|rework|new|removed), stat?, old?, new?, quote}`.
- `quote` must be a verbatim span of the note, checked with an exact
  substring match.
- Every number has to appear inside `quote`. A note line is a citable
  source, and its cite_id points to the notes file plus a line range.
- Entities are resolved to ids through `{{il|…}}` links first and fuzzy name
  matching second. Anything still unresolved is listed, not dropped.

**Notes input:** the wiki `Version_<x>` page when it exists. Otherwise the
user passes a URL or pastes the text (`poe2a starters --notes-file`), because
the official forum is behind Cloudflare and must not be scraped.

### 7.0.1 Version mapping (my call) [Check]

- A **patch** is a wiki `versions` row (for example `1.0.1`).
- Its data snapshot is the **last RePoE export whose version string starts
  with that patch's game version and was committed before the next patch's
  release date**, which is the settled state after hotfixes.
- Its tree is the **latest GGG tree-export tag ≤ the patch's major.minor**.
- `diff A B` compares those two snapshots. The mapping is stored in
  `data/snapshots/index.parquet` and can be overridden by hand.

### 7.0.2 Which PoB computes which number (my call) [Check]

PoB2 uses its own bundled data. Δ is therefore computed by running the
**same build code under two PoB2 tags**: the release that matches each
patch, picked by release date from the tag list (v2.5 … v2.49 exist). Each
tag is set up once as a separate checkout under `vendor/pob/<tag>/`, managed
by `poe2a pob fetch`. The submodule idea is dropped.

In P1, where no new PoB exists, the "new" side is the old PoB with RePoE-style
overrides for the stated note numbers. This is best effort and labeled. We
do not inject RePoE data into PoB in general.

### 7.0.3 What `starters` ranks (my call) [Check]

The candidate set is skill+ascendancy pairs that either
(a) have a reference build, or
(b) have a main-hit skill or ascendancy touched by ≥1 change in the
ChangeSet.

Results come in two tiers:

- **measured**: has a reference build, so there is a PoB Δ.
- **tag-estimate**: scored only by tag-weighted changes, shown separately,
  with lower confidence.

We don't rank all 1,279 × 23 combinations.

**Knowable, with high confidence and fully cited (once P2 data exists):**

- *What changed.* Number-by-number diff of RePoE snapshots between versions:
  gem stats per level, support multipliers, passive node stats, ascendancy
  nodes, unique mods, base types, mod tiers. Each diff row is joined to the
  patch-note line that mentions the entity, matched by `{{il|…}}` links and
  name. That gives two kinds of change: **"noted and in data"**, and
  **"in data, not in notes"** (stealth changes, worth flagging).
- *Effect on reference builds.* For each build in the reference set (§9),
  run PoB2 on the old snapshot and on the new one and report Δdps and Δehp.
  This needs PoB2 updated for the new patch. PoB usually lags a few days
  behind a major patch, so the report says which PoB version it used.

**Partly knowable (heuristic, labeled "estimate"):**

- *Starter suitability.* We score skill+ascendancy pairs on:
  (a) PoB Δ for reference builds that use them;
  (b) number and size of buffs and nerfs touching their tags (tags come from
  data);
  (c) gear dependence: how many of the build's key items are uniques or
  specific mods, as a proxy for cost to start;
  (d) last league's ascendancy share in the top 1,000 ladder, only if ladder
  credentials exist, with the date and sample size shown.
  The LLM writes the explanation and the score comes from code. Weights are
  config, tuned by backtesting.

**Not knowable (stated in every report):**

- What top players will actually play, or how clearly the league mechanic
  favors a playstyle before the league starts.
- Which skills and gear the meta uses. There is no legitimate source: the
  ninja builds API is closed and the GGG ladder has no gear or skills.
- Feel factors: clear speed, mobility, bugs, desync, and changes the notes
  and data miss (server-side tuning).
- Values for new content before RePoE and PoB update. Until then the report
  covers **notes only**, and says so.

**Backtesting:** RePoE history plus wiki notes cover 0.1 → 1.0.1, so we can
run "predict from version N-1 → N" for 0.3, 0.4, 0.5 and 1.0. We compare the
output with what happened, using a small hand-written list of each league's
consensus strong starters, with a source cited for each (guide or tier
articles, ladder shares when we have them). The metric is overlap of the top
10 (precision@10). This is a sanity check, not proof.

## 8. Goal 3: suggesting a build [Skim]

1. **Resolve input:** ascendancy and/or skill → snapshot ids. If only one is
   given, rank the other side by tag synergy with ascendancy nodes and by the
   reference set.
2. **Seed:** if the reference set has a build with this skill+ascendancy, start
   from it, re-based to the current snapshot. Otherwise use the closest one by
   skill tags.
3. **Fill in:**
   - Supports: candidates ranked by PoB Δdps, trying the top-k compatible
     supports greedily.
   - Tree: path towards notables whose stats match the skill's damage and
     defence tags, using shortest-path over the GGG node graph within the
     point budget, then a PoB-scored local swap pass.
   - Gear: slot templates, meaning base type by weapon and attribute
     requirement plus the mod groups that PoB says matter most for this build.
   - Uniques: only those whose mods show a PoB gain.
4. **Validate** (§6), then the LLM writes the explanation from the build and
   its citations.

The output is a Build JSON, a PoB2 code to open in PoB, and a Markdown report.

The MVP scope for this goal is limited: supports and gear templates get
optimized, and the tree is seeded from the reference build plus a small swap
search. Optimizing a tree from scratch is a later milestone.

## 9. Reference set and evaluation set [Check]

Two separate sets, so the tests aren't circular:

- **Reference set** `ref/builds/*.yaml` seeds `suggest` and the
  "measured" tier of `starters`.
- **Eval set** `eval/builds/*.yaml` is held out. `suggest` is tested against
  eval builds whose skill+ascendancy is **not** in the reference set, or in a
  leave-one-out run over the reference set.

**Collection (my call):** I draft both sets from public guide or creator PoB
codes and record the URL for each. You review them in the PR. Past-league
codes for backtests come from the same sites' archived guides. If one league
has fewer than 5 codes we can verify, its backtest uses only the tag-estimate
tier and says so.

Each build has a PoB2 code,
`game_version`, a source URL (guide or creator), the date collected and tags
(starter/endgame).

- Target: at least 20 builds for 1.0.x, plus at least 5 per earlier league
  for backtests.
- Collection is manual. Guide sites publish PoB codes. We store the code and
  the link, not the guide text.

Tests:

- Every eval build imports into PoB2 and validates.
- `suggest(asc, skill)` for each eval pair produces a valid build, with
  Δdps against the eval build shown.
- Citation checker passes on all generated reports (golden test with the LLM
  stubbed, plus a nightly live run).

## 10. Tech stack and repo layout [Skim]

- **Python 3.13** with **uv**. Data handling: **DuckDB + Parquet**, **pydantic
  v2**, **httpx**, **typer** CLI, **pytest**.
- **LuaJIT** for headless PoB2, via mise. Fallback: a pinned Docker image.
- **Claude API** (`anthropic` SDK), tool use with structured output. Default
  model `claude-sonnet-5-5`, `claude-opus-5-5` for the starters report. LLM
  calls are behind an interface, so tests use a stub.

```
poe2-advisor/
  pyproject.toml  mise.toml  README.md
  src/poe2advisor/
    sources/      repoe.py ggg_tree.py wiki.py notes.py ladder.py   # fetch → data/raw
    snapshot/     build.py schema.py                                # raw → parquet, versions
    data/         store.py (DuckDB views, cite_id)                  # query API
    diff/         data_diff.py notes_parser.py link.py             # ChangeSet
    build/        model.py validate.py pobcode.py                   # Build schema
    calc/         pob.py  lua/bridge.lua                            # PoB2 headless
    advise/       starters.py suggest.py scoring.py
    llm/          tools.py client.py cite_check.py prompts/
    cli.py
  vendor/pob/<tag>/               (gitignored; per-tag PoB2 checkouts)
  ref/builds/*.yaml
  eval/builds/*.yaml  eval/backtest/<league>.yaml
  data/  (gitignored)  data/fixtures/ (committed)
  tests/
  docs/superpowers/{specs,plans}/
```

## 11. MVP and milestones (each is a small stacked PR or a few) [Check]

| M | Delivers | Done when |
|---|---|---|
| M0 | Repo skeleton, mise/uv, CI (lint and test) | `pytest` passes in CI |
| M1 | Sources + snapshots: RePoE at a version, GGG tree, wiki Cargo, notes | `poe2a snapshot build 1.0.1.2.2` produces parquet; fixtures tests |
| M2 | Data query API with cite_ids | Query gem levels or node stats with citations |
| M3 | Differ: notes parser (verbatim-quote extraction, entity linking) + data diff + linking | `poe2a diff 1.0.0 1.0.1` gives a ChangeSet that marks noted vs stealth changes; notes-only ChangeSet from a pasted notes file |
| M4 | **Spike, then integration: PoB2 headless** (import code → calc JSON) | An eval build's DPS matches the PoB GUI within 1% |
| M5 | Build schema + validator + PoB code round trip; reference set v1 (≥10) + eval set v1 (≥5, held out) | All eval builds validate |
| M6 | Goal 1 report: `poe2a starters --patch 1.0.1` (scoring + LLM narration + cite check) | P1 (notes-only) and P2/P3 reports produced; citation checker green; backtest 0.5→1.0 run and recorded |
| M7 | Goal 3: `poe2a suggest --asc X --skill Y` (seeded) | Valid builds for all eval pairs |
| Later | Ladder ingest (once an OAuth app is approved), tree optimizer, web UI, goal 2 budget (economy source + `estimated_cost`) | — |

**MVP = M0–M6.** Goal 1 runs end-to-end on real data. M7 follows straight
after.

## 12. Open questions (for the user) [Decide]

1. **Commercial or personal?** The wiki is CC BY-NC-SA. If this might ever be
   sold or ad-supported, wiki data has to go and we rely on RePoE (MIT) plus
   the GGG tree only. *Default assumed: personal or non-commercial.*
2. **GGG OAuth app.** Will you register a confidential client with GGG to get
   ladder ascendancy shares? Without it, goal 1 has no popularity signal at
   all. *Default: design for it, MVP works without it.*
3. **Interface.** A CLI that writes Markdown reports is assumed. Is a web UI or
   Discord bot needed early?
4. **Curation.** Backtest ground truth (each past league's strong starters) and the reference and eval build sets: *default: I draft them from cited guide, tier and creator sources, and you review them in the PR (§9).*

## 13. Risks [Skim]

- **PoB headless fragility** (LuaJIT, native modules, PoB lagging behind a
  patch). Mitigation: M4 is a spike first, the PoB version is pinned, the
  build is containerized as a fallback, and reports say which PoB version
  they used.
- **RePoE lag or breakage** after a patch. Mitigation: fall back to a
  notes-only report, clearly labeled.
- **Source drift** (wiki schema changes, RePoE file renames). Mitigation:
  schema checks at ingest that fail loudly.
- **Hallucination despite tools.** Mitigation: the citation checker, numbers
  only from tool results, and golden tests.
- **Overclaiming meta knowledge.** Mitigation: a fixed "what this can't know"
  section in each report, and confidence labels.
- **Terms of service.** Only documented APIs, open repos and polite wiki API
  use. No getting around Cloudflare, no poe.ninja builds scraping, no
  unofficial character-window endpoints.

## 14. Left to the builder [Skim]

The exact Parquet table shapes, how stat ids are normalized, the scoring
weights (config, tuned by backtest), prompt wording, and the internals of the
Lua bridge.
