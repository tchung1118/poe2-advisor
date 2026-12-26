//! Request and result types for the `Ops` trait. Minimal; extended additively.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::build::{Build, ConfigRef};
use crate::eval::{Coverage, Evaluation, ProblemId};

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Status {
    pub snapshots: Vec<String>,
    pub current: Option<String>,
    pub synthetic: bool,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum QueryKind {
    Gem,
    Mod,
    Passive,
    Unique,
    Base,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Query {
    pub kind: QueryKind,
    pub text: String,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct QueryResult {
    pub items: Vec<serde_json::Value>,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Imported {
    pub build: Build,
    pub coverage: Coverage,
    pub unmatched: Vec<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct SuggestRequest {
    pub ascendancy: Option<String>,
    pub skill: Option<String>,
    pub time_budget_s: u32,
}

impl Default for SuggestRequest {
    fn default() -> Self {
        Self {
            ascendancy: None,
            skill: None,
            time_budget_s: 60,
        }
    }
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Suggestion {
    pub build: Build,
    pub evaluation: Evaluation,
    pub pob_code: String,
    pub report_md: String,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CompareRequest {
    pub a: Build,
    /// With `b = None`, compares build `a` on `snapshot_a` against `a` on
    /// `snapshot_b` (game versions; `None` means current).
    /// With `b = Some`, `a` is evaluated on `snapshot_a` and `b` on `snapshot_b`
    /// (`None` means current).
    pub b: Option<Build>,
    pub snapshot_a: Option<String>,
    pub snapshot_b: Option<String>,
    /// Overrides each build's own `Build.config` for both evaluations.
    pub config: ConfigRef,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    pub deltas: BTreeMap<ProblemId, f64>,
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CheckResult {
    pub pass: bool,
    pub uncited: Vec<String>,
}
