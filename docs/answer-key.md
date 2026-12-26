# Answer key: frozen expected values (`tools/answer-key/`, `fixtures/answer-key/`)

> PoB is run **once, by hand**, on the reference builds. Its numbers are
> committed, and engine tests compare against them. Neither the tool nor CI
> ever runs PoB.
> Owner: stream D · Depends on: [contracts.md](contracts.md),
> [problems-and-bar.md](problems-and-bar.md) (standard configs),
> [curation.md](curation.md) · Budget: 4 KB

## Harness

- PoB facts this relies on (`enemyIsBoss`, `MaximumHitTaken`, tags) are in
  [research.md](research.md).
- `tools/answer-key/`: a Lua bridge that drives PoB2's
  `src/HeadlessWrapper.lua` under LuaJIT (`mise use luajit`), against a
  pinned PoB2 tag checked out in `vendor/pob/<tag>/` (gitignored).
- For each reference build:
  1. load its PoB code;
  2. apply the **standard configs** (level 90, `enemyIsBoss=Pinnacle` or the
     T15 map setup, conditions off unless the build provides them);
  3. read out the numbers.
- **It writes these numbers** to
  `fixtures/answer-key/<pob-tag>/<build-id>.json` (format in
  [contracts.md](contracts.md)):
  - hit DPS, DoT DPS per type, triggered DPS and trigger rate, combined DPS;
  - max hit per type, resistances, life/ES.

## Which builds

- **As-imported reference builds** (once C and E land): the main expected
  values.
- **Re-geared reference builds** (once G lands): exported with
  [pob-codes.md](pob-codes.md), re-read by PoB, and checked to have the same
  stats. **Stream G owns this round trip** and runs it with this harness.

## Use in tests

- `cargo test` compares engine numbers with the files. Tolerance is 2%
  (config).
- A miss fails the test and names the stat groups that differ.

## Overrides (the math stays ours)

If we believe PoB is wrong, the expected value can be overridden in the same
file: `{name, value, reason, cite}`, where `cite` is a wiki mechanics page or
an in-game measurement in `fixtures/ingame/`. In-game measurements beat PoB.

## Refresh

- Only by hand, for example after a patch. Each file records the PoB tag it
  came from.
- Stale values don't break anything; they just go out of date.

## Done when

There's an expected-values file for every reference build, and the harness
is documented in `tools/answer-key/README.md`. How the Lua bridge works inside is up to the
implementer.
