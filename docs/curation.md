# Curation: reference and eval builds (`ref/`, `eval/`)

> Hand-picked, known-good endgame builds. They set the chassis, the p25
> thresholds ([problems-and-bar.md](problems-and-bar.md)) and the frozen
> expected values ([answer-key.md](answer-key.md)).
> Owner: stream E (an agent drafts; **the user reviews**) · Depends on:
> [contracts.md](contracts.md) · Budget: 4 KB

## Sets

- **Reference** `ref/builds/*.toml`: chassis + thresholds + answer key.
- **Eval** `eval/builds/*.toml`: **held out**. `suggest` is tested on pairs
  that aren't in the reference set, or by leave-one-out.

## MVP targets

- **At least 15 reference builds, spread across:**
  - **archetypes:** hit attack, hit spell, DoT/ailment, trigger;
  - **defence styles:** life/armour, ES/evasion, hybrid.
- **At least 5 eval builds.**
- Only archetypes the engine supports: **no minion or totem builds yet.**

## Collection rules

- Use public guides or creators' PoB codes. **Store the code and the link,
  never the guide text.**
- Each entry has:
  - `id`, `pob_code`, `game_version`, `source_url`, `collected` (date);
  - `archetype`, `defence_style`;
  - `core_uniques` with a reason each
    ([gear-profile.md](gear-profile.md));
  - optionally, a `role` per skill group.
- Must be for the **current game version**, and endgame-capable (T15 and
  pinnacle) according to its source.
- **The user reviews every entry in the PR** before it's used for
  thresholds.

## Done when

The targets are met, every build imports ([pob-codes.md](pob-codes.md)),
and the user has approved the PR.
