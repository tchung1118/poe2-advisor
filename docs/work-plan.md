# Work plan: streams, waves, claiming

> How many agents, including other users' agents, work in parallel without
> colliding. Read this when picking or ordering work. Item details live in
> `docs/work/<id>.md`.
> Budget: 8 KB

## Dependency graph

```
W0 Foundation + contracts (serial, 1 agent, first)
 ├─ A Ingest ─────────────────────────────────────────────┐
 ├─ B Agent interface (ops, MCP, CLI, check, skill) ──────┤
 ├─ C PoB codes ──┐                                       │
 ├─ D Answer key ─┼─► validation inputs for F2–F5         │
 ├─ E Curation ───┘   (and thresholds for G)              │
 ├─ F1 Engine core ─► F2 Defences ──────────┐             │
 │                 └► F3 Hits ─► F4 DoT ────┼─► G Gear ──► H Suggest ─► MVP check
 │                             └► F5 Triggers┘   profile
 ├─ H0 Search framework (toy objective) ──────────────────► H
 └─ J1 Notes parser (goal 1, optional, off the critical path)
```

Also feeding G and H (not drawn): C, D and E feed **G** (PoB round trip and
calibration across all archetypes), and C feeds **H** (PoB export).

**Critical path:** W0 → F1 → F3 → F4/F5 → G → H. Give the engine the
earliest start and the strongest agents.

**`depends_on` (what must merge before an item is done; matches the briefs):**

| Item | depends_on |
|---|---|
| A, B, C, D, E, F1, H0, J1 | W0 |
| F2, F3 | W0, F1 (their 2% checks also need C, D, E) |
| F4, F5 | F3 |
| G | F2, F3, F4, F5, C, D, E |
| H | G, F4, F5, H0, C |

## Waves

| Wave | Items (one agent each) | Starts when | Agents |
|---|---|---|---|
| 0 | W0 | Plan approved | 1 |
| 1 | A, B, C, D, E, F1, H0, (J1) | W0 merged | 7–8 |
| 2 | F2, F3 | F1 merged (develop on fixtures; the 2% checks switch on once C+D+E merge) | 2 |
| 3 | F4, F5, G | F4/F5: F3 merged. G: **develops** once F2+F3+E merge; it is **done** only after F4, F5, C and D merge too | 3 |
| 4 | H → MVP check | G+F4+F5 merged (hit-only pairs can be checked as soon as G+F3 merge) | 1–2 |
| Later | P7, P8, minions, totems; goal 1 (J2 differ, starters, backtest) | MVP | many |

## W0 Foundation (must come first)

- **The Cargo workspace with every crate as an empty stub** (types, sources,
  snapshot, engine, build, advise, ops, report, mcp, cli). After W0, no
  stream edits the root `Cargo.toml` except to add its own dependencies.
- **`crates/types`** with all contracts ([contracts.md](contracts.md)) and
  generated `schemas/`.
- **Fixtures:** `snapshot-mini`, 2–3 builds, a sample expected-values file.
- AGENTS.md (done), `CONTRIBUTING.md`, CI (fmt, clippy, test, doc-size
  check, stale-schema check), `scripts/bootstrap`, `mise.toml`.
- **One brief per item** in `docs/work/<id>.md` (format below).
- **Done when:** all crates compile; schemas are generated; every brief is
  written; bootstrap works in a fresh workspace.
- **Fixtures** include small data slices from two game versions.

## Rules

1. **Path ownership:** each brief lists its paths. Touching others' paths
   needs their go-ahead. A stream may append its own `mod` lines to its
   crate's `lib.rs`/`mod.rs` and its own dependencies to its crate's
   `Cargo.toml` (append-only); that is not a violation.
2. **Contract changes:** their own PR, touching only `types` and `schemas/` (plus mechanical compile fix-ups
   elsewhere).
   Additive changes merge fast; breaking ones need the affected streams to
   agree.
3. **The engine is split by file:** one mechanic per file, self-registering
   its stat ids, with no central table.
4. **Fixtures before integration:** cross-stream tests are `#[ignore]` until
   their inputs merge, then switched on in a small PR.
5. **Stacks stay inside a stream**, based on `main`.
6. **Network:** only A fetches heavily (≤1 request/second to the wiki). Other
   streams use fixtures.
7. **No private context:** decisions go in docs or PRs, never only in chat or
   memory.

## Briefs (`docs/work/<id>.md`, ≤ 3 KB each)

```markdown
---
id: F3
status: open            # open | claimed:<user>/<agent> | review | done
depends_on: [W0, F1]
---
# F3 Hits
Goal · Read: [engine.md#model], [contracts.md#evaluation] (nothing else)
Owns: engine/src/mechanics/{hit,crit,speed,conversion,penetration}.rs
Inputs/fixtures · Done when · Don't touch
```

## Claiming

- **Default:** a GitHub issue per brief, claimed by assignment or a comment,
  if other users' agents can use issues ([open-questions.md](open-questions.md) Q8).
- **Fallback:** change the brief's `status:` to `claimed:<user>/<agent>` in a
  one-line PR. One file per item means claims don't conflict.
- **Done** = merged + CI green + the brief's checks pass (+ `docs/math/`
  updated for engine items).
- **Review and merge:** the repo owner, by default
  ([open-questions.md](open-questions.md) Q9). Agents run the repo's review
  loop before opening PRs.

## Doc size budgets (CI-checked)

| File | Budget |
|---|---|
| AGENTS.md | 5 KB |
| docs/overview.md | 5 KB |
| A component doc | its header says, ≤ 12 KB |
| A brief | 3 KB |

If a doc grows past its budget, split it. Don't trim the facts.
