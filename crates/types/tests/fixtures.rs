use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::Value;
use types::{
    Build, CiteId, ExpectedValues, GemKind, ItemSpec, PassiveKind, RefBuild, Snapshot, SourceKind,
    load_json, load_toml, to_canonical_json,
};

fn path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(rel)
}

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(path(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn snapshot(version: &str) -> Snapshot {
    load_json(&read(&format!("snapshot-mini/{version}.json"))).unwrap()
}

const BUILDS: [&str; 3] = ["hit-spell-mini", "dot-mini", "trigger-mini"];

fn builds() -> Vec<Build> {
    BUILDS
        .iter()
        .map(|b| load_json(&read(&format!("builds/{b}.json"))).unwrap())
        .collect()
}

/// Every cite string found anywhere in the snapshot's serialized form.
fn snapshot_cites(s: &Snapshot) -> Vec<String> {
    fn walk(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                for (k, v) in m {
                    match (k.as_str(), v) {
                        ("cite", Value::String(s)) => out.push(s.clone()),
                        _ => walk(v, out),
                    }
                }
            }
            Value::Array(a) => a.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&serde_json::to_value(s).unwrap(), &mut out);
    out
}

#[test]
fn fixtures_load() {
    for v in ["1.0.0", "1.0.1"] {
        let s = snapshot(v);
        assert_eq!(s.game_version, v);
        assert_eq!(s.gems.len(), 3);
        assert_eq!(s.mods.len(), 4);
        assert_eq!(s.passives.len(), 8);
        assert_eq!(s.stat_translations.len(), 2);
        assert!(s.monsters.contains_key(&82) && s.monsters.contains_key(&83));
        assert!(s.uniques["fx_unique"].drop.restricted);
        assert_eq!(s.classes["fx_class"].start_node, 1000);
        assert_eq!(s.point_budget.level, 90);
        assert!(s.stat_translations.iter().any(|t| t.ids.len() == 2));
        let kinds: Vec<_> = ["fx_spell", "fx_support", "fx_meta"]
            .iter()
            .map(|g| s.gems[*g].kind)
            .collect();
        assert_eq!(kinds, [GemKind::Active, GemKind::Support, GemKind::Meta]);
        // Canonical form is what is committed.
        assert_eq!(
            to_canonical_json(&s).unwrap().as_bytes(),
            read(&format!("snapshot-mini/{v}.json"))
        );
    }
    assert_eq!(builds().len(), 3);
    let ev: ExpectedValues = load_json(&read("answer-key/sample/hit-spell-mini.json")).unwrap();
    assert_eq!(ev.build_id, "fx_hit_spell_mini");
    let r: RefBuild = load_toml(&String::from_utf8(read("ref-sample.toml")).unwrap()).unwrap();
    assert!(!r.core_uniques.is_empty());
}

#[test]
fn fixtures_are_synthetic() {
    for v in ["1.0.0", "1.0.1"] {
        let s = snapshot(v);
        assert!(!s.built_from.is_empty());
        let derived: BTreeSet<String> = s
            .built_from
            .iter()
            .map(|src| {
                assert_eq!(src.kind, SourceKind::Fixture);
                CiteId::from_source(src).to_string()
            })
            .collect();
        let cites = snapshot_cites(&s);
        assert!(!cites.is_empty());
        for c in cites {
            assert!(c.starts_with("fixture@"), "{c}");
            assert!(derived.contains(&c), "cite {c} has no matching source");
        }
    }
    for b in builds() {
        for c in &b.provenance {
            assert!(c.as_str().starts_with("fixture@"), "{c}");
        }
    }
    let ev: ExpectedValues = load_json(&read("answer-key/sample/hit-spell-mini.json")).unwrap();
    for o in &ev.overrides {
        assert!(o.cite.as_str().starts_with("fixture@"), "{}", o.cite);
    }
}

#[test]
fn builds_resolve() {
    let s = snapshot("1.0.1");
    let item = |i: &ItemSpec| match i {
        ItemSpec::Unique {
            unique_id, rolls, ..
        } => {
            assert!(s.uniques.contains_key(unique_id), "unique {unique_id}");
            let u = &s.uniques[unique_id];
            for (stat, v) in rolls {
                let r = u.stats.iter().find(|m| &m.stat_id == stat);
                let r = r.unwrap_or_else(|| panic!("roll {stat} not on unique"));
                assert!((r.min..=r.max).contains(v), "roll {stat}={v} out of range");
            }
        }
        ItemSpec::Rare { base_id, .. } => {
            assert!(s.bases.contains_key(base_id), "base {base_id}");
        }
        _ => panic!("unhandled ItemSpec variant"),
    };
    for b in builds() {
        assert_eq!(b.game_version, "1.0.1");
        assert!(s.classes.contains_key(&b.class), "class {}", b.class);
        for g in &b.skills {
            assert!(s.gems.contains_key(&g.gem.id), "gem {}", g.gem.id);
            for sup in &g.supports {
                assert!(s.gems.contains_key(&sup.id), "support {}", sup.id);
            }
        }
        let tree = &b.tree;
        let nodes = tree
            .nodes
            .iter()
            .chain(&tree.ascendancy_nodes)
            .chain(tree.weapon_set_nodes.values().flatten());
        for n in nodes {
            assert!(s.passives.contains_key(n), "passive {n}");
        }
        for j in &tree.jewels {
            assert!(s.passives.contains_key(&j.socket), "socket {}", j.socket);
            item(&j.item);
        }
        b.gear.values().for_each(item);
    }
}

/// Paths (and values) of every leaf that differs between two JSON values.
fn leaf_diff(path: &str, a: &Value, b: &Value, out: &mut Vec<(String, Value, Value)>) {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let keys: BTreeSet<_> = x.keys().chain(y.keys()).collect();
            for k in keys {
                let p = format!("{path}.{k}");
                match (x.get(k), y.get(k)) {
                    (Some(l), Some(r)) => leaf_diff(&p, l, r, out),
                    (l, r) => out.push((
                        p,
                        l.cloned().unwrap_or(Value::Null),
                        r.cloned().unwrap_or(Value::Null),
                    )),
                }
            }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            for (i, (l, r)) in x.iter().zip(y).enumerate() {
                leaf_diff(&format!("{path}[{i}]"), l, r, out);
            }
        }
        _ if a == b => {}
        _ => out.push((path.to_string(), a.clone(), b.clone())),
    }
}

#[test]
fn versions_differ_by_one_value() {
    let a = snapshot("1.0.0");
    let b = snapshot("1.0.1");
    assert_ne!(a.game_version, b.game_version);
    let (va, vb) = (
        serde_json::to_value(&a).unwrap(),
        serde_json::to_value(&b).unwrap(),
    );
    let mut diffs = Vec::new();
    for key in [
        "gems",
        "skills",
        "mods",
        "passives",
        "uniques",
        "bases",
        "classes",
        "point_budget",
        "stat_translations",
        "monsters",
    ] {
        leaf_diff(key, &va[key], &vb[key], &mut diffs);
    }
    assert_eq!(
        diffs,
        [(
            "gems.fx_spell.levels[0].stats.fx_base_damage".to_string(),
            Value::from(100.0),
            Value::from(125.0)
        )]
    );
}

#[test]
fn tree_is_connected_from_class_start() {
    for v in ["1.0.0", "1.0.1"] {
        let s = snapshot(v);
        // Edges are symmetric.
        for (h, p) in &s.passives {
            for e in &p.edges {
                assert!(
                    s.passives[e].edges.contains(h),
                    "edge {h}->{e} not symmetric"
                );
            }
        }
        let start = s.classes["fx_class"].start_node;
        assert_eq!(s.passives[&start].kind, PassiveKind::ClassStart);
        assert!(s.passives[&start].ascendancy.is_none());
        let mut seen = BTreeSet::from([start]);
        let mut queue = vec![start];
        while let Some(h) = queue.pop() {
            for e in &s.passives[&h].edges {
                if seen.insert(*e) {
                    queue.push(*e);
                }
            }
        }
        for (h, p) in &s.passives {
            if p.ascendancy.is_none() {
                assert!(seen.contains(h), "passive {h} unreachable from start");
            } else {
                assert!(
                    !seen.contains(h),
                    "ascendancy passive {h} reachable from start"
                );
            }
        }
        assert!(s.passives.values().any(|p| {
            p.kind == PassiveKind::AscendancyStart
                && p.ascendancy.as_deref() == Some("fx_ascendancy")
        }));
    }
}
