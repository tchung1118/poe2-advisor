# Gear profile: "not too expensive" (`crates/advise/gear_profile`, `core_detect`)

> The user's rules for affordable gear, and how core mods and core uniques
> are chosen.
> Owner: stream G · Depends on: [engine.md](engine.md),
> [contracts.md](contracts.md) · Budget: 6 KB

Rare prices can't be fetched legitimately: the trade site has no documented
API, and we don't scrape it. So cost is controlled by **what gear is
allowed**. These are the user's rules. My readings are in *italics*, pending
[open-questions.md](open-questions.md) Q2. The core-mod count and its tier are config.

## Rares

- Slot templates: a base type plus mod groups. Normal prefix and suffix
  counts.
- **Every mod is capped at mid tier**: at most the 3rd-best tier for the item
  level (from RePoE `mods.json`, config).
- **1–2 core mods above the cap.** *Default: 2 per build, at up to the best
  tier.*
  - The optimizer places them by the biggest gain in bossing DPS (P5), or by
    which failing gate they fix.
  - They're computed, never hard-coded.
- The report marks each core mod with its gain.
- Unknown tier (hybrid, rune, crafted or desecrated lines with no single
  match) counts as **top tier** ([decisions.md](decisions.md) D15).

## Uniques

- **Core uniques are always kept.** A unique is **core** if any of these
  hold:
  1. It grants or enables something the boss or clear skill relies on: it
     grants the skill, it's the trigger source, or it supplies a conversion
     or damage-type change the main skill uses.
  2. **Removing it breaks the build.** Replace it with the best allowed rare
     and re-optimize briefly. If a gate fails, or P5 drops more than 40%
     (config), it's core.
  3. It's marked core in the chassis' reference TOML (`core_uniques`, with a
     reason, reviewed by the user).
- Core uniques are **exempt from the chase filter**. The report flags them,
  for example "core, boss drop, likely expensive".
- **Total uniques ≤ 2, counting core ones.** Non-core uniques must not be
  chase: boss-only or drop-restricted, using the wiki `items` drop fields as
  a cited proxy. They must also be under a price cap, if a price source
  exists.
  - With more than 2 core uniques, all of them stay, no others are added, and
    the report says why.

## Prices

- poe.ninja PoE2 currency works. The unique types returned nothing.
- **Spike ([open-questions.md](open-questions.md) Q10).** If no documented source turns up, the report says "price
  not checked".

## Re-gearing reference builds ([decisions.md](decisions.md) D14)

- Trim in place: keep the build's bases and mod groups and cap every mod
  tier.
- Keep its core uniques, with the same 2-core-mod allowance.
- Replace disallowed non-core uniques with a rare carrying the same stat
  groups, where regular mods offer them.
- There are no generic per-archetype templates in the MVP. `suggest` uses the
  chassis' trimmed items as its slot templates.

## The report lists

- every unique: core or optional, the reason, and its drop source;
- every rare: mod tiers, with core mods marked.

## Done when (stream G)

- Core-unique detection on the reference builds matches the `core_uniques`
  marks from curation.
- The calibration test passes
  ([problems-and-bar.md](problems-and-bar.md#calibration-test)).
- Re-geared reference builds pass the PoB round trip
  ([answer-key.md](answer-key.md#which-builds)).
