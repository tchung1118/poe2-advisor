# Engine (`crates/engine`)

> Our own calculator: hits, damage over time, triggers and defences, with
> coverage and the explain tree.
> Owner: F1 (core), F2 defences, F3 hits, F4 DoT, F5 triggers · Depends on:
> [contracts.md](contracts.md) · Accuracy: [answer-key.md](answer-key.md) ·
> Budget: 12 KB

## Model

1. **Collect** every stat on the build as `stat_id → value`, each with its
   source. Sources are passives, ascendancy nodes, item bases, implicits and
   explicits, gem levels and quality, supports, active buffs, and the enemy
   model.
2. **Map stats to modifiers.** Each **mechanic file registers the stat ids it
   understands**:
   `Mod{ kind: base|added|increased|more|override|flag|conversion, target, conditions, value }`.
   The registry *is* the coverage. There's no central stat table.
3. **Evaluate formulas** for each problem
   ([problems-and-bar.md](problems-and-bar.md)):
   - **Hits:** base → added → conversion → increased/more → crit → speed →
     enemy resistance/penetration → hit DPS.
   - **DoT:** ailment or skill base → increased/more → duration and stacking
     → enemy resistance → DoT DPS.
   - **Triggers:** event rate (from the engine itself, for example crits per
     second) → energy and cooldown → trigger rate × damage per use.
   - **Defences:** resistances (after the endgame penalty), armour, evasion,
     energy shield, block, max hit per type, life/ES pool, mana sustain,
     spirit, attributes.
   - **Combined DPS** = boss skill hit + DoT + triggered, with each part kept
     separate in the breakdown.
4. **Output** an `Evaluation` in which every number has a `Breakdown` tree
   with cited inputs.

**Enemy models:** `pinnacle` and `map_t15`, built from RePoE
`default_monster_stats.json` plus the boss resistance and damage values in
`config/standard.toml`. Each value cites its source.

**Steady state:** DoT and trigger numbers assume combat long enough for
stacks and rates to settle. Ramp-up isn't modelled, and the report says so.

## Coverage, so it doesn't guess

- `coverage = the share of the build's stat lines, weighted by source slot,
  whose stat id is registered`.
- **"Can't evaluate yet" (no numbers shown)** if:
  - an unsupported stat *matters*: it's on the boss/clear skill or its
    supports, keystones or ascendancy notables, or it changes damage type or
    delivery; or
  - coverage is below 90% (config).
- Unsupported stats are listed using `stat_translations` text.
- **Order of work:** implement the unsupported stat ids that appear most often
  across reference builds first.

## Scope

| In the MVP | Later |
|---|---|
| Hits: attacks and spells, crit, speed, conversion, penetration and exposure, skill and support per-level stats, simple keystones | Minions, totems |
| DoT: ignite, poison, bleed (chance, magnitude from hit, duration, stacking per data and wiki), DoT skills | Conditional uptime beyond ailments ("on kill", complex stacking) |
| Triggers: energy per event, cost, cooldown, rate capped by cooldown | Radius jewels |
| Defences (listed above) | Recovery (P7), ailment and stun avoidance (P8) |

## Code layout and ownership

```
engine/src/
  core/        stats.rs, registry.rs, aggregate.rs, breakdown.rs, coverage.rs, enemy.rs   (F1)
  mechanics/   one file per mechanic, each registering its stat ids:
               attributes mana spirit resistances armour evasion energy_shield block max_hit   (F2)
               hit crit speed conversion penetration                                          (F3)
               ignite poison bleed dot_skill                                                  (F4)
               trigger_energy cooldown trigger_rate combined                                  (F5)
```

## Owning the math (user requirement)

- **Each mechanic file starts with a doc comment:**
  - the rule in words;
  - its **source** (a wiki mechanics page, a game-data field, or an in-game
    measurement);
  - known uncertainties.
- `docs/math/<mechanic>.md` is **generated** from those comments by
  `cargo run -p engine --bin gen-math-docs`. CI fails if it's stale.
- **Golden tests** sit next to each formula: small cases computed by hand.
- `poe2a explain <build> --number <name>` prints the `Breakdown` tree:

  ```
  Bossing DPS (pinnacle) = 41,230
  ├─ hit DPS   = avg hit × casts/s × (1 − enemy res after pen) = 28,900
  │  └─ avg hit = base 112–168 [repoe@abc123:skills.json#Fireball L20] × (1+2.41) × 1.69 …
  ├─ ignite    = …
  └─ triggered = …
  ```

## Left to the implementer

- The internal layout of the registry.
- The coverage weighting formula, within the rules above.
- Exact struct shapes beyond [contracts.md](contracts.md).

## Done when

- **F1:** golden tests for aggregation; the `explain` tree renders on
  fixtures; `docs/math/` generation works.

**Each of F2–F5:**

- The stream's mechanics are within **2% of the frozen expected values** on
  the reference builds of that archetype.
- Golden tests for each mechanic pass.
- `docs/math/` pages are generated.
