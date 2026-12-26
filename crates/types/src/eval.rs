//! Evaluation: the evaluator's output, with full breakdowns, coverage, and the evidence handed to the explainer.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::build::ConfigRef;
use crate::provenance::CiteId;
use crate::version::Versioned;

/// The eight problems an evaluation answers, serialized as `P1`..`P8`.
#[derive(
    Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
pub enum ProblemId {
    #[serde(rename = "P1")]
    RunsAtAll,
    #[serde(rename = "P2")]
    Resistances,
    #[serde(rename = "P3")]
    MaxHit,
    #[serde(rename = "P4")]
    Pool,
    #[serde(rename = "P5")]
    BossDps,
    #[serde(rename = "P6")]
    ClearT15,
    #[serde(rename = "P7")]
    Recovery,
    #[serde(rename = "P8")]
    Ailments,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Evaluation {
    pub schema_version: u32,
    pub build_id: String,
    /// The snapshot's `game_version`.
    pub snapshot: String,
    pub config: ConfigRef,
    pub coverage: Coverage,
    pub problems: BTreeMap<ProblemId, ProblemResult>,
    pub numbers: BTreeMap<String, Number>,
}

impl Versioned for Evaluation {
    fn schema_version(&self) -> u32 {
        self.schema_version
    }
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProblemKind {
    Gate,
    Objective,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ProblemResult {
    pub value: f64,
    pub threshold: Option<f64>,
    pub pass: Option<bool>,
    pub kind: ProblemKind,
    pub breakdown: Breakdown,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Number {
    pub value: f64,
    pub unit: String,
    pub breakdown: Breakdown,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Breakdown {
    pub label: String,
    pub formula: String,
    pub value: f64,
    pub inputs: Vec<Input>,
    pub children: Vec<Breakdown>,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub name: String,
    pub value: f64,
    pub cite: Option<CiteId>,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Ok,
    CantEvaluate,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    pub ratio: f64,
    pub unsupported: Vec<Unsupported>,
    pub verdict: Verdict,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Unsupported {
    pub stat_id: String,
    pub text: String,
    pub source_slot: String,
    pub matters: bool,
}

/// The numbers the explainer may cite; anything else it states is rejected.
#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub numbers: Vec<EvidenceNumber>,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EvidenceNumber {
    pub value: f64,
    pub display: String,
    pub cite_ids: Vec<CiteId>,
    pub path: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cite(s: &str) -> CiteId {
        serde_json::from_str(&format!("\"{s}\"")).unwrap()
    }

    #[test]
    fn problem_id_codes() {
        assert_eq!(
            serde_json::to_string(&ProblemId::BossDps).unwrap(),
            "\"P5\""
        );
        assert_eq!(
            serde_json::to_string(&ProblemId::ClearT15).unwrap(),
            "\"P6\""
        );
    }

    #[test]
    fn breakdown_nested_roundtrip() {
        let leaf = Breakdown {
            label: "leaf".into(),
            formula: "a * b".into(),
            value: 6.0,
            inputs: vec![Input {
                name: "a".into(),
                value: 2.0,
                cite: Some(cite("repoe:x")),
            }],
            children: vec![],
        };
        let mid = Breakdown {
            label: "mid".into(),
            formula: "leaf + 1".into(),
            value: 7.0,
            inputs: vec![Input {
                name: "k".into(),
                value: 1.0,
                cite: None,
            }],
            children: vec![leaf],
        };
        let top = Breakdown {
            label: "top".into(),
            formula: "mid".into(),
            value: 7.0,
            inputs: vec![],
            children: vec![mid],
        };
        let s = serde_json::to_string(&top).unwrap();
        assert_eq!(serde_json::from_str::<Breakdown>(&s).unwrap(), top);
    }

    #[test]
    fn evaluation_roundtrip_with_problems() {
        let bd = |v: f64| Breakdown {
            label: "p".into(),
            formula: "x".into(),
            value: v,
            inputs: vec![],
            children: vec![],
        };
        let ev = Evaluation {
            schema_version: 1,
            build_id: "b".into(),
            snapshot: "1.0.1".into(),
            config: ConfigRef::StandardPinnacle,
            coverage: Coverage {
                ratio: 1.0,
                unsupported: vec![],
                verdict: Verdict::Ok,
            },
            problems: BTreeMap::from([
                (
                    ProblemId::BossDps,
                    ProblemResult {
                        value: 1234.5,
                        threshold: None,
                        pass: None,
                        kind: ProblemKind::Objective,
                        breakdown: bd(1234.5),
                    },
                ),
                (
                    ProblemId::MaxHit,
                    ProblemResult {
                        value: f64::MAX,
                        threshold: Some(5000.0),
                        pass: Some(true),
                        kind: ProblemKind::Gate,
                        breakdown: bd(f64::MAX),
                    },
                ),
            ]),
            numbers: BTreeMap::new(),
        };
        let json = crate::to_canonical_json(&ev).unwrap();
        assert!(json.contains("\"P5\"") && json.contains("\"P3\""), "{json}");
        let back: Evaluation = crate::load_json(json.as_bytes()).unwrap();
        assert_eq!(back, ev);
    }
}
