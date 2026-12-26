//! Build: a complete character build, the contract between the planner and the evaluator.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::provenance::CiteId;
use crate::version::Versioned;

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Build {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub game_version: String,
    pub class: String,
    pub ascendancy: String,
    pub level_target: u32,
    pub tree: Tree,
    pub skills: Vec<SkillGroup>,
    /// PoB2 slot name to item.
    pub gear: BTreeMap<String, ItemSpec>,
    pub config: ConfigRef,
    pub provenance: Vec<CiteId>,
    pub estimated_cost: Option<Cost>,
}

impl Versioned for Build {
    fn schema_version(&self) -> u32 {
        self.schema_version
    }
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tree {
    pub nodes: Vec<u32>,
    pub ascendancy_nodes: Vec<u32>,
    pub weapon_set_nodes: BTreeMap<u8, Vec<u32>>,
    pub jewels: Vec<JewelSlot>,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct JewelSlot {
    pub socket: u32,
    pub item: ItemSpec,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SkillRole {
    Boss,
    Clear,
    Both,
    Utility,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SkillGroup {
    pub role: SkillRole,
    pub gem: GemRef,
    pub supports: Vec<SupportRef>,
    pub weapon_set: Option<u8>,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GemRef {
    pub id: String,
    pub level: u32,
    pub quality: u32,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SupportRef {
    pub id: String,
    pub level: u32,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(tag = "rarity", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum ItemSpec {
    Unique {
        unique_id: String,
        /// The item's actual rolled values by stat id (each within the unique's min..max).
        #[serde(default)]
        rolls: BTreeMap<String, f64>,
        core: Option<CoreReason>,
    },
    Rare {
        base_id: String,
        mods: Vec<ItemMod>,
    },
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CoreReason {
    pub reason: String,
    pub test: CoreTest,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum CoreTest {
    GrantsMechanism,
    RemovalBreaks,
    Curated,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ItemMod {
    pub stat_id: String,
    pub value: f64,
    pub mod_id: Option<String>,
    pub tier: Option<u32>,
    pub core_mod: bool,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigRef {
    #[serde(rename = "standard:pinnacle")]
    StandardPinnacle,
    #[serde(rename = "standard:map_t15")]
    StandardMapT15,
}

/// Reserved for goal 2; nothing reads it.
#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Cost {
    pub divines: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn config_ref_strings() {
        for (v, s) in [
            (ConfigRef::StandardPinnacle, "\"standard:pinnacle\""),
            (ConfigRef::StandardMapT15, "\"standard:map_t15\""),
        ] {
            assert_eq!(serde_json::to_string(&v).unwrap(), s);
            assert_eq!(serde_json::from_str::<ConfigRef>(s).unwrap(), v);
        }
        assert!(serde_json::from_str::<ConfigRef>("\"standard:uber\"").is_err());
    }

    #[test]
    fn item_spec_tagged() {
        let i: ItemSpec =
            serde_json::from_str(r#"{"rarity":"unique","unique_id":"x","core":null}"#).unwrap();
        assert_eq!(
            i,
            ItemSpec::Unique {
                unique_id: "x".into(),
                core: None,
                rolls: BTreeMap::new()
            }
        );
    }

    #[test]
    fn item_spec_rejects_unknown_field_and_rarity() {
        let bad_field = r#"{"rarity":"unique","unique_id":"x","core":null,"extra":1}"#;
        assert!(serde_json::from_str::<ItemSpec>(bad_field).is_err());
        let bad_rare = r#"{"rarity":"rare","base_id":"b","mods":[],"extra":1}"#;
        assert!(serde_json::from_str::<ItemSpec>(bad_rare).is_err());
        let bad_rarity = r#"{"rarity":"magic","base_id":"b","mods":[]}"#;
        assert!(serde_json::from_str::<ItemSpec>(bad_rarity).is_err());
    }

    #[test]
    fn skill_role_snake_case() {
        assert_eq!(serde_json::to_string(&SkillRole::Boss).unwrap(), "\"boss\"");
        assert_eq!(
            serde_json::from_str::<SkillRole>("\"utility\"").unwrap(),
            SkillRole::Utility
        );
    }

    #[test]
    fn build_roundtrip() {
        let rare = ItemSpec::Rare {
            base_id: "base".into(),
            mods: vec![
                ItemMod {
                    stat_id: "life".into(),
                    value: 80.0,
                    mod_id: Some("m1".into()),
                    tier: Some(1),
                    core_mod: true,
                },
                ItemMod {
                    stat_id: "res".into(),
                    value: 30.5,
                    mod_id: None,
                    tier: None,
                    core_mod: false,
                },
            ],
        };
        let uniq = ItemSpec::Unique {
            unique_id: "u1".into(),
            rolls: [("life".to_string(), 1.5)].into(),
            core: Some(CoreReason {
                reason: "grants mechanism".into(),
                test: CoreTest::GrantsMechanism,
            }),
        };
        let b = Build {
            schema_version: 1,
            id: "b".into(),
            name: "B".into(),
            game_version: "0.3".into(),
            class: "Witch".into(),
            ascendancy: "Infernalist".into(),
            level_target: 90,
            tree: Tree {
                nodes: vec![1, 2],
                ascendancy_nodes: vec![3],
                weapon_set_nodes: BTreeMap::from([(1, vec![4])]),
                jewels: vec![JewelSlot {
                    socket: 5,
                    item: rare.clone(),
                }],
            },
            skills: vec![SkillGroup {
                role: SkillRole::Both,
                gem: GemRef {
                    id: "g".into(),
                    level: 20,
                    quality: 20,
                },
                supports: vec![SupportRef {
                    id: "s".into(),
                    level: 20,
                }],
                weapon_set: Some(1),
            }],
            gear: BTreeMap::from([("Helmet".into(), rare), ("Amulet".into(), uniq)]),
            config: ConfigRef::StandardPinnacle,
            provenance: vec![],
            estimated_cost: Some(Cost { divines: Some(2.0) }),
        };
        assert_eq!(b.schema_version(), 1);
        let j = serde_json::to_string(&b).unwrap();
        assert_eq!(serde_json::from_str::<Build>(&j).unwrap(), b);
    }
}
