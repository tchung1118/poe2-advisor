//! Config: the fixed evaluation scenario (enemy model and allowed conditions).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::build::ConfigRef;
use crate::provenance::CiteId;

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub id: ConfigRef,
    pub level: u32,
    pub enemy: EnemyModel,
    pub allowed_conditions: Vec<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum BossKind {
    None,
    Boss,
    Pinnacle,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EnemyModel {
    pub name: String,
    pub monster_level: u32,
    pub is_boss: BossKind,
    pub params: BTreeMap<String, f64>,
    pub cites: Vec<CiteId>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip() {
        let c = Config {
            id: ConfigRef::StandardPinnacle,
            level: 90,
            enemy: EnemyModel {
                name: "Pinnacle".into(),
                monster_level: 84,
                is_boss: BossKind::Pinnacle,
                params: [("armour".to_string(), 1000.0)].into(),
                cites: vec![],
            },
            allowed_conditions: vec!["full_life".into()],
        };
        let s = serde_json::to_string(&c).unwrap();
        assert_eq!(serde_json::from_str::<Config>(&s).unwrap(), c);
    }
}
