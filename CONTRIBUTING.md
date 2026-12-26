# Contributing

> Budget: 4 KB

How to land work in poe2-advisor. The hard rules, setup and checks are in
[AGENTS.md](AGENTS.md); this file doesn't repeat them.

## Pick and claim

- Pick a brief in [docs/work/](docs/work/README.md) with `status: open`.
- Claim it per [docs/work-plan.md](docs/work-plan.md#claiming): assign or
  comment on its GitHub issue, or open a one-line PR setting `status:` to
  `claimed:<user>/<agent>`.
- Write your own plan from the brief and keep it in
  `docs/superpowers/plans/`.

## One stream, one stack, based on `main`

- One work item per PR stack. Every PR in the stack is based on `main` (or on
  an earlier PR of the same stack), never on another stream's branch.
- Test against `fixtures/`, not unmerged code.
- Decisions and durable facts go into the docs or the PR, never only into
  chat.

## Path ownership

Edit only the paths your brief's **Owns** lists
([layout](docs/stack-and-layout.md#layout-owner-in-brackets)). To change
another stream's paths, get their go-ahead in the PR. After W0, don't edit
the root `Cargo.toml` except to add your own dependencies. A stream may
append its own `mod` lines to its crate's `lib.rs`/`mod.rs` and its own
dependencies to its crate's `Cargo.toml` (append-only); that is not a
path-ownership violation.

## Contract changes

A change to `crates/types` or `schemas/` is its own PR and touches only
those paths, plus purely mechanical compile fix-ups elsewhere (e.g. adding
a new field to struct literals in tests); nothing else outside them. Say in
the PR who is affected.

- **Additive** (new optional field, new type): merges fast.
- **Breaking** (rename, remove, change meaning): the affected streams must
  agree in the PR first.

Regenerate `schemas/` with the PR; CI fails on stale schemas.

## Integration tests wait for their inputs

A test that needs another stream's output (real reference builds, the answer
key, PoB round trips) is marked `#[ignore]` with a comment naming the
missing input. When the input merges, switch it on in a small PR.

## Before you open a PR

1. Run the repo's review loop on your own diff: self-review for
   completeness, scope (nothing beyond the brief) and clear names, then fix
   what you find.
2. Run the checks:
   ```sh
   cargo fmt --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   scripts/check-docs .
   ```
3. Keep docs within budget ([work-plan.md](docs/work-plan.md#doc-size-budgets-ci-checked)).
   A brief is at most 3 KB.
4. Describe in the PR which "Done when" items it satisfies.

Done means merged, CI green and the brief's checks pass. The repo owner
reviews and merges by default.
