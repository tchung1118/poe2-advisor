# Research: verified source facts

> Read only when you need a source's quirk or limit. These were verified on
> 2026-12-25, so re-check before relying on counts.
> Owner: stream A · Budget: 8 KB

| Source | Facts |
|---|---|
| **poe2wiki.net Cargo** | `https://www.poe2wiki.net/w/api.php?action=cargoquery&tables=…&fields=…&format=json` works; so do `action=cargotables` and `action=cargofields`. **`_pageName` must be aliased** (`fields=_pageName=page`), or the server throws `MWException`. `robots.txt` disallows `/index.php`, so use `api.php`. There are 50 tables. Row counts: skill_gems 1,279; skill_levels 13,789; skill_stats_per_level 18,658; passive_skills 9,641; items 4,233; mods 19,086; ascendancy_classes 23. The `items` table has `drop_monsters`, `drop_areas` and `is_drop_restricted`. **Licence: CC BY-NC-SA 3.0.** |
| **Wiki patch notes** | `Version_<x>` pages quote GGG's notes verbatim, with `{{il|Item}}` links. Fetch them with `action=parse&page=Version_1.0.1&prop=wikitext`. The `versions` table lists every patch since 0.1.0; the latest is 1.0.1, released 2026-12-23. |
| **pathofexile.com** | The forum and `/news/rss` return **403 (Cloudflare)** from workspaces. Don't try to get around it. |
| **RePoE `repoe-fork/poe2`** (MIT) | JSON extracted from the game files, with **one git commit per game version** (for example "Export 1.0.1.2.2"). `data/` has `skill_gems.json` (1,494), `skills.json`, `mods.json`, `base_items.json`, `uniques.json`, `stat_translations/`, `ascendancies.json`, `default_monster_stats.json` (per-level monster stats) and `passive_skill_trees/Default.json`. The tree file has 5,631 passives **with stats as ids plus values**. |
| **GGG tree export** | `grindinggear/poe2-skilltree-export`, tags 0.4.0 … 1.0.0. `data.json` has classes, groups, nodes (5,630), jewelSlots and skillOverrides. |
| **PoB2** (MIT) | `PathOfBuildingCommunity/PathOfBuilding-PoE2`, tags v2.5 … v2.49.3. It has `src/HeadlessWrapper.lua`, an `enemyIsBoss` setting (None/Boss/Pinnacle/Uber) and `MaximumHitTaken`. The calc and parser Lua is 33,601 lines. Used **only** by the answer key. |
| **Stat scope** | Distinct stat ids: 1,600 on the tree; 528 on normal rare prefixes and suffixes; 6,052 across all mods. |
| **poe.ninja** | `/poe2/builds` and `/swagger` return 403. `/poe2/api/economy/exchange/current/overview?league=<L>&type=Currency` works, and so does `Fragments`. The `Unique*` types returned nothing. |
| **GGG API** | The PoE2 ladder returns the **top 1,000** only: rank, name, level, class (with ascendancy) and depth. No gear, skills or tree. It needs a confidential client with the `service:leagues:ladder` scope. Characters (gear, skills, passive hashes) are available only for the authorizing user's own characters. |
| **poe2db.tw** | No API, and no ToS found. **Not ingested.** |
| **MCP** | Official Rust SDK `rmcp` (`modelcontextprotocol/rust-sdk`), 3.17.0. |
| **Workspace** | No system Python and no sudo. Tools come from mise; `/cache/mise` is shared. The cargo cache is per workspace. |
