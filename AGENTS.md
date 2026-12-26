# AGENTS.md

You are working on **poe2-advisor**, a deterministic Rust tool that suggests
Path of Exile 2 builds that work in the endgame, using real game data. Our
own engine computes every number, and every number cites its source. There
is no LLM inside the tool. The agent using it (you, or a backrooms session)
explains the results.

## Read only what you need

1. This file (always).
2. [docs/overview.md](docs/overview.md): a one-page map of the system (read
   once).
3. **Your work item's brief** in `docs/work/<id>.md`. It lists the 1–3
   component docs you need. Don't read the others unless the brief says so.

| Doc | Read it if you work on… |
|---|---|
| [docs/contracts.md](docs/contracts.md) | anything (the part for your types) |
| [docs/data-sources.md](docs/data-sources.md) | ingest, snapshots, versions |
| [docs/engine.md](docs/engine.md) | the calculator, mechanics, `explain` |
| [docs/problems-and-bar.md](docs/problems-and-bar.md) | evaluation, thresholds, configs |
| [docs/gear-profile.md](docs/gear-profile.md) | gear limits, core mods/uniques |
| [docs/suggest.md](docs/suggest.md) | the optimizer, `suggest` |
| [docs/pob-codes.md](docs/pob-codes.md) | PoB import/export |
| [docs/answer-key.md](docs/answer-key.md) | frozen PoB expected values |
| [docs/curation.md](docs/curation.md) | reference and eval builds |
| [docs/agent-interface.md](docs/agent-interface.md) | ops, MCP, CLI, `check`, the skill |
| [docs/stack-and-layout.md](docs/stack-and-layout.md) | finding a path or its owner |
| [docs/work-plan.md](docs/work-plan.md) | picking or ordering work |
| [docs/decisions.md](docs/decisions.md) | only when questioning a decision |
| [docs/risks.md](docs/risks.md) | reviewing or planning only |
| [docs/open-questions.md](docs/open-questions.md) | only when blocked on one |
| [docs/research.md](docs/research.md) | only when you need source facts or quirks |
| [docs/later/goal1-starters.md](docs/later/goal1-starters.md) | post-MVP goal 1 only |

## Hard rules

- **No source, no number.** Every number in output comes from a snapshot row
  or an engine calculation over such rows, and carries a `cite_id`. If you're
  unsure, report "can't evaluate yet"; never guess. Never fill gaps from your
  own game knowledge.
- **Don't scrape against site rules.** Use only documented APIs, open repos
  and the wiki API at 1 request/second or slower. Don't get around Cloudflare,
  and don't use unofficial endpoints. poe2db.tw and the trade site are never
  ingested.
- **Build against fixtures, not branches.** Test against `fixtures/`, never
  against another stream's unmerged code.
- **Stay in your paths.** Your brief lists what you own. Changing another
  stream's paths needs their go-ahead in the PR.
- **Contract changes are their own PR**, touching only `crates/types` and
  `schemas/`, with a note on who is affected.
- **Keep docs small.** Each doc has a size budget, checked by CI
  ([work-plan.md](docs/work-plan.md#doc-size-budgets-ci-checked)). Link to
  other docs instead of copying from them. If you learn something durable,
  put it in the relevant component doc or in `decisions.md`, never only in
  chat or your memory.

## Setup and checks

```sh
scripts/bootstrap        # mise install, cargo build --release, snapshot fetch if missing
cargo test               # unit + fixture tests (no network, no PoB)
cargo fmt --check && cargo clippy -- -D warnings
```

- Data lives in `$POE2A_DATA` (default `~/.local/share/poe2a`), never in
  `/cache`.
- PoB is never needed to build or test.

## Claiming work

See [docs/work-plan.md](docs/work-plan.md#claiming). Change one brief's
`status:` in a small PR, or claim the GitHub issue if issues are enabled.
