# Suggest (`crates/advise/optimizer`, `crates/advise/suggest`)

> From an ascendancy and/or skill to a validated build, using a chassis,
> re-gearing and a local search.
> Owner: H0 (search framework), H (integration) · Depends on:
> [engine.md](engine.md), [problems-and-bar.md](problems-and-bar.md),
> [gear-profile.md](gear-profile.md), [curation.md](curation.md) ·
> Budget: 6 KB

## Pipeline

1. **Resolve input** to snapshot ids. If only one side is given, rank the
   other by tag synergy and by the reference set.
2. **Chassis:** the closest reference build by skill tags and ascendancy,
   re-based to the current snapshot. It sets the defence style and damage
   scaling.
3. **Re-gear** to the modest profile.
4. **Coverage check.** If it's below the threshold, return "can't evaluate
   yet" with the missing stats, and stop.
5. **Optimize in rounds** (parallel with `rayon`; our engine makes thousands
   of evaluations cheap):
   - fix failing gates (including P5 below p25) by swapping gear mods, tree
     nodes and supports;
   - then **maximize P5** with support swaps, tree swaps (drop the
     least-valuable node, add the best reachable one) and mod-group and
     core-mod choices. Keep a change **only if all gates still pass**;
   - stop when a round gains less than 1%, or at `--time-budget` (default
     60 s).
6. **Validate:**
   - every id resolves;
   - the tree is connected and within the point budget;
   - supports are compatible by tag;
   - the gear fits the profile;
   - coverage is OK.
7. **Evaluate** every problem and write the templated report.

## H0: search framework (can start before the engine exists)

- Generic local search over `Build` mutations, with gate constraints, an
  objective, a time budget and parallel evaluation.
- Developed against a **toy objective** behind the `Engine` trait, so it
  doesn't wait for F streams.
- Search heuristics and time-budget tuning are up to the implementer.

## Output

- Build JSON.
- A PoB code, from [pob-codes.md](pob-codes.md).
- The templated Markdown report:
  - the problem table;
  - uniques and rares with tiers and core marks;
  - gems;
  - a tree summary: keystones and notables, with the reasons;
  - unsupported mechanics;
  - "can't know".
- Evidence for `check`.

## Honest limits (always in the report)

- Sheet DPS doesn't capture feel, clear speed, uptime or bugs.
- "Handles T15 and bosses" means **at least the weaker end of known-good
  builds, on paper**.
- Minions and totems get "can't evaluate yet" in the MVP.
- Pairs with no similar reference build get a weaker chassis and may fail;
  the report says so.
- No trees built from scratch in the MVP.

## Done when

At least 4 of 5 held-out eval pairs pass the bar. Failures are reported with
the problems they missed. A backrooms agent run on 2–3 pairs passes `check`.
