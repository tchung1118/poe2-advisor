---
id: D
status: open
depends_on: [W0]
---
# D Answer key

**Goal:** a manual harness that freezes Path of Building expected values for
every reference build, so the engine has something to be checked against.

**Read** (nothing else): [answer-key.md](../answer-key.md#harness),
[answer-key.md](../answer-key.md#which-builds),
[answer-key.md](../answer-key.md#overrides-the-math-stays-ours).

**Owns:** `tools/answer-key/`, `fixtures/answer-key/`.

**Inputs/fixtures:** `fixtures/answer-key/sample/*.json` shows the format.
PoB and LuaJIT are manual-only (pinned checkout under gitignored `vendor/`);
CI and `cargo test` never need them. Reference builds come from E.

**Done when** ([answer-key.md](../answer-key.md#done-when)):
There's an expected-values file for every reference build, and the harness
is documented in `tools/answer-key/README.md`. How the Lua bridge works
inside is up to the implementer.

**Don't touch:** `crates/engine`, `ref/` and `eval/` (E), `vendor/`
(gitignored).
