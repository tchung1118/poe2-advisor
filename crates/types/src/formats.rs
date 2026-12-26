//! On-disk file formats: PoB expected values and reference builds.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::build::{ConfigRef, SkillRole};
use crate::provenance::CiteId;
use crate::version::Versioned;

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ExpectedValues {
    pub schema_version: u32,
    pub build_id: String,
    pub pob_tag: String,
    pub config: ConfigRef,
    pub numbers: BTreeMap<String, f64>,
    pub overrides: Vec<Override>,
}

impl Versioned for ExpectedValues {
    fn schema_version(&self) -> u32 {
        self.schema_version
    }
}

impl ExpectedValues {
    /// The override value for `name` if one exists, otherwise the PoB number.
    pub fn effective(&self, name: &str) -> Option<f64> {
        self.overrides
            .iter()
            .find(|o| o.name == name)
            .map(|o| o.value)
            .or_else(|| self.numbers.get(name).copied())
    }
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Override {
    pub name: String,
    pub value: f64,
    pub reason: String,
    pub cite: CiteId,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Archetype {
    HitAttack,
    HitSpell,
    Dot,
    Trigger,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum DefenceStyle {
    LifeArmour,
    EsEvasion,
    Hybrid,
    Other,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RefBuild {
    pub schema_version: u32,
    pub id: String,
    pub pob_code: String,
    pub game_version: String,
    pub source_url: String,
    /// YYYY-MM-DD.
    pub collected: String,
    pub archetype: Archetype,
    pub defence_style: DefenceStyle,
    pub core_uniques: Vec<CoreUniqueMark>,
    pub roles: Option<BTreeMap<String, SkillRole>>,
}

impl Versioned for RefBuild {
    fn schema_version(&self) -> u32 {
        self.schema_version
    }
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CoreUniqueMark {
    pub id: String,
    pub reason: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::version::load_toml;

    #[test]
    fn ref_build_toml() {
        let t = r#"
schema_version = 1
id = "rb1"
pob_code = "eNqr"
game_version = "0.3.0"
source_url = "https://example.invalid/b"
collected = "2026-12-25"
archetype = "hit_spell"
defence_style = "es_evasion"
core_uniques = [{ id = "u1", reason = "defines build" }]
"#;
        let r: RefBuild = load_toml(t).unwrap();
        assert_eq!(r.archetype, Archetype::HitSpell);
        assert_eq!(r.defence_style, DefenceStyle::EsEvasion);
        assert_eq!(r.core_uniques.len(), 1);
        assert!(r.roles.is_none());
    }

    fn ev(over: Vec<Override>) -> ExpectedValues {
        ExpectedValues {
            schema_version: 1,
            build_id: "b".into(),
            pob_tag: "t".into(),
            config: ConfigRef::StandardPinnacle,
            numbers: [("bossing_dps".to_string(), 100.0)].into(),
            overrides: over,
        }
    }

    #[test]
    fn override_wins() {
        let o = Override {
            name: "bossing_dps".into(),
            value: 90.0,
            reason: "pob bug".into(),
            cite: serde_json::from_str("\"notes:x\"").unwrap(),
        };
        assert_eq!(ev(vec![o]).effective("bossing_dps"), Some(90.0));
        assert_eq!(ev(vec![]).effective("bossing_dps"), Some(100.0));
        assert_eq!(ev(vec![]).effective("missing"), None);
    }
}
