# Problems and the bar (`crates/advise/problems`, `config/standard.toml`)

> What a build must solve, how each problem is measured, and the thresholds.
> Owner: G (thresholds), F streams (measurements) · Depends on:
> [engine.md](engine.md), [gear-profile.md](gear-profile.md),
> [curation.md](curation.md) · Budget: 6 KB

**The user's framing:** a build solves a set of problems. **They share one
budget** (points, mod slots, sockets, spirit), so they're solved together,
not one after another.

| # | Problem | Measured as | Kind | Threshold | MVP |
|---|---|---|---|---|---|
| P1 | Runs at all | Attributes met; mana sustain ≥ cost; spirit ≥ reservations; level-90 point budget | Gate | Hard rules from data | Yes |
| P2 | Resistances | Fire/cold/lightning at the cap (75%, from data) after the endgame penalty; chaos ≥ floor | Gate | Cap from data; chaos floor p25 | Yes |
| P3 | Max hit | Max hit taken per type (phys, fire, cold, lightning, chaos) vs the pinnacle model; the worst type counts | Gate | ≥ p25 | Yes |
| P4 | Pool | Life + ES | Gate | ≥ p25 | Yes |
| P5 | **Kill pinnacle bosses** | Combined DPS (hit + DoT + triggered) vs `pinnacle` | **Gate + objective** | Gate at ≥ p25 (below it the build **fails** the bar); maximized above it | Yes |
| P6 | Clear T15 maps | Combined DPS vs `map_t15` + AoE radius from skill stats | Gate | ≥ p25, for both | Yes |
| P7 | Recovery | Regen, leech and recharge per second vs the pool | Gate | ≥ p25 | Later |
| P8 | Ailments and stun | Freeze, stun and heavy-stun avoidance; ailment threshold | Gate | ≥ p25 | Later |
| P9 | Mobility and feel | Not measurable; listed under "can't know" | — | — | Never |

## Which skill each problem uses

- Skill groups have `role: boss | clear | both | utility`
  ([contracts.md](contracts.md)).
- **P5 uses the `boss`/`both` skill; P6 uses the `clear`/`both` skill.** They
  can differ.
- **Later:**
  - combined DPS across several damage skills;
  - curses applied by another skill;
  - combos.
- Curses and exposure count only if they come from a supported `utility`
  skill.

## Thresholds

- **p25** = the 25th percentile of the **reference set re-run under identical
  conditions**: the standard configs and the modest gear profile.
- The percentile is config ([open-questions.md](open-questions.md), Q3).
- The re-run uses the **as-imported reference builds** from
  [curation.md](curation.md), re-geared per [gear-profile.md](gear-profile.md).
- Reports show the sample size each threshold came from.
- Thresholds per archetype come later, once there are enough builds.

## Standard configs ([decisions.md](decisions.md) D14)

- Reference builds are evaluated with **our configs, not the guide's own
  settings**:
  - level 90;
  - the `pinnacle` or `map_t15` enemy;
  - only conditions the build provides itself through supported mechanics,
    such as its own charges.
- Anything else is off, for example "enemy shocked" with no shock source.
- The answer-key harness applies the same settings in PoB
  ([answer-key.md](answer-key.md)).

## Solving order

1. **Chassis:** the defence style and damage scaling come from the closest
   reference build.
2. **Gates:** P1 → P2 → P3/P4 → P6 → P5 (reach p25).
3. **Maximize P5** above p25. A change that breaks any gate, P5's own included,
   is rejected ([decisions.md](decisions.md) D19).

## Calibration test

At the modest profile, the reference set passes the bar except roughly its
bottom quarter, as p25 implies. If not, the profile or the configs are off.
