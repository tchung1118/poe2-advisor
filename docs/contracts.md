# Contracts (`crates/types`, `schemas/`)

> The shared types and file formats; **the only cross-stream interfaces**.
> Read the section for the types you produce or consume.
> Owner: W0, then contract-change PRs only · Budget: 10 KB

## Rules

- Changes go in their own PR, touching only `crates/types` and `schemas/`,
  plus purely mechanical compile fix-ups in other crates (e.g. adding the new
  field to struct literals in tests); nothing else.
  - **Additive** changes (new optional fields, new variants of a
    `#[non_exhaustive]` enum) merge quickly. Non-exhaustive (growth sets):
    SourceKind, PassiveKind, ModGen, GemKind, QueryKind, OpError, ConfigRef,
    BossKind, CoreTest, Archetype, DefenceStyle, StatFormat, ItemSpec.
    Closed (a new variant is breaking): ProblemId, ProblemKind, Verdict,
    SkillRole.
  - **Breaking** changes need agreement from the affected streams, listed in
    the PR.
- All types are `serde`. JSON schemas are generated into `schemas/` by
  `cargo run -p types --bin gen-schemas`. CI fails if they're stale.
- Every top-level file type (Snapshot, Build, Evaluation, ExpectedValues,
  RefBuild) carries `schema_version`.
- All numbers are finite; producers report an unbounded result (e.g. immune
  max hit) as `f64::MAX`. `to_canonical_json` rejects NaN and infinities.

## Provenance

```text
Source   { kind: repoe|ggg_tree|wiki|notes|economy|ladder|ingame|answer_key|fixture,
           repo_or_url, ref /* commit, tag, revid, date */, path, key, fetched_at }
CiteId   = "{kind}@{ref}:{path}#{key}" (deterministic; `%`, `@`, `:`, `#` escaped in ref/path/key), e.g. "repoe@<commit>:mods.json#<mod_id>"

`fixture` sources are synthetic test data. They must never be shown to users
as game numbers (`Status.synthetic` flags a fixture snapshot).
```

## Snapshot (produced by A, consumed by everyone)

```text
Snapshot { game_version, built_from: [Source],
  gems:        {id → Gem{ name, tags, kind: active|support|meta, levels: [Level{ stats:{stat_id→num}, cost, … }], cite }},
  skills:      {id → SkillData{ base damage, cast/attack time, types, stats per level, cite }},
                 // skill base damage lives in SkillLevel.stats
  mods:        {id → Mod{ group, domain, gen: prefix|suffix|implicit|…, tier, ilvl, stats:[{stat_id,min,max}], cite }},
  passives:    {hash → Passive{ name, kind, stats:{stat_id→num}, edges, ascendancy?, cite }},
  uniques:     {id → Unique{ base, stats:[{stat_id,min,max}], drop: {monsters, areas, restricted}, cite }},
  bases:       {id → Base{ class, implicit stats, properties:{stat_id→num} /* attack time, damage, crit, armour/evasion/ES */, requirements, cite }},
  classes:     {id → Class{ name, start_node: hash, ascendancies:[id], cite }},   // GGG tree export `classes`
  point_budget: PointBudget{ level, passive_points, ascendancy_points, weapon_set_points, cite },  // at level_target (90)
  stat_translations: [StatTranslation],  // RePoE stat_translations/*.json, English only, kept in RePoE's shape:
  monsters:    {level → MonsterStats},   // default_monster_stats.json
}

StatTranslation { ids:[stat_id],            // one entry can cover several stats (multi-stat lines)
  hidden: bool, source_file,
  lines:[ TranslationLine{ conditions:[{min?, max?, negated}],   // one per id, in `ids` order
                           formats:["#"|"+#"|"ignore"],          // one per id
                           index_handlers:[[handler]],          // one list per id, e.g. "divide_by_one_hundred"
                           text, reminder_text?, is_markup } ] }
// used for reverse matching (C) and display; a lookup index by stat id is built at load time, not stored
```

## Build (produced by C/H, consumed by the engine, advise and ops)

```text
Build { schema_version, id, name, game_version, class, ascendancy, level_target /*90*/,
  tree:   { nodes:[hash], ascendancy_nodes:[hash], weapon_set_nodes:{1:[..],2:[..]}, jewels:[{socket, item}] },
  skills: [{ role: boss|clear|both|utility, gem:{id,level,quality}, supports:[{id,level}], weapon_set? }],
  gear:   { slot → ItemSpec },
  config: ConfigRef /* "standard:pinnacle" | "standard:map_t15" */,
  provenance:[CiteId], estimated_cost?: Cost /* reserved for goal 2 */ }

ItemSpec = Unique{ unique_id, rolls:{stat_id→num} /* actual rolled values; default {} */, core?: {reason, test} }
         | Rare{ base_id, mods:[{ stat_id, value, mod_id?, tier?, core_mod: bool }] }
```

## Evaluation (produced by the engine and advise, consumed by ops and report)

```text
Evaluation { build_id, snapshot, config, coverage: Coverage,
  problems: { problem_id → ProblemResult{ value, threshold?, pass?, kind: gate|objective, breakdown: Breakdown } },
  numbers:  { name → Number{ value, unit, breakdown } } }

Breakdown = Node{ label, formula, value, inputs:[Input{ name, value, cite?: CiteId }], children:[Node] }
Coverage  { ratio, unsupported:[{ stat_id, text, source_slot, matters: bool }], verdict: ok|cant_evaluate }
Evidence  { numbers:[{ value, display, cite_ids:[CiteId], path }] }   // attached to every ops result
```

## Traits

```text
trait Engine { fn evaluate(&self, b:&Build, s:&Snapshot, cfg:&Config) -> Evaluation; }
trait Ops    { status, query, import, evaluate, explain, suggest, compare, check }   // see agent-interface.md
```

## File formats

- **Expected values** (D → engine tests):
  `fixtures/answer-key/<pob-tag>/<build-id>.json`
  `{ build_id, pob_tag, config, numbers:{name→value}, overrides:[{name, value, reason, cite}] }`
- **Reference/eval build** (E): `ref/builds/<id>.toml`, `eval/builds/<id>.toml`
  `{ id, pob_code, game_version, source_url, collected, archetype, defence_style, core_uniques:[{id, reason}], roles?: {group → role} }`
- **Standard configs** (problems-and-bar): `config/standard.toml`, with
  `pinnacle` and `map_t15` enemy models and the allowed self-provided
  conditions.

## Fixtures (W0 creates them; streams extend their own)

- `fixtures/snapshot-mini/`: a few gems, mods, passives, one unique, one
  monster-stats row.
- `fixtures/builds/*.json`: 2–3 hand-made builds.
- `fixtures/answer-key/sample/*.json`.
- Small slices from **two game versions** (stream A adds real ones).
