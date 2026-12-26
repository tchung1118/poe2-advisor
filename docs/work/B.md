---
id: B
status: open
depends_on: [W0]
---
# B Agent interface

**Goal:** the operations, MCP server, CLI, `check` and project skill that let
an agent use the tool honestly.

**Read** (nothing else):
[agent-interface.md](../agent-interface.md#operations-one-core-two-front-ends),
[agent-interface.md](../agent-interface.md#check-keeping-agents-honest),
[contracts.md](../contracts.md#evaluation-produced-by-the-engine-and-advise-consumed-by-ops-and-report).

**Owns:** `crates/ops/`, `crates/report/`, `crates/mcp/`, `crates/cli/`,
`.mcp.json`, `.claude/skills/poe2-advisor/SKILL.md`.

**Inputs/fixtures:** `fixtures/snapshot-mini/`, `fixtures/builds/`, and a
stub engine behind the `Engine` trait. Wire up each op as its stream lands;
don't depend on unmerged code.

**Done when** ([agent-interface.md](../agent-interface.md#done-when)):
**Skeleton (early):** a fresh backrooms session bootstraps, `query`s a gem,
writes an answer and passes `check` (using fixtures + a stub engine). The
remaining ops are wired up as their streams land.

**Don't touch:** `crates/types` (contract PR), `crates/engine`,
`crates/advise`, `crates/build`.
