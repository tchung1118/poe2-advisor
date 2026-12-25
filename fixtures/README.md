# Fixtures

All data here is **synthetic**. Every number is made up, every id starts with
`fx_`, and every source has `kind: fixture`. Nothing here is a real game
number. Never show fixture data to users, and never use it as a game fact.

- `snapshot-mini/1.0.0.json`, `1.0.1.json`: tiny snapshots. `1.0.1` differs
  from `1.0.0` in one data value: `gems.fx_spell.levels[0].stats.fx_base_damage`
  (100 to 125). Both use the ref `fixture-1.0.0` in their cites, so the data
  maps differ only there.
- `builds/`: three builds that resolve against snapshot `1.0.1`.
- `answer-key/sample/`: sample frozen expected values.
- `ref-sample.toml`: a sample reference build.
