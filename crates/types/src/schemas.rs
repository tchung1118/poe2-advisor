//! JSON Schema generation for the contract types.

use schemars::schema_for;

use crate::{
    Build, CheckResult, Evaluation, Evidence, ExpectedValues, RefBuild, Snapshot, SuggestRequest,
    Suggestion, to_canonical_json,
};

macro_rules! entry {
    ($t:ty) => {
        (
            concat!(stringify!($t), ".schema.json"),
            to_canonical_json(&schema_for!($t)).expect("schemas contain no floats"),
        )
    };
}

/// (file name, canonical JSON) for every published contract schema.
pub fn all_schemas() -> Vec<(&'static str, String)> {
    vec![
        entry!(Snapshot),
        entry!(Build),
        entry!(Evaluation),
        entry!(Evidence),
        entry!(ExpectedValues),
        entry!(RefBuild),
        entry!(SuggestRequest),
        entry!(Suggestion),
        entry!(CheckResult),
    ]
}
