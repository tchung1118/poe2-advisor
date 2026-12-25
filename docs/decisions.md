# Decisions

> Budget: 8 KB
> Read only when you're questioning a decision. Format: what, then why.
> Don't edit old entries. Add a new one that replaces it.

| ID | Date | Decision | Why |
|---|---|---|---|
| D1 | 2026-12-25 | Data-first engine; the LLM only explains | "No invented numbers"; LLM-first RAG invents numbers |
| D2 | 2026-12-25 | Goal 3 (build suggestion) is the MVP; goal 1 later | It can be measured and doesn't depend on notes arriving before data |
| D3 | 2026-12-25 | Our own calculator, not PoB at runtime | The user wants to own and understand the math, and not depend on PoB |
| D4 | 2026-12-25 | Rust, one Cargo workspace, one binary | Fast search; a type-checked rules engine; the agent writes the code |
| D5 | 2026-12-25 | PoB is run once by hand and its numbers frozen as fixtures; sourced overrides win | Measurable accuracy with no dependency, even in CI |
| D6 | 2026-12-25 | DoT and triggers in the MVP; minions and totems later | User requirement |
| D7 | 2026-12-25 | Builds framed as problems: gates first, then pinnacle DPS maximized; T15 clear is a gate | The user's framing; bossing matters most to them |
| D8 | 2026-12-25 | Thresholds = p25 of reference builds at the same gear and configs | The bar comes from known-good builds, not from us |
| D9 | 2026-12-25 | Gear: mid-tier rares + 1–2 core mods; ≤2 uniques; core uniques always kept | User rules ([gear-profile.md](gear-profile.md)) |
| D10 | 2026-12-25 | No Claude API and no LLM in the tool; the backrooms agent is the LLM via MCP and must pass `check` | The user has no API access; backrooms is the main interface |
| D11 | 2026-12-25 | Data sources: RePoE + GGG tree + wiki API; poe2db and trade never ingested | Licences and ToS ([research.md](research.md)) |
| D12 | 2026-12-25 | Contracts first (W0), then parallel streams against fixtures | Many agents, including other users' agents |
| D13 | 2026-12-25 | Docs split per component with size budgets; AGENTS.md is the entry point | Keep agents' context small |
| D14 | 2026-12-25 | Standard configs replace guides' own settings; reference gear trimmed in place | A conservative, comparable bar |
| D15 | 2026-12-25 | Item stats (`stat_id` + value) are the truth; mod tier only when unambiguous, else counted as top tier | Robust import; a conservative tier cap |
| D16 | 2026-12-25 | `Build.config` is a reference to a standard config (`standard:pinnacle` / `standard:map_t15`); evaluation results live in a separate `Evaluation`, not inside `Build` | It follows from D14 (one comparable set of conditions), and it keeps builds as pure inputs |
| D17 | 2026-12-25 | Build sets and backtest files are TOML, not YAML | Every Rust YAML crate is deprecated or stale; `toml` is maintained and already used for `config/standard.toml` |
| D18 | 2026-12-25 | tokio is allowed only where required: `rmcp` (mcp crate) and `reqwest::blocking` (sources); all other crates stay synchronous | Both depend on tokio (review of PR #1); replaces "no tokio" |
| D19 | 2026-12-25 | P5 is a gate at p25 *and* the objective: a build below p25 bossing DPS fails the bar | Review question on PR #1; matches the problem table |
| D20 | 2026-12-25 | `Snapshot.stat_translations` keeps RePoE's multi-stat entry shape; the Snapshot also carries class start nodes and the point budget | Review of PR #1: reverse matching and tree validation need them, and adding them later would break A and C |
