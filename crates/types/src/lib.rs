//! Contract types and schema generation; owner: contract PRs

pub mod provenance;
pub mod version;

pub use provenance::{CiteId, Source, SourceKind};
pub use version::{LoadError, SCHEMA_VERSION, Versioned, load_json, load_toml, to_canonical_json};
