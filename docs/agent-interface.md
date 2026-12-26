# Agent interface (`crates/ops`, `crates/mcp`, `crates/cli`, `crates/report`, `.mcp.json`, `.claude/skills/`)

> How agents and people use the tool. The backrooms agent is **the only
> LLM**, and it must pass `check`.
> Owner: stream B · Depends on: [contracts.md](contracts.md) · Budget: 6 KB

## Operations (one core, two front ends)

| Op | Returns |
|---|---|
| `status` | Snapshots on disk, game version, freshness |
| `query` | Gems, mods, passives, uniques by id or name, with cite_ids |
| `import` | PoB code → Build + coverage + unmatched lines |
| `evaluate` | Build → problem table ([problems-and-bar.md](problems-and-bar.md)) with values, thresholds, pass/fail; the `config` argument overrides `Build.config` (same for `explain`) |
| `explain` | Build + number name → Breakdown tree |
| `suggest` | asc/skill → Build + evaluation + PoB code + report (`--time-budget`) |
| `compare` | Two builds, or one build on two snapshots (`snapshot_a`/`snapshot_b`) → Δ per problem |
| `check` | Markdown answer + evidence → pass, or the list of uncited numbers |
| `notes_parse` / `notes_validate` | Goal 1, later ([later/goal1-starters.md](later/goal1-starters.md)) |

Every result includes **`evidence`** (see [contracts.md](contracts.md)).

- **MCP server** (main): `poe2a mcp`, stdio, `rmcp`. The repo ships
  `.mcp.json`.
- **CLI:**
  - `--json` everywhere, with versioned schemas in `schemas/`;
  - never interactive; meaningful exit codes; progress on stderr;
  - without an agent you get the templated report, minus the prose "why".

## `check`: keeping agents honest

- Pulls every number out of the agent's Markdown and fails any number that
  doesn't match an evidence entry (with display rounding allowed).
- The agent must fix the claim or drop it, and say so.
- Golden tests cover correct, wrong, rounded and missing numbers.
- Templated reports always pass `check` against their own evidence; a test
  enforces this.
- **Agent run (manual, per milestone):** a backrooms session follows the
  skill on 2 or 3 pairs, and the transcript is noted in the PR. CI can't run
  an agent.

## Project skill (`.claude/skills/poe2-advisor/SKILL.md`)

Tells agents to:
1. run `scripts/bootstrap` first;
2. use the right op for each question;
3. **always run `check`**;
4. show failed problems and "can't evaluate yet" honestly;
5. never fill gaps from memory or general game knowledge.

## Backrooms workspace facts

- `scripts/bootstrap`: `mise trust && mise install` → `cargo build --release`
  → `poe2a snapshot fetch` if no snapshot exists.
  - The Rust toolchain is shared through `/cache/mise`.
  - **The first cargo build per workspace takes a few minutes.** Keep
    dependencies lean: tokio appears only through `rmcp` and `reqwest::blocking`
    ([stack-and-layout.md](stack-and-layout.md)).
- Data goes in `$POE2A_DATA` (default `~/.local/share/poe2a`), **not
  `/cache`**. Fetching takes about a minute per new workspace
  ([open-questions.md](open-questions.md) Q7).
- pathofexile.com returns 403, so notes come from the wiki or a pasted file.
- No secrets are needed for the MVP.

## Done when

**Skeleton (early):** a fresh backrooms session bootstraps, `query`s a gem,
writes an answer and passes `check` (using fixtures + a stub engine). The
remaining ops are wired up as their streams land.
