# W0 Foundation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the foundation every parallel stream builds on: the Cargo
workspace with stub crates, the shared contracts (`crates/types`) with
generated JSON schemas, fixtures, CI (including the doc checks), the
bootstrap script, CONTRIBUTING.md, and one brief per work item.

**Architecture:** This step is contracts first. `crates/types` holds every
type that crosses a stream boundary, as plain serde structs and two traits.
Everything else is an empty stub crate owned by a later stream. Fixtures are
synthetic and labeled as such, so no stream ever mistakes them for game data.

**Tech Stack:**
- Rust 1.101 (edition 2024) via mise; 1.101.0 is the latest stable, released 2026-12-24;
- `serde`, `serde_json`, `toml`, `schemars` 1.x, `thiserror` 2;
- POSIX `sh` scripts (there's no Python in workspaces);
- GitHub Actions with `jdx/mise-action@v5` and `actions/checkout@v7`.

**Spec:** [docs/superpowers/specs/2026-12-25-poe2-advisor-design.md](../specs/2026-12-25-poe2-advisor-design.md).
For W0, read [docs/contracts.md](../../contracts.md),
[docs/work-plan.md](../../work-plan.md),
[docs/stack-and-layout.md](../../stack-and-layout.md) and
[AGENTS.md](../../../AGENTS.md).

## Global Constraints

- `mise.toml`: `rust = "1.101"`. Workspace `edition = "2024"`,
  `rust-version = "1.101"`, `resolver = "3"`.
- **Allowed dependencies in W0:** `serde` (derive), `serde_json`, `toml`,
  `schemars`, `thiserror`. `serde_json` is pinned with the `float_roundtrip`
  feature. No tokio in W0 (it arrives with `rmcp` in stream B; decisions D18),
  no network crates, no LLM or API clients.
- **Every contract type** derives
  `Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq` and uses
  `#[serde(deny_unknown_fields)]`.
  - Maps are `BTreeMap`, never `HashMap`, so output is deterministic.
- **Top-level file types** (`Snapshot`, `Build`, `Evaluation`,
  `ExpectedValues`, `RefBuild`) carry `schema_version: u32`. The current
  value is `types::SCHEMA_VERSION = 1`.
- **Tests never touch the network or PoB.** Fixture numbers are synthetic and
  every fixture `Source` has `kind = fixture`.
- **Doc budgets:**
  - `AGENTS.md` ≤ 5 KB, `README.md` ≤ 4 KB, `docs/overview.md` ≤ 5 KB;
  - `docs/work/*.md` ≤ 3 KB;
  - other docs: their `Budget: N KB` header, up to 12 KB.
  - 1 KB = 1024 bytes, measured in bytes.
- Commit messages end with
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. **A file with a newer or missing `schema_version`** must fail with an error
   that names the found and supported versions. It must not
   half-deserialize. (Task 3)
2. **Cite components containing `:`, `#`, `@`, `%` or non-ASCII**, such as
   `Zalatl's Ire` or `Ü`, must give distinct, deterministic ids that survive
   a round trip. (Task 2)
3. **RePoE-style floats** (`9.15999984741211`) and `u32` passive hashes must
   round-trip exactly, and serializing twice must give identical bytes.
   (Task 4)
4. **`scripts/bootstrap` run twice, or run before stream A exists,** must exit
   0 and print a skip message, not fail. (Task 1, CI job)
5. **Docs with multi-byte characters, a missing `Budget:` header, or a brief
   with no `status:`** must make `scripts/check-docs` fail and name the file.
   (Task 10)

## PR stack (bottom first; user rule: small stacked PRs)

| Layer | Branch | Contents |
|---|---|---|
| 1 | `docs/design` | Design docs + this plan (already committed) |
| 2 | `w0/skeleton` | Task 1 |
| 3 | `w0/contracts-core` | Tasks 2–5 |
| 4 | `w0/contracts-eval` | Tasks 6–8 |
| 5 | `w0/fixtures` | Task 9 |
| 6 | `w0/docs-and-briefs` | Tasks 10–11 |

---

### Task 1: Workspace skeleton, mise, bootstrap, CI

**Files:**
- Create: `mise.toml`, `Cargo.toml`, `.gitignore` (`target/`, `vendor/`).
- Create stub crates, each with `Cargo.toml` + `src/lib.rs` containing only
  `//! <one-line purpose>; owner: <stream>`:
  `crates/{types,sources,snapshot,engine,build,advise,ops,report,mcp}`.
- Create: `crates/cli/Cargo.toml` (package `cli`, `[[bin]] name = "poe2a"`),
  `crates/cli/src/main.rs`, `crates/cli/tests/version.rs`.
- Create: `scripts/bootstrap` (executable), `.github/workflows/ci.yml`.

**Interfaces:**
- Produces: binary `poe2a`. In W0 it only does `poe2a --version` → stdout
  `poe2a 0.1.0\n`, exit 0. Anything else → usage on stderr, exit 2. Stream
  B replaces `main.rs` later.
- Produces: `[workspace.dependencies]` with the W0 crates pinned: `serde = { version = "1", features = ["derive"] }`, `serde_json = { version = "1", features = ["float_roundtrip"] }`, `toml = "1"`, `schemars = "1.2"`, `thiserror = "2"`.

- [ ] **Step 1: Write the failing test** `crates/cli/tests/version.rs`:
  - `version_flag_prints_version`: running `env!("CARGO_BIN_EXE_poe2a")`
    with `--version` → stdout == `"poe2a 0.1.0\n"`, success.
  - `unknown_args_exit_2`: no args → exit code 2, and stderr contains
    `usage: poe2a`.
- [ ] **Step 2:** `cargo test -p cli`. Expected: fails (no crate yet, or no
  binary).
- [ ] **Step 3: Implement** the workspace files and `main.rs` with
  `std::env::args` only. No clap yet; that's stream B's.
- [ ] **Step 4:** `cargo test -p cli && cargo clippy --workspace -- -D warnings && cargo fmt --check`. Expected: all pass.
- [ ] **Step 5: Write `scripts/bootstrap`.** POSIX `sh`, `set -eu`, and `cd`
  to the repo root via `dirname "$0"`. It runs:
  1. `mise trust --yes && mise install`
  2. `cargo build --release`
  3. Data dir `"${POE2A_DATA:-$HOME/.local/share/poe2a}"`, created with
     `mkdir -p`.
  4. If `"$DATA/snapshots/"*.json.zst` exists (where `$DATA` is the data dir
     from step 3, never the repo root), print
     `bootstrap: snapshot present, skipping fetch`.
  5. Otherwise, if `target/release/poe2a snapshot --help` exits 0, run
     `target/release/poe2a snapshot fetch`.
  6. Otherwise print
     `bootstrap: snapshot fetch not available yet (stream A), skipping`.
  7. Exit 0.
- [ ] **Step 6:** Run `scripts/bootstrap` twice. Expected: both runs exit 0,
  and both print the "not available yet" line.
- [ ] **Step 7: Write `.github/workflows/ci.yml`.** It runs on `push` and
  `pull_request`. Job `test` (ubuntu-latest):
  1. `actions/checkout@v7`
  2. `jdx/mise-action@v5`
  3. `cargo fmt --check`
  4. `cargo clippy --workspace --all-targets -- -D warnings`
  5. `cargo test --workspace`
  6. `scripts/bootstrap`, run twice (Review Focus 4)
- [ ] **Step 8: Commit** with `feat(w0): workspace skeleton, bootstrap, CI`.

### Task 2: Provenance: `Source`, `SourceKind`, `CiteId`

**Files:** Create `crates/types/src/provenance.rs`, and wire it up in
`crates/types/src/lib.rs`. The tests go in the same file (`#[cfg(test)]`).

**Interfaces:**
- Produces:
  - `enum SourceKind { Repoe, GggTree, Wiki, Notes, Economy, Ladder, Ingame, AnswerKey, Fixture }`,
    serialized snake_case (`"ggg_tree"`, `"answer_key"`).
  - `struct Source { kind: SourceKind, repo_or_url: String, r#ref: String /* serde name "ref" */, path: String, key: String, fetched_at: Option<String> }`.
  - `struct CiteId(String)`, which serializes as a plain string:
    - `CiteId::from_source(&Source) -> CiteId`;
    - `CiteId::as_str(&self) -> &str`;
    - `impl Display`.
- **Format:** `{kind}@{ref}:{path}#{key}`. In each of `ref`, `path` and `key`,
  escape `%`→`%25`, `@`→`%40`, `:`→`%3A`, `#`→`%23`, in that order (`%`
  first). Nothing else is escaped; UTF-8 is kept as-is.

- [ ] **Step 1: Write failing tests:**
  - `cite_format`: kind Repoe, ref `abc123`, path `mods.json`, key
    `FireResist1` → `"repoe@abc123:mods.json#FireResist1"`.
  - `cite_escapes_separators`: key `a:b#c@d%e` → `…#a%3Ab%23c%40d%25e`.
  - `cite_keeps_unicode`: key `Zalatl's Ire Ü` → it appears verbatim after
    `#`.
  - `cite_distinct_for_distinct_keys`: keys `a#b` and `a%23b` → different
    CiteIds.
  - `source_kind_snake_case`: `serde_json::to_string(&SourceKind::GggTree)` →
    `"\"ggg_tree\""`.
  - `source_roundtrip`: serialize, then deserialize → equal. The JSON field
    is named `ref`.
- [ ] **Step 2:** `cargo test -p types provenance`. Expected: FAIL (not
  defined).
- [ ] **Step 3: Implement** as specified.
- [ ] **Step 4:** `cargo test -p types provenance`. Expected: PASS.
- [ ] **Step 5: Commit** with `feat(types): Source and CiteId`.

### Task 3: Versioned loading and canonical output

**Files:** Create `crates/types/src/version.rs`; test in the same file.

**Interfaces:**
- Produces:
  - `pub const SCHEMA_VERSION: u32 = 1;`
  - `trait Versioned { fn schema_version(&self) -> u32; }`
  - `enum LoadError { Parse(String), MissingSchemaVersion, UnsupportedSchemaVersion { found: u32, supported: u32 } }`
    (thiserror). The display for Unsupported reads:
    `unsupported schema_version {found} (this build supports {supported})`.
  - `fn load_json<T: DeserializeOwned + Versioned>(bytes: &[u8]) -> Result<T, LoadError>`
  - `fn load_toml<T: DeserializeOwned + Versioned>(text: &str) -> Result<T, LoadError>`
  - `fn to_canonical_json<T: Serialize>(v: &T) -> String`: pretty-printed,
    with a trailing `\n`.
- **Approach:** parse to `serde_json::Value` (or `toml::Value`) first, then
  read `schema_version`.
  - Missing → `MissingSchemaVersion`.
  - Not equal to `SCHEMA_VERSION` → `Unsupported`.
  - Only then deserialize `T`.
- Tests use a private `struct Probe { schema_version: u32, x: f64 }`.

- [ ] **Step 1: Write failing tests:**
  - `loads_current_version`.
  - `rejects_future_version`: `{"schema_version":999,"x":1}` →
    `Unsupported{found:999,supported:1}`, and the message contains `999` and
    `1`.
  - `rejects_missing_version` → `MissingSchemaVersion`.
  - `rejects_unknown_field` → `Parse(_)`.
  - `toml_same_rules`: the same three cases via `load_toml`.
  - `canonical_is_stable`: two calls give identical strings, ending in `\n`.
- [ ] **Step 2:** `cargo test -p types version`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** `cargo test -p types version`. Expected: PASS.
- [ ] **Step 5: Commit** with `feat(types): versioned loading`.

### Task 4: `Snapshot` types

**Files:** Create `crates/types/src/snapshot.rs`; test in the same file.

**Interfaces** (all fields `pub`; `Stats = BTreeMap<String, f64>`):
- `Snapshot { schema_version, game_version: String, built_from: Vec<Source>, gems: BTreeMap<String,Gem>, skills: BTreeMap<String,SkillData>, mods: BTreeMap<String,Mod>, passives: BTreeMap<u32,Passive>, uniques: BTreeMap<String,Unique>, bases: BTreeMap<String,Base>, classes: BTreeMap<String,Class>, point_budget: PointBudget, stat_translations: Vec<StatTranslation>, monsters: BTreeMap<u32,MonsterStats> }` + `impl Versioned`.
- `Gem { id, name, tags: Vec<String>, kind: GemKind /* active|support|meta */, levels: Vec<GemLevel>, cite: CiteId }`
- `GemLevel { level: u32, stats: Stats, cost: Stats }`
- `SkillData { id, types: Vec<String>, cast_time_ms: Option<u32>, levels: Vec<SkillLevel>, cite }`
- `SkillLevel { level: u32, stats: Stats }`
- `Mod { id, group, domain, gen: ModGen /* prefix|suffix|implicit|unique|other */, tier: Option<u32>, ilvl: u32, stats: Vec<ModStat>, cite }`
- `ModStat { stat_id, min: f64, max: f64 }`
- `Passive { hash: u32, name, kind: PassiveKind /* normal|notable|keystone|jewel_socket|ascendancy_start|attribute */, stats: Stats, edges: Vec<u32>, ascendancy: Option<String>, cite }`
- `Unique { id, name, base, stats: Stats, drop: DropInfo, cite }`
- `DropInfo { monsters: Vec<String>, areas: Vec<String>, restricted: bool }`
- `Base { id, class, implicit_stats: Stats, requirements: Requirements, cite }`
- `Requirements { level: u32, str: u32, dex: u32, int: u32 }`
- `Class { id, name, start_node: u32, ascendancies: Vec<String>, cite }`
- `PointBudget { level: u32, passive_points: u32, ascendancy_points: u32, weapon_set_points: u32, cite }`
- `StatTranslation { ids: Vec<String>, hidden: bool, source_file: String, lines: Vec<TranslationLine> }`:
  RePoE's entry shape, English only (decisions D20).
- `TranslationLine { conditions: Vec<StatCondition>, formats: Vec<StatFormat>, index_handlers: Vec<Vec<String>>, text: String, reminder_text: Option<String>, is_markup: bool }`.
  `conditions`, `formats` and `index_handlers` each have one element per id,
  in `ids` order.
- `StatCondition { min: Option<f64>, max: Option<f64>, negated: bool }`
- `StatFormat`: serialized exactly as `"#"`, `"+#"`, `"ignore"`.
- `MonsterStats { life: f64, armour: f64, evasion: f64, accuracy: f64, physical_damage: f64 }`
  (these are the field names in RePoE `default_monster_stats.json`).

- [ ] **Step 1: Write failing tests** with a small inline JSON snapshot
  (one item per map):
  - `snapshot_roundtrip`: load_json, then to_canonical_json, then load_json →
    equal.
  - `float_exact`: monster `physical_damage: 9.15999984741211` survives the
    round trip exactly (`==`).
  - `passive_hash_keys`: the key `"4294967295"` (u32::MAX) loads.
  - `multi_stat_translation`: an entry with `ids` of length 2, one line with
    2 conditions, formats `["#","ignore"]` and `index_handlers`
    `[["divide_by_one_hundred"],[]]` round-trips equal. `"+#"` deserializes
    to `StatFormat::PlusHash`.
  - `deterministic_bytes`: serializing twice gives identical bytes, and map
    keys come out in sorted order.
- [ ] **Step 2:** `cargo test -p types snapshot`. Expected: FAIL.
- [ ] **Step 3: Implement** the types.
- [ ] **Step 4:** `cargo test -p types snapshot`. Expected: PASS.
- [ ] **Step 5: Commit** with `feat(types): Snapshot`.

### Task 5: `Build` types

**Files:** Create `crates/types/src/build.rs`; test in the same file.

**Interfaces:**
- `Build { schema_version, id, name, game_version, class, ascendancy, level_target: u32, tree: Tree, skills: Vec<SkillGroup>, gear: BTreeMap<String /*PoB2 slot name*/, ItemSpec>, config: ConfigRef, provenance: Vec<CiteId>, estimated_cost: Option<Cost> }` + `impl Versioned`.
- `Tree { nodes: Vec<u32>, ascendancy_nodes: Vec<u32>, weapon_set_nodes: BTreeMap<u8, Vec<u32>>, jewels: Vec<JewelSlot> }`
- `JewelSlot { socket: u32, item: ItemSpec }`
- `SkillGroup { role: SkillRole /* boss|clear|both|utility */, gem: GemRef, supports: Vec<SupportRef>, weapon_set: Option<u8> }`
- `GemRef { id, level: u32, quality: u32 }`; `SupportRef { id, level: u32 }`
- `ItemSpec`, internally tagged `#[serde(tag = "rarity", rename_all = "snake_case")]`:
  - `Unique { unique_id: String, core: Option<CoreReason> }`
  - `Rare { base_id: String, mods: Vec<ItemMod> }`
- `CoreReason { reason: String, test: CoreTest /* grants_mechanism|removal_breaks|curated */ }`
- `ItemMod { stat_id, value: f64, mod_id: Option<String>, tier: Option<u32>, core_mod: bool }`
- `ConfigRef { StandardPinnacle, StandardMapT15 }`, serialized exactly as
  `"standard:pinnacle"` / `"standard:map_t15"`.
- `Cost { divines: Option<f64> }`: reserved for goal 2; nothing reads it.

- [ ] **Step 1: Write failing tests:**
  - `config_ref_strings`: both strings round-trip exactly.
    `"standard:uber"` → a deserialize error.
  - `item_spec_tagged`: `{"rarity":"unique","unique_id":"x","core":null}` →
    `ItemSpec::Unique`.
  - `build_roundtrip`: a Build with one Rare (one `core_mod: true`) and one
    core Unique round-trips equal.
  - `skill_role_snake_case`.
- [ ] **Step 2:** `cargo test -p types build`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** `cargo test -p types build`. Expected: PASS.
- [ ] **Step 5: Commit** with `feat(types): Build`.

### Task 6: `Evaluation`, `Evidence`, `Config` and file formats

**Files:** Create `crates/types/src/eval.rs`, `crates/types/src/config.rs`,
`crates/types/src/formats.rs`; tests in each file.

**Interfaces:**
- **eval.rs:**
  - `ProblemId { RunsAtAll, Resistances, MaxHit, Pool, BossDps, ClearT15, Recovery, Ailments }`,
    serialized `"P1"`…`"P8"`, in that order.
  - `Evaluation { schema_version, build_id, snapshot: String /*game_version*/, config: ConfigRef, coverage: Coverage, problems: BTreeMap<ProblemId, ProblemResult>, numbers: BTreeMap<String, Number> }` + `Versioned`.
  - `ProblemResult { value: f64, threshold: Option<f64>, pass: Option<bool>, kind: ProblemKind /* gate|objective */, breakdown: Breakdown }`
  - `Number { value: f64, unit: String, breakdown: Breakdown }`
  - `Breakdown { label, formula: String, value: f64, inputs: Vec<Input>, children: Vec<Breakdown> }`
  - `Input { name, value: f64, cite: Option<CiteId> }`
  - `Coverage { ratio: f64, unsupported: Vec<Unsupported>, verdict: Verdict /* ok|cant_evaluate */ }`
  - `Unsupported { stat_id, text: String, source_slot: String, matters: bool }`
  - `Evidence { numbers: Vec<EvidenceNumber> }`
  - `EvidenceNumber { value: f64, display: String, cite_ids: Vec<CiteId>, path: String }`
- **config.rs:**
  - `Config { id: ConfigRef, level: u32, enemy: EnemyModel, allowed_conditions: Vec<String> }`
  - `EnemyModel { name: String, monster_level: u32, is_boss: BossKind /* none|boss|pinnacle */, params: BTreeMap<String, f64>, cites: Vec<CiteId> }`
- **formats.rs:**
  - `ExpectedValues { schema_version, build_id, pob_tag: String, config: ConfigRef, numbers: BTreeMap<String,f64>, overrides: Vec<Override> }` + `Versioned`
  - `Override { name, value: f64, reason: String, cite: CiteId }`
  - `RefBuild { schema_version, id, pob_code: String, game_version, source_url: String, collected: String /*YYYY-MM-DD*/, archetype: Archetype /* hit_attack|hit_spell|dot|trigger */, defence_style: DefenceStyle /* life_armour|es_evasion|hybrid|other */, core_uniques: Vec<CoreUniqueMark>, roles: Option<BTreeMap<String, SkillRole>> }` + `Versioned`
  - `CoreUniqueMark { id, reason }`
  - `fn ExpectedValues::effective(&self, name: &str) -> Option<f64>`: returns
    the override value if one exists for `name`, otherwise the number.

- [ ] **Step 1: Write failing tests:**
  - `problem_id_codes`: BossDps → `"P5"`, ClearT15 → `"P6"`.
  - `breakdown_nested_roundtrip`: depth 3, with cites.
  - `ref_build_toml`: an inline TOML (with `roles` absent) loads via
    `load_toml`.
  - `override_wins`: numbers `{bossing_dps: 100}`, override 90 →
    `effective("bossing_dps") == Some(90.0)`. A missing name gives `None`.
  - `config_roundtrip`.
- [ ] **Step 2:** `cargo test -p types`. Expected: the new tests FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** `cargo test -p types`. Expected: PASS.
- [ ] **Step 5: Commit** with `feat(types): Evaluation, Evidence, Config, file formats`.

### Task 7: `Engine` and `Ops` traits

**Files:** Create `crates/types/src/traits.rs` (with tests) and
`crates/types/src/ops_types.rs`.

**Interfaces:**
- `trait Engine: Send + Sync { fn evaluate(&self, build: &Build, snapshot: &Snapshot, config: &Config) -> Evaluation; }`
- `struct WithEvidence<T> { result: T, evidence: Evidence }`
- `type OpResult<T> = Result<WithEvidence<T>, OpError>`
- `enum OpError { NotFound(String), Invalid(String), CantEvaluate(Coverage), Unavailable(String) }`
  (thiserror, serde).
- `trait Ops`, all `&self`:
  - `status() -> OpResult<Status>`
  - `query(&Query) -> OpResult<QueryResult>`
  - `import(pob_code: &str) -> OpResult<Imported>`
  - `evaluate(&Build, ConfigRef) -> OpResult<Evaluation>`
  - `explain(&Build, ConfigRef, number: &str) -> OpResult<Breakdown>`
  - `suggest(&SuggestRequest) -> OpResult<Suggestion>`
  - `compare(&CompareRequest) -> OpResult<Comparison>`
  - `check(answer_md: &str, evidence: &Evidence) -> OpResult<CheckResult>`
- **ops_types.rs**, the minimal fields stream B may extend additively:
  - `Status { snapshots: Vec<String>, current: Option<String>, synthetic: bool }`
  - `Query { kind: QueryKind /* gem|mod|passive|unique|base */, text: String }`
  - `QueryResult { items: Vec<serde_json::Value> }`
  - `Imported { build: Build, coverage: Coverage, unmatched: Vec<String> }`
  - `SuggestRequest { ascendancy: Option<String>, skill: Option<String>, time_budget_s: u32 /*default 60*/ }`
  - `Suggestion { build: Build, evaluation: Evaluation, pob_code: String, report_md: String }`
  - `CompareRequest { a: Build, b: Option<Build>, snapshot_a: Option<String>, snapshot_b: Option<String>, config: ConfigRef }`:
    with `b = None`, it compares build `a` on `snapshot_a` against `a` on
    `snapshot_b` (game versions; `None` means current).
  - `Comparison { deltas: BTreeMap<ProblemId, f64> }`
  - `CheckResult { pass: bool, uncited: Vec<String> }`

- [ ] **Step 1: Write failing tests:**
  - `engine_is_object_safe`: `let _: Option<&dyn Engine> = None;` compiles.
  - `ops_is_object_safe`: the same for `dyn Ops`.
  - `suggest_request_default_budget`: `{}` → `time_budget_s == 60`,
    `ascendancy == None`.
  - `op_error_roundtrip`.
- [ ] **Step 2:** `cargo test -p types traits`. Expected: FAIL.
- [ ] **Step 3: Implement.** `SuggestRequest` uses
  `#[serde(default)]` with a `Default` impl that sets 60.
- [ ] **Step 4:** `cargo test -p types traits`. Expected: PASS.
- [ ] **Step 5: Commit** with `feat(types): Engine and Ops traits`.

### Task 8: JSON schema generation and freshness check

**Files:** Create `crates/types/src/schemas.rs`,
`crates/types/src/bin/gen-schemas.rs`, `crates/types/tests/schemas.rs`,
`schemas/*.schema.json` (generated).

**Interfaces:**
- `pub fn all_schemas() -> Vec<(&'static str, String)>`: (file name,
  canonical JSON) for `Snapshot`, `Build`, `Evaluation`, `Evidence`,
  `ExpectedValues`, `RefBuild`, `SuggestRequest`, `Suggestion`,
  `CheckResult`. Each is built with `schemars::schema_for!` and
  `to_canonical_json`.
  - File names are `<TypeName>.schema.json`.
- The `gen-schemas` binary writes them to `<workspace>/schemas/`.

- [ ] **Step 1: Write the failing test** `schemas_are_fresh`: for each entry
  in `all_schemas()`, the file in `schemas/` exists and its bytes are equal.
  The failure message reads:
  `schemas/ out of date: run cargo run -p types --bin gen-schemas`.
- [ ] **Step 2:** `cargo test -p types --test schemas`. Expected: FAIL (no
  files).
- [ ] **Step 3: Implement**, then run `cargo run -p types --bin gen-schemas`.
- [ ] **Step 4:** `cargo test -p types --test schemas`. Expected: PASS. Run it
  twice to make sure the output is stable.
- [ ] **Step 5: Commit** with `feat(types): generated JSON schemas`.

### Task 9: Synthetic fixtures

**Files:**
- Create: `fixtures/README.md`. It says the data is **synthetic**: never real
  game numbers, never to be shown to users.
- Create: `fixtures/snapshot-mini/1.0.0.json` and `fixtures/snapshot-mini/1.0.1.json`.
- Create: `fixtures/builds/{hit-spell-mini,dot-mini,trigger-mini}.json`.
- Create: `fixtures/answer-key/sample/hit-spell-mini.json`, `fixtures/ref-sample.toml`.
- Test: `crates/types/tests/fixtures.rs`.

**Interfaces:**
- Consumes: every type from Tasks 2–7.
- Produces fixture contents later streams rely on:
  - each snapshot has 3 gems (`fx_spell`, `fx_support`, `fx_meta`), 4 mods
    (one per `ModGen` prefix/suffix/implicit/unique), 6 passives (one
    keystone, one notable, edges forming a connected path from
    `ascendancy_start`), 1 unique (`fx_unique`, `drop.restricted = true`),
    1 base, 1 class (`fx_class`, whose `start_node` is the
    `ascendancy_start` passive), a `point_budget` at level 90,
    2 `stat_translations` entries (one covering 2 ids), and monster levels
    82 and 83;
  - **`1.0.1` differs from `1.0.0` in exactly one data value** (apart from
    `game_version` and `built_from`, which name the version):
    `gems.fx_spell.levels[0].stats["fx_base_damage"]` goes 100 → 125.

- [ ] **Step 1: Write failing tests:**
  - `fixtures_load`: every fixture loads with its type (`load_json` /
    `load_toml`).
  - `fixtures_are_synthetic`: every `Source` in `built_from` has
    `kind == Fixture`, and every `cite` starts with `"fixture@"`.
  - `builds_resolve`: every gem, support, passive, unique and base id in
    each build exists in snapshot `1.0.1`.
  - `versions_differ_by_one_value`: compare canonical-JSON leaf values of
    the data maps only (`gems`, `skills`, `mods`, `passives`, `uniques`,
    `bases`, `classes`, `point_budget`, `stat_translations`, `monsters`).
    There is exactly one difference, at the path above. `game_version`
    differs as expected, and `built_from` may differ.
- [ ] **Step 2:** `cargo test -p types --test fixtures`. Expected: FAIL (no
  files).
- [ ] **Step 3: Write** the fixture files.
- [ ] **Step 4:** `cargo test -p types --test fixtures`. Expected: PASS.
- [ ] **Step 5: Commit** with `test(fixtures): synthetic mini snapshot, builds, answer key`.

### Task 10: `scripts/check-docs` (budgets, links, brief front matter)

**Files:**
- Create: `scripts/check-docs` (POSIX `sh` + `awk`).
- Create: `scripts/tests/check-docs.test.sh`.
- Create: `scripts/tests/docs-fixtures/{good,bad-budget,bad-noheader,bad-link,bad-brief}/…`.
- Modify: `docs/decisions.md` (add `> Budget: 8 KB` to its header),
  `docs/open-questions.md` (add `> Budget: 4 KB`).
- Modify: `.github/workflows/ci.yml` (add `scripts/tests/check-docs.test.sh`
  and `scripts/check-docs .` to the `test` job).

**Interfaces:**
- `scripts/check-docs <root>`: exits 0 if all checks pass. Otherwise exits 1
  and prints one line per problem: `<path>: <problem>`.
- **Budgets** (bytes, `wc -c`):
  - fixed: `AGENTS.md` 5120, `README.md` 4096, `docs/overview.md` 5120,
    `docs/work/*.md` 3072;
  - other `docs/*.md` and `docs/later/*.md` must have `Budget: <N> KB` in
    their first 10 lines, N ≤ 12, and size ≤ N×1024.
  - Skipped: `docs/superpowers/**`, `docs/math/**`.
- **Links:** every relative `](path)` or `](path#anchor)` in the checked
  files must point to an existing file. Anchors aren't checked.
- **Briefs:** each `docs/work/*.md` except `README.md` starts with `---`
  front matter containing `id:`, `depends_on:` and `status:`. The status
  matches `open|claimed:.+|review|done`.

- [ ] **Step 1: Write the failing test script.** It runs check-docs on each
  fixture dir and asserts:
  - `good` → exit 0;
  - `bad-budget` (a 6 KB `AGENTS.md` that includes multi-byte `é`
    characters) → exit 1, and the output contains `AGENTS.md: over budget`;
  - `bad-noheader` → `docs/x.md: no Budget header`;
  - `bad-link` → `docs/x.md: broken link missing.md`;
  - `bad-brief` (no `status:`) → `docs/work/A.md: front matter missing status`.
- [ ] **Step 2:** `sh scripts/tests/check-docs.test.sh`. Expected: FAIL (no
  script).
- [ ] **Step 3: Implement** `scripts/check-docs`, and add the two Budget
  headers.
- [ ] **Step 4:** `sh scripts/tests/check-docs.test.sh && scripts/check-docs .`.
  Expected: PASS, and the real repo is clean.
- [ ] **Step 5: Commit** with `ci: doc budget, link and brief checks`.

### Task 11: CONTRIBUTING.md and the work-item briefs

**Files:**
- Create: `CONTRIBUTING.md` (≤ 4 KB, with a `Budget: 4 KB` header line).
- Create: `docs/work/README.md`: the index, as a table of
  id | title | depends_on | status.
- Create one brief each for `A, B, C, D, E, F1, F2, F3, F4, F5, G, H0, H, J1`
  in `docs/work/<id>.md`.

**Interfaces:**
- **CONTRIBUTING.md covers:**
  - one stream per PR stack, based on `main`;
  - contract-change PRs (only `crates/types` + `schemas/`;
    additive vs breaking);
  - path ownership;
  - `#[ignore]` integration tests until their inputs merge;
  - the repo's review loop before opening a PR;
  - claiming (the `status:` PR, or an issue);
  - link to AGENTS.md; it doesn't repeat it.
- **Every brief** uses the template in
  [docs/work-plan.md](../../work-plan.md#briefs-docsworkidmd--3-kb-each):
  - front matter `id`, `status: open`, `depends_on`;
  - sections Goal · **Read** (1–3 doc links with anchors, and "nothing
    else") · **Owns** (paths, copied from
    [stack-and-layout.md](../../stack-and-layout.md)) · Inputs/fixtures ·
    **Done when** (copied from the owning component doc's Done-when) · Don't
    touch.
- **depends_on, as in the work-plan graph:**
  - A, B, C, D, E, F1, H0, J1: `[W0]`
  - F2, F3: `[W0, F1]` (2% checks also need `C, D, E`; note that in the
    brief)
  - F4, F5: `[F3]`
  - G: `[F2, F3, F4, F5, C, D, E]` (the brief notes G can start developing
    once F2, F3 and E merge)
  - H: `[G, F4, F5, H0, C]`

- [ ] **Step 1: Write the failing check.** Add to
  `scripts/tests/check-docs.test.sh` a `briefs_complete` assertion: for each
  id listed above, `docs/work/<id>.md` exists, and its `depends_on:` line
  matches the list above exactly.
- [ ] **Step 2:** `sh scripts/tests/check-docs.test.sh`. Expected: FAIL
  (briefs missing).
- [ ] **Step 3: Write** CONTRIBUTING.md, the index and the 14 briefs.
- [ ] **Step 4:** `sh scripts/tests/check-docs.test.sh && scripts/check-docs .`.
  Expected: PASS, with every brief ≤ 3 KB.
- [ ] **Step 5: Commit** with `docs(w0): CONTRIBUTING and work-item briefs`.

---

## After W0

When layer 6 merges, wave 1 can start. Agents claim briefs per
[docs/work-plan.md](../../work-plan.md#claiming). Each stream writes its own
plan from its brief, using the same writing-plans skill, and keeps it in
`docs/superpowers/plans/`.
