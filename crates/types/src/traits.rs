//! The engine and operations contracts that streams implement.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::build::{Build, ConfigRef};
use crate::config::Config;
use crate::eval::{Breakdown, Coverage, Evaluation, Evidence};
use crate::ops_types::{
    CheckResult, CompareRequest, Comparison, Imported, Query, QueryResult, Status, SuggestRequest,
    Suggestion,
};
use crate::snapshot::Snapshot;

/// Deterministic evaluation of a build against a snapshot and config.
pub trait Engine: Send + Sync {
    fn evaluate(&self, build: &Build, snapshot: &Snapshot, config: &Config) -> Evaluation;
}

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WithEvidence<T> {
    pub result: T,
    pub evidence: Evidence,
}

pub type OpResult<T> = Result<WithEvidence<T>, OpError>;

#[derive(thiserror::Error, Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum OpError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("invalid: {0}")]
    Invalid(String),
    #[error("cannot evaluate: coverage incomplete")]
    CantEvaluate(Coverage),
    #[error("unavailable: {0}")]
    Unavailable(String),
}

/// The operations surface shared by the CLI, MCP server and agents.
pub trait Ops: Send + Sync {
    fn status(&self) -> OpResult<Status>;
    fn query(&self, query: &Query) -> OpResult<QueryResult>;
    fn import(&self, pob_code: &str) -> OpResult<Imported>;
    /// `config` overrides `Build.config`.
    fn evaluate(&self, build: &Build, config: ConfigRef) -> OpResult<Evaluation>;
    /// `config` overrides `Build.config`.
    fn explain(&self, build: &Build, config: ConfigRef, number: &str) -> OpResult<Breakdown>;
    fn suggest(&self, request: &SuggestRequest) -> OpResult<Suggestion>;
    fn compare(&self, request: &CompareRequest) -> OpResult<Comparison>;
    fn check(&self, answer_md: &str, evidence: &Evidence) -> OpResult<CheckResult>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops_types::SuggestRequest;

    #[test]
    fn engine_is_object_safe() {
        let _: Option<&dyn Engine> = None;
    }

    #[test]
    fn ops_is_object_safe() {
        let _: Option<&dyn Ops> = None;
    }

    #[test]
    fn suggest_request_default_budget() {
        let r: SuggestRequest = serde_json::from_str("{}").unwrap();
        assert_eq!(r.time_budget_s, 60);
        assert_eq!(r.ascendancy, None);
        assert_eq!(r.skill, None);
    }

    #[test]
    fn compare_request_one_build_two_snapshots() {
        let json = r#"{
            "a": {"schema_version": 1, "id": "a", "name": "A", "game_version": "1.0.0",
              "class": "Witch", "ascendancy": "Infernalist", "level_target": 90,
              "tree": {"nodes": [], "ascendancy_nodes": [], "weapon_set_nodes": {}, "jewels": []},
              "skills": [], "gear": {}, "config": "standard:pinnacle",
              "provenance": [], "estimated_cost": null},
            "b": null, "snapshot_a": "1.0.0", "snapshot_b": "1.0.1",
            "config": "standard:pinnacle"}"#;
        let r: CompareRequest = serde_json::from_str(json).unwrap();
        assert_eq!(r.b, None);
        assert_eq!(r.snapshot_a.as_deref(), Some("1.0.0"));
        assert_eq!(r.snapshot_b.as_deref(), Some("1.0.1"));
    }

    #[test]
    fn op_error_roundtrip() {
        let errs = [
            OpError::CantEvaluate(Coverage {
                ratio: 0.5,
                unsupported: vec![],
                verdict: crate::eval::Verdict::CantEvaluate,
            }),
            OpError::NotFound("gem".into()),
            OpError::Invalid("bad".into()),
            OpError::Unavailable("pob".into()),
        ];
        for e in errs {
            let s = serde_json::to_string(&e).unwrap();
            assert_eq!(serde_json::from_str::<OpError>(&s).unwrap(), e);
        }
        let s = serde_json::to_string(&OpError::NotFound("x".into())).unwrap();
        assert_eq!(s, r#"{"not_found":"x"}"#);
        let s = serde_json::to_string(&OpError::CantEvaluate(Coverage {
            ratio: 0.0,
            unsupported: vec![],
            verdict: crate::eval::Verdict::CantEvaluate,
        }))
        .unwrap();
        assert!(s.starts_with(r#"{"cant_evaluate":"#), "{s}");
    }
}
