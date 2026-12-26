# PoE2 Advisor — design (index)

The design now lives in small per-component docs, so agents load only what
they need. The earlier one-file spec (rev 9) is in git history.

**Review in this order:**
1. [docs/overview.md](../../overview.md): the one-page map
2. [docs/open-questions.md](../../open-questions.md): 10 questions, each
   with a default
3. [docs/work-plan.md](../../work-plan.md): waves and multi-agent rules
4. Whichever component docs you care about; [AGENTS.md](../../../AGENTS.md)
   lists them all

**The design is the same as rev 9, reorganized**, with one tidy-up:
`Build.config` now refers to a standard config, and evaluation results live
outside `Build` (D16). Since then: TOML instead of YAML (D17); and from the
PR #1 review: tokio where required (D18), P5 is a gate (D19), RePoE-shaped
stat translations plus class and point-budget data (D20). A completeness check against rev 9 was done and its
gaps fixed. Decisions so far are in
[docs/decisions.md](../../decisions.md) (D1–D20).
