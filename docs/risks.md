# Risks

> For reviewers and planners. Agents don't need this unless their brief links
> to it.
> Budget: 4 KB

| Risk | Mitigation |
|---|---|
| **Engine scope** (no minions or totems; many stat ids) | Coverage + "can't evaluate yet"; implement stat ids by how often they appear; one mechanic per file |
| **Hidden mechanics** (rules not visible in stat data) | The frozen answer key catches differences; each rule is written down with a source in its mechanic file |
| **DoT and trigger complexity** | One mechanic per file, with golden tests and hand-checked examples; ramp-up excluded and stated |
| **Answer key goes stale or PoB is wrong** | The PoB tag is recorded; refresh by hand after patches; sourced overrides; in-game measurements beat PoB |
| **Reverse stat-translation mismatches** | Unmatched lines listed; coverage lowered |
| **Bar calibration** (too few builds, or one archetype) | ≥15 builds across archetypes and defence styles; sample size shown; thresholds per archetype later |
| **Source drift** (RePoE or wiki schema changes) | Schema checks at ingest fail loudly |
| **The agent skips `check`** | Project skill; evidence on every result; reports complete without the agent; the user can run `poe2a check` |
| **Fresh-workspace cost** (first build + fetch, a few minutes) | Lean dependencies, one bootstrap command, [open-questions.md](open-questions.md) Q7 |
| **Parallel agents colliding** | Contracts first; path ownership; engine split by file; fixtures before integration ([work-plan.md](work-plan.md)) |
| **Context bloat for agents** | Small docs with size budgets; briefs list exactly what to read ([decisions.md](decisions.md) D13) |
| **Terms of service** | Documented APIs and open repos only; polite wiki use; no getting around Cloudflare |
