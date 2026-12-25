# PoE2 Advisor — Core Design

Date: 2026-12-25 · Status: draft for review (rev 3: goal 3 is now the MVP) · Scope: design only, nothing built yet

## Review guide (start here, about 10 minutes)

**In one paragraph:** the MVP is **goal 3**. You give an ascendancy and/or a
skill, and it suggests a build that **passes a measurable endgame bar** in
Path of Building (PoB): T15 mapping and pinnacle bosses, on modest, not
"chase", gear. The bar comes from known-good builds, not from me. Code
produces every number and the LLM only explains it; a checker rejects any
number that isn't in a cited source row. The data comes from game-file
extracts (RePoE), GGG's official tree export and the wiki, with PoB run
headless. Goal 1 (patch → starters) comes after and reuses the same parts. Its
honest limit is that no legitimate source shows what skills and gear the meta
uses.

**Section tags:** each heading below is marked
**[Decide]** (needs your answer), **[Check]** (a call I made that changes
what gets built) or **[Skim]** (reference, low risk).

### Needs your attention most (in order)

1. **The viability bar (§8.1) [Check].**
   - What it is: "handles T15 maps and endgame bosses" is defined as passing
     these checks in PoB:
     - resistances capped;
     - bossing DPS, mapping DPS, max hit taken and life+ES each at or above
       the **25th percentile of known-good endgame builds**, re-run on the
       same gear.
   - What to check: is that the right test, and is p25 strict enough?
2. **"Not too expensive" (§8.2) [Decide].**
   - Rare-item prices can't be fetched legitimately, so cost is limited by
     *allowed gear*:
     - mid-tier rare mods;
     - at most 2 uniques, none boss-only or drop-restricted.
   - poe.ninja's currency prices work. **Unique prices returned nothing when
     I tried**, so that's a spike in M5.
   - What to check: does this match your idea of cheap to try?
3. **MVP cut (§11) [Check].** M0–M6 ends with `poe2a suggest` passing the bar
   for at least 4 of 5 held-out test pairs. Goal 1 is M7–M8.
4. **Curated builds (§9) [Check].** Both the bar and the starting builds
   depend on a hand-picked set of 15 or more known-good endgame builds. I'd
   draft it from cited guides, and the review falls on you.
5. **Remaining open questions (§12) [Decide]:**
   - personal or commercial (the wiki license is non-commercial);
   - whether you'll register a GGG app for ladder data (only goal 1 needs it);
   - whether a CLI is enough.

### Calls I made, worth a quick look

- Suggestions start from the closest known-good build and are improved
  with a PoB-scored search; no trees from scratch in the MVP (§8.3).
- Two fixed PoB setups, `mapping` and `bossing` (pinnacle boss) (§8.1).
- Reference builds and test builds are kept separate (§9).
- Python + DuckDB + Claude, CLI first (§10).
- poe2db and the trade site are never scraped (§5, §8.2).
- For goal 1, later: the notes-only first report, the version mapping, and
  running two PoB releases for before/after numbers (§7.0–7.0.3).

### Safe to skim

- §2: research results, already summarized above.
- §3: approaches; B is chosen.
- §4–§6: architecture, sources, schema.
- §7: goal 1, after the MVP.
- §13–14: risks, and what's left to the builder.

## 1. Intent [Skim]

A personal tool for Path of Exile 2 players that answers two questions with
cited, real data, not invented numbers:

1. **Ascendancy/skill → build (MVP; your goal 3).** Given an ascendancy
   and/or a main skill, suggest a build to try: passive tree, key items and
   stats, and gem setup. It has to **actually work in endgame (T15 maps and
   endgame bosses) without expensive gear** (§8).
2. **Patch → starters (after the MVP; your goal 1).** When GGG publishes
   patch notes, which starter builds are likely to be strong this patch or
   league, and why (§7).

**Order:** these were your priorities 1 and 3. You agreed on 2026-12-25 to
build goal 3 first, because it can be checked in PoB and doesn't depend on
the patch-notes timing problem.

Budget planning for about X divine (your goal 2) is **not designed here**.
Goal 3 only takes a thin slice of it, the modest gear profile (§8.2). The
architecture leaves room for the rest: price data is a separate source behind
the same interface, and the build schema has an optional cost field.

### Anti-goals (what would count as failure even if it runs)

- Any number in an answer (damage, tier, mod value, level requirement) that
  can't be traced to a stored source row. **No source, no number.**
- Presenting a guess about the meta as fact. The tool must label how
  confident it is and what evidence it used (§7).
- Scraping against a site's terms or around bot protection (Cloudflare 403s,
  closed APIs).
- Suggesting a build as "works in endgame" when it fails the PoB bar, or showing it without its failed checks.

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
| poe.ninja economy | `/poe2/api/economy/exchange/current/overview?league=…&type=Currency` (verified working); unique prices: spike in M5 (§8.2) | `data/economy/<league>/<utc-ts>.parquet` | Daily during a league; used only for the unique price cap |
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

## 7. Goal 1 (after MVP): what we can and can't actually know [Check]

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

## 8. Goal 3 (MVP): suggesting a build that actually works [Check — most important]

**Your requirement:** a suggestion should handle **most endgame farming, T15
maps and endgame bosses**, and shouldn't be too expensive to try. "Works"
therefore has to be a test the tool can run, not an opinion.

### 8.1 Viability bar (my call; the numbers come from data, not from me)

Every suggestion is run through PoB2 with **two fixed configs**:

- **`mapping`:** enemy = none, T15 map-level monsters.
- **`bossing`:** `enemyIsBoss = "Pinnacle"`, which is PoB2's own
  Guardian/Pinnacle Boss setting and uses PoB's pinnacle damage and
  penetration values.

The build passes when **all** of these hold, with gear at the *modest
profile* (§8.2):

| Check | Threshold |
|---|---|
| Elemental resistances capped (and chaos ≥ a set floor) | Hard rule: 75%, the game cap (from data) |
| Bossing DPS | ≥ **p25 of the reference set's** bossing DPS, with the reference builds re-run at the same modest profile |
| Mapping DPS | ≥ p25 of the reference set's mapping DPS |
| Max hit taken (PoB `MaximumHitTaken`, worst element/phys) | ≥ p25 of the reference set |
| Life + ES pool | ≥ p25 of the reference set |
| Attribute and level requirements met at `level_target` = 90 | Hard rule |

- Thresholds are **percentiles of known-good builds**, re-run under
  identical assumptions. The bar therefore moves with the patch and is never
  a number I made up.
- p25 means "at least as good as the weaker end of builds people actually
  clear endgame with". It is a config value.
- The report shows each check with the build's value, the threshold and the
  reference builds it came from. A build that fails is reported as failing,
  with the checks it missed, and is not hidden.

### 8.2 "Not too expensive": the modest gear profile (my call)

Rare-item prices aren't knowable legitimately. GGG's trade site has no
documented API, and we don't scrape it. Cost is therefore controlled by
**what gear is allowed**, not by pricing every slot:

- **Rares:** built from slot templates (base type plus the mod groups PoB
  says matter most). Each mod is capped at a **mid tier**, for example at
  most the 3rd-best tier for the item level. The cap is config, and tier
  data comes from RePoE `mods.json`. Mods are limited to the normal number
  of prefixes and suffixes, with no crafted perfection.
- **Uniques:** allowed only if they're **not "chase"**:
  - Not boss-only or drop-restricted. The wiki `items` table has
    `drop_monsters`, `is_drop_restricted` and `drop_areas`; we use those as a
    rarity proxy, and cite them.
  - Not over a price cap, **if** a price source is available (below).
  - At most N uniques per build. Default N = 2, config.
- **Price data, verified today:** poe.ninja's PoE2 *currency* exchange
  endpoint works (`/poe2/api/economy/exchange/current/overview?type=Currency`,
  and `Fragments` works too). It returned **nothing for the unique item
  types** I tried (`UniqueWeapon`, `UniqueArmour`, `UniqueAccessory`,
  `UniqueJewel`). Unique prices are therefore an **open spike in M7**. If no
  documented source turns up, the cheap-unique rule falls back to the drop
  proxy alone, and the report says "price not checked".
- Every report lists the uniques it needs, with their drop source, and the
  rare mods it needs, with their tier, so you can judge the cost yourself.

This is the thin slice of goal 2 that goal 3 needs. A real budget planner
("about X divine") is still later.

### 8.3 Pipeline

1. **Resolve input:** ascendancy and/or skill → snapshot ids. If only one is
   given, rank the other side by tag synergy with ascendancy nodes and by the
   reference set.
2. **Seed:** if the reference set has a build with this skill+ascendancy,
   start from it, re-based to the current snapshot. Otherwise start from the
   closest one by skill tags and its ascendancy notables.
3. **Re-gear to the modest profile:** replace the seed's gear with
   template rares and allowed uniques.
4. **Optimize against the bar**, using PoB, in rounds:
   - Supports: top-k compatible supports by Δ bossing DPS, chosen greedily.
   - Tree: a local swap search. Remove the lowest-value node, add the
     best-value reachable node, and keep a swap only if the bar checks don't
     get worse. Resistances are fixed by gear or tree before DPS is chased.
   - Gear mods: choose which mid-tier mod groups go in each template.
   - Stop when every check passes and a round gains less than 2%, or when the
     time budget runs out.
5. **Validate** (§6) and run the bar (§8.1). The LLM then writes the
   explanation from the build, the check results and the citations.

**Output:**

- Build JSON.
- PoB2 code, for you to open in PoB and confirm.
- Markdown report:
  - pass or fail for each check;
  - required uniques and rares, with tiers;
  - gem setup;
  - tree summary: keystones and notables, with the reasons;
  - what it can't know.

### 8.4 Honest limits

- **PoB DPS is a sheet number.** It doesn't capture clear speed, how a skill
  feels to play, mechanics where you have to stand still and channel, or
  bugs.
- **"Handles T15 and bosses" means it matches the weaker end of known-good
  builds on paper.** It is not a guarantee.
- **Skill+ascendancy pairs with no similar reference build** will start from
  a weaker seed and may not pass the bar. The report will say so instead of
  forcing a pass.
- **A tree built from scratch**, with no seed, is not in the MVP.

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

- Target: at least 15 endgame (T15 and pinnacle-capable) builds for 1.0.x for the MVP, then 20 or more; plus at least 5 per earlier league
  for backtests.
- Collection is manual. Guide sites publish PoB codes. We store the code and
  the link, not the guide text.

Tests:

- Every eval build imports into PoB2 and validates.
- `suggest(asc, skill)` for each held-out eval pair produces a valid build and is run through the viability bar. MVP target: at least 4 of 5 pass, and every failure is reported with the checks it missed.
- Calibration check: every reference build, re-run at the modest profile, should pass the bar except roughly its bottom quarter, which is p25 by construction. If not, the profile or the configs are off.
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

The order was changed on 2026-12-25 at your request: **goal 3 is the MVP**,
and goal 1 follows and reuses the same parts.

| M | Delivers | Done when |
|---|---|---|
| M0 | Repo skeleton, mise/uv, CI (lint and test) | `pytest` passes in CI |
| M1 | Sources + snapshots: RePoE at a version, GGG tree, wiki Cargo (including `items` drop fields) | `poe2a snapshot build 1.0.1.2.2` produces parquet; fixtures tests |
| M2 | Data query API with cite_ids | Query gem levels, node stats and mod tiers with citations |
| M3 | **Spike, then integration: PoB2 headless** (import code → calc JSON, `mapping`/`bossing` configs, `MaximumHitTaken`) | A reference build's DPS and max hit match the PoB GUI within 1% |
| M4 | Build schema + validator + PoB code round trip; reference set v1 (≥15 endgame builds) + eval set v1 (≥5, held out) | All builds validate and import |
| M5 | Viability bar + modest gear profile (§8.1–8.2); unique-price spike (poe.ninja) | Reference builds re-run at the modest profile; thresholds computed and cited |
| M6 | **Goal 3:** `poe2a suggest --asc X --skill Y` (seed → re-gear → optimize → bar → LLM report + cite check) | ≥4 of 5 eval pairs pass the bar; failures are reported honestly; citation checker green |
| M7 | Differ: notes parser (verbatim-quote extraction, entity linking) + data diff | `poe2a diff 1.0.0 1.0.1` gives a ChangeSet that marks noted vs stealth changes; notes-only ChangeSet from a pasted notes file |
| M8 | Goal 1: `poe2a starters --patch …` (P1/P2/P3 reports, reusing M3–M5) | Reports produced; backtest 0.5→1.0 recorded |
| Later | Ladder ingest (once an OAuth app is approved), tree built from scratch, web UI, goal 2 budget planner | — |

**MVP = M0–M6.**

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
5. **Is "modest gear" what you mean by not too expensive? (§8.2)** *Default: rares capped at mid-tier mods (at most the 3rd-best tier), at most 2 uniques, none boss-only or drop-restricted, plus a price cap if we find a documented price source. All of these are config values.* If you think in divines ("about 5 div to try it out"), that needs real rare pricing, which is goal 2 and has no legitimate data source today.
6. **Bar strictness (§8.1).** *Default: p25 of known-good endgame builds.* A higher bar gives fewer suggestions that pass but more confidence in each.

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
- **Bar calibration.** With too few reference builds, or builds of one archetype, p25 is noisy or skewed. Mitigation: at least 15 builds spread across archetypes (attack, spell, minion, DoT); the report shows how many builds the threshold came from; checks are per archetype once there are enough builds.
- **Modest-profile realism.** "Mid-tier rare" may not match what is actually cheap in a given league. Mitigation: it is config, and we can check it against a few real cheap items once a price source exists.
- **Terms of service.** Only documented APIs, open repos and polite wiki API
  use. No getting around Cloudflare, no poe.ninja builds scraping, no
  unofficial character-window endpoints.

## 14. Left to the builder [Skim]

The exact Parquet table shapes, how stat ids are normalized, the scoring
weights (config, tuned by backtest), prompt wording, and the internals of the
Lua bridge.
