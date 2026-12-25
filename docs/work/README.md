# Work items

One brief per item. Pick one with `status: open` whose `depends_on` items
are merged (or that says it can start earlier), then claim it
([work-plan.md](../work-plan.md#claiming)). Order and waves:
[work-plan.md](../work-plan.md#dependency-graph).

| id | title | depends_on | status |
|---|---|---|---|
| [A](A.md) | Ingest | W0 | open |
| [B](B.md) | Agent interface | W0 | open |
| [C](C.md) | PoB codes | W0 | open |
| [D](D.md) | Answer key | W0 | open |
| [E](E.md) | Curation | W0 | open |
| [F1](F1.md) | Engine core | W0 | open |
| [F2](F2.md) | Defences | W0, F1 | open |
| [F3](F3.md) | Hits | W0, F1 | open |
| [F4](F4.md) | Damage over time | F3 | open |
| [F5](F5.md) | Triggers | F3 | open |
| [G](G.md) | Gear profile and the bar | F2, F3, F4, F5, C, D, E | open |
| [H0](H0.md) | Search framework | W0 | open |
| [H](H.md) | Suggest | G, F4, F5, H0, C | open |
| [J1](J1.md) | Notes parser (optional) | W0 | open |

The `status` column is a copy; the brief's front matter is the truth.
