# Goal 1 (post-MVP): patch notes → likely strong starters

> Not in the MVP. Read only if you're working on J1 (notes parser) or later
> goal 1 items.
> Depends on: [../engine.md](../engine.md),
> [../data-sources.md](../data-sources.md) · Budget: 6 KB

## Timeline: notes come before data

GGG publishes major-patch notes about a week **before** launch. Game files,
and so RePoE, update **at** launch.

| Phase | Have | Report |
|---|---|---|
| P1 notes-only (main case) | Notes + previous snapshot | Note changes applied as **overrides on the old snapshot**; reference builds re-run in our engine. Labeled **estimate** |
| P2 data | New RePoE export | Exact data diff; note claims checked against data; stealth changes flagged; real Δ |

## Notes parser (J1)

- **Deterministic first:** `notes_parse` numbers the lines, resolves
  `{{il|…}}` links, and matches common phrasings ("N% more", "from A to B",
  "increased/reduced by N%") → `NoteChange{entity_ref, kind, stat?, old?, new?, quote, line}`.
- **The agent handles the rest:** the backrooms agent proposes `NoteChange`s
  for lines the patterns missed, and `notes_validate` accepts each one only
  if its `quote` is a verbatim substring of the line and every number is
  inside the quote. Rejected proposals are listed, not dropped.
- Entities are resolved through `{{il|…}}` links first, then by name.
  Unresolved ones are listed, not dropped.
- **Input:** the wiki `Version_<x>` page, or a pasted file. The forum isn't
  scraped.

## Ranking

- **Candidates:**
  - pairs that have a reference build (the **measured** tier);
  - pairs touched by a change (the **tag-estimate** tier, shown separately).
- **Score inputs:**
  - Δ of the bar problems;
  - the size of buffs and nerfs by tag;
  - gear dependence;
  - optionally, last league's ladder ascendancy share (needs a GGG OAuth
    app, [../open-questions.md](../open-questions.md) Q5), with its date and
    sample size shown.
- Weights are config, tuned by backtesting.

## Can't know (stated in every report)

- What people will play, and how the league mechanic will play out.
- Which skills and gear the meta uses: there's no legitimate source.
- Feel, bugs, and server-side changes the notes don't mention.
- Exact values for new content before RePoE updates.

## Backtest

Predict N-1 → N for 0.3, 0.4, 0.5 and 1.0, against each league's consensus
strong starters with a source cited for each. The metric is precision@10:
a sanity check, not proof. Ground truth goes in `eval/backtest/<league>.toml`.

## Done when (J1)

Patterns + `notes_validate` run on past `Version_*` pages; every line ends up
parsed, proposed or listed as unresolved.
