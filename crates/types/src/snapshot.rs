//! Snapshot: the normalized, versioned game-data contract produced by the ingest pipeline.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::provenance::{CiteId, Source};
use crate::version::Versioned;

/// Stat id to value.
pub type Stats = BTreeMap<String, f64>;

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub schema_version: u32,
    pub game_version: String,
    pub built_from: Vec<Source>,
    pub gems: BTreeMap<String, Gem>,
    pub skills: BTreeMap<String, SkillData>,
    pub mods: BTreeMap<String, Mod>,
    pub passives: BTreeMap<u32, Passive>,
    pub uniques: BTreeMap<String, Unique>,
    pub bases: BTreeMap<String, Base>,
    pub classes: BTreeMap<String, Class>,
    pub point_budget: PointBudget,
    pub stat_translations: Vec<StatTranslation>,
    pub monsters: BTreeMap<u32, MonsterStats>,
}

impl Versioned for Snapshot {
    fn schema_version(&self) -> u32 {
        self.schema_version
    }
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum GemKind {
    Active,
    Support,
    Meta,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Gem {
    pub id: String,
    pub name: String,
    pub tags: Vec<String>,
    pub kind: GemKind,
    pub levels: Vec<GemLevel>,
    pub cite: CiteId,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GemLevel {
    pub level: u32,
    pub stats: Stats,
    pub cost: Stats,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SkillData {
    pub id: String,
    pub types: Vec<String>,
    pub cast_time_ms: Option<u32>,
    pub levels: Vec<SkillLevel>,
    pub cite: CiteId,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SkillLevel {
    pub level: u32,
    pub stats: Stats,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ModGen {
    Prefix,
    Suffix,
    Implicit,
    Unique,
    Other,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Mod {
    pub id: String,
    pub group: String,
    pub domain: String,
    pub r#gen: ModGen,
    pub tier: Option<u32>,
    pub ilvl: u32,
    pub stats: Vec<ModStat>,
    pub cite: CiteId,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ModStat {
    pub stat_id: String,
    pub min: f64,
    pub max: f64,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum PassiveKind {
    Normal,
    Notable,
    Keystone,
    JewelSocket,
    ClassStart,
    AscendancyStart,
    Attribute,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Passive {
    pub hash: u32,
    pub name: String,
    pub kind: PassiveKind,
    pub stats: Stats,
    pub edges: Vec<u32>,
    pub ascendancy: Option<String>,
    pub cite: CiteId,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Unique {
    pub id: String,
    pub name: String,
    pub base: String,
    pub stats: Vec<ModStat>,
    pub drop: DropInfo,
    pub cite: CiteId,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DropInfo {
    pub monsters: Vec<String>,
    pub areas: Vec<String>,
    pub restricted: bool,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Base {
    pub id: String,
    pub class: String,
    pub implicit_stats: Stats,
    /// Base properties from RePoE base_items: attack time, damage, crit, armour/evasion/ES.
    pub properties: Stats,
    pub requirements: Requirements,
    pub cite: CiteId,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Requirements {
    pub level: u32,
    pub str: u32,
    pub dex: u32,
    pub int: u32,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Class {
    pub id: String,
    pub name: String,
    pub start_node: u32,
    pub ascendancies: Vec<String>,
    pub cite: CiteId,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PointBudget {
    pub level: u32,
    pub passive_points: u32,
    pub ascendancy_points: u32,
    pub weapon_set_points: u32,
    pub cite: CiteId,
}

/// RePoE stat-description entry, English only. `conditions`, `formats` and
/// `index_handlers` in each line have one element per id, in `ids` order.
#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StatTranslation {
    pub ids: Vec<String>,
    pub hidden: bool,
    pub source_file: String,
    pub lines: Vec<TranslationLine>,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TranslationLine {
    pub conditions: Vec<StatCondition>,
    pub formats: Vec<StatFormat>,
    pub index_handlers: Vec<Vec<String>>,
    pub text: String,
    pub reminder_text: Option<String>,
    pub is_markup: bool,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StatCondition {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub negated: bool,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StatFormat {
    #[serde(rename = "#")]
    Hash,
    #[serde(rename = "+#")]
    PlusHash,
    #[serde(rename = "ignore")]
    Ignore,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MonsterStats {
    pub life: f64,
    pub armour: f64,
    pub evasion: f64,
    pub accuracy: f64,
    pub physical_damage: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{load_json, to_canonical_json};

    const JSON: &str = r#"{
  "schema_version": 1,
  "game_version": "0.3.0",
  "built_from": [
    {"kind": "repoe", "repo_or_url": "https://example.invalid/repoe", "ref": "abc123",
     "path": "gems.json", "key": "Fireball", "fetched_at": null}
  ],
  "gems": {"Fireball": {"id": "Fireball", "name": "Fireball", "tags": ["fire"], "kind": "active",
    "levels": [{"level": 1, "stats": {"damage": 1.5, "area": 2.0}, "cost": {"mana": 10.0}}],
    "cite": "repoe@abc123:gems.json#Fireball"}},
  "skills": {"Fireball": {"id": "Fireball", "types": ["spell"], "cast_time_ms": 800,
    "levels": [{"level": 1, "stats": {"damage": 1.5}}],
    "cite": "repoe@abc123:skills.json#Fireball"}},
  "mods": {"FireResist1": {"id": "FireResist1", "group": "FireResist", "domain": "item",
    "gen": "suffix", "tier": 1, "ilvl": 1,
    "stats": [{"stat_id": "fire_resist", "min": 6.0, "max": 10.0}],
    "cite": "repoe@abc123:mods.json#FireResist1"}},
  "passives": {"4294967295": {"hash": 4294967295, "name": "Keystone", "kind": "jewel_socket",
    "stats": {"life": 5.0}, "edges": [1, 2], "ascendancy": null,
    "cite": "ggg_tree@v1:tree.json#4294967295"}},
  "uniques": {"Zalatl": {"id": "Zalatl", "name": "Zalatl", "base": "Ring",
    "stats": [{"stat_id": "life", "min": 1.0, "max": 2.0}],
    "drop": {"monsters": ["Boss"], "areas": ["Act1"], "restricted": false},
    "cite": "repoe@abc123:uniques.json#Zalatl"}},
  "bases": {"Ring": {"id": "Ring", "class": "ring", "implicit_stats": {"life": 2.0}, "properties": {"attack_time": 1.2},
    "requirements": {"level": 1, "str": 0, "dex": 0, "int": 0},
    "cite": "repoe@abc123:bases.json#Ring"}},
  "classes": {"Witch": {"id": "Witch", "name": "Witch", "start_node": 4294967294,
    "ascendancies": ["Infernalist"], "cite": "repoe@abc123:classes.json#Witch"}},
  "point_budget": {"level": 100, "passive_points": 123, "ascendancy_points": 8,
    "weapon_set_points": 24, "cite": "repoe@abc123:budget.json#budget"},
  "stat_translations": [{"ids": ["life"], "hidden": false, "source_file": "stat_descriptions.json",
    "lines": [{"conditions": [{"min": 1, "max": null, "negated": false}], "formats": ["+#"],
      "index_handlers": [[]], "text": "{0} to life", "reminder_text": null, "is_markup": false}]}],
  "monsters": {"1": {"life": 100.0, "armour": 1.0, "evasion": 2.0, "accuracy": 3.0,
    "physical_damage": 9.15999984741211},
    "10": {"life": 110.0, "armour": 1.0, "evasion": 2.0, "accuracy": 3.0, "physical_damage": 1.0},
    "2": {"life": 102.0, "armour": 1.0, "evasion": 2.0, "accuracy": 3.0, "physical_damage": 1.0}}
}"#;

    fn load() -> Snapshot {
        load_json(JSON.as_bytes()).unwrap()
    }

    #[test]
    fn snapshot_roundtrip() {
        let a = load();
        let out = to_canonical_json(&a).unwrap();
        let b: Snapshot = load_json(out.as_bytes()).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.schema_version(), 1);
    }

    #[test]
    fn float_exact() {
        let a = load();
        let b: Snapshot = load_json(to_canonical_json(&a).unwrap().as_bytes()).unwrap();
        assert!(b.monsters[&1].physical_damage == 9.15999984741211);
    }

    #[test]
    fn passive_hash_keys() {
        let a = load();
        assert!(a.passives.contains_key(&u32::MAX));
    }

    #[test]
    fn multi_stat_translation() {
        let json = r##"{"ids": ["a", "b"], "hidden": true, "source_file": "x.json",
            "lines": [{"conditions": [{"min": 1.0, "max": null, "negated": false},
                {"min": null, "max": null, "negated": true}],
              "formats": ["#", "ignore"], "index_handlers": [["divide_by_one_hundred"], []],
              "text": "{0} a", "reminder_text": "r", "is_markup": false}]}"##;
        let t: StatTranslation = serde_json::from_str(json).unwrap();
        assert_eq!(t.ids.len(), 2);
        let line = &t.lines[0];
        assert_eq!(line.conditions.len(), 2);
        assert_eq!(line.formats, [StatFormat::Hash, StatFormat::Ignore]);
        assert_eq!(
            line.index_handlers,
            [vec!["divide_by_one_hundred".to_string()], vec![]]
        );
        let back: StatTranslation = serde_json::from_str(&to_canonical_json(&t).unwrap()).unwrap();
        assert_eq!(t, back);
        let plus: StatFormat = serde_json::from_str(r#""+#""#).unwrap();
        assert_eq!(plus, StatFormat::PlusHash);
    }

    #[test]
    fn deterministic_bytes() {
        let a = load();
        let s1 = to_canonical_json(&a).unwrap();
        assert_eq!(s1, to_canonical_json(&a).unwrap());

        // Check the raw text: parsing into serde_json::Value would re-sort keys and hide regressions.
        let at = |from: usize, needle: &str| {
            from + s1[from..]
                .find(needle)
                .unwrap_or_else(|| panic!("missing {needle}"))
        };

        // Struct fields keep declaration order (not alphabetical); this documents the contract.
        let mut pos = 0;
        for key in [
            "schema_version",
            "game_version",
            "built_from",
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
            pos = at(pos, &format!("\n  \"{key}\":")) + 1;
        }

        // Map keys are sorted: string-keyed nested map (input order was damage, area).
        let g = at(0, "\"gems\"");
        assert!(at(g, "\"area\"") < at(g, "\"damage\""));

        // Integer-keyed map is in numeric order (input order was 1, 10, 2).
        let m = at(0, "\"monsters\": {");
        let (k1, k2, k10) = (at(m, "\"1\": {"), at(m, "\"2\": {"), at(m, "\"10\": {"));
        assert!(k1 < k2 && k2 < k10);
    }
}
