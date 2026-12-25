# PoB codes (`crates/build`: pob_code, reverse stat translation, validate)

> Import PoB codes into `Build`, and export `Build` as a PoB code. A file
> format only; PoB never runs.
> Owner: stream C · Depends on: [contracts.md](contracts.md) · Budget: 4 KB

## Format

A PoB code is base64 (URL-safe) of zlib-compressed XML. It contains:
- the tree (passive hashes, ascendancy and weapon-set nodes);
- the skill groups (gems with level and quality);
- items as **mod text**;
- the config.

Crates: `base64`, `flate2`, `quick-xml`.

## Import

- **Items:** match mod text to stat ids by **reversing RePoE
  `stat_translations`**, matching each template with its number slots.
  - Produce `{stat_id, value}`. Add `mod_id`/`tier` only if exactly one mod
    matches ([decisions.md](decisions.md) D15).
  - Unmatched lines are listed and lower coverage.
- **Gems:** map names or ids to snapshot gem ids.
- **Skill roles:** the main socket group becomes `boss` unless the build TOML says
  otherwise. Curation can set `role` per group.
- **Config:** the guide's config is **dropped**. Builds always use the
  standard configs ([problems-and-bar.md](problems-and-bar.md)).

## Export

- Write XML that PoB reads back with the same stats, using
  `stat_translations` forward.
- **Round-trip test:** `import(export(b))` must equal `b` **on the fields PoB
  XML carries**:
  - class and ascendancy, tree nodes, ascendancy and weapon-set nodes, jewel
    sockets;
  - gems and supports with level and quality, and the weapon set;
  - per slot: `unique_id`, or `base_id` + the set of `{stat_id, value}`.

  Not preserved, and compared separately: `role`, `core_mod`, `CoreReason`,
  `mod_id`/`tier` (re-derived, [decisions.md](decisions.md) D15),
  `provenance`, `config`. A PoB re-read
  check of re-geared builds is owned by stream G
  ([answer-key.md](answer-key.md#which-builds)).

## Validate (shared with suggest)

- Every id resolves.
- The tree is connected from the class start and within the point budget.
- Supports are compatible by tag.

## Done when

All reference and eval builds import, each with a per-build list of
unmatched lines. Round-trip tests pass.
