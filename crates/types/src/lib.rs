//! Contract types and schema generation; owner: contract PRs

pub mod build;
pub mod config;
pub mod eval;
mod finite;
pub mod formats;
pub mod ops_types;
pub mod provenance;
pub mod schemas;
pub mod snapshot;
pub mod traits;
pub mod version;

pub use build::{
    Build, ConfigRef, CoreReason, CoreTest, Cost, GemRef, ItemMod, ItemSpec, JewelSlot, SkillGroup,
    SkillRole, SupportRef, Tree,
};
pub use config::{BossKind, Config, EnemyModel};
pub use eval::{
    Breakdown, Coverage, Evaluation, Evidence, EvidenceNumber, Input, Number, ProblemId,
    ProblemKind, ProblemResult, Unsupported, Verdict,
};
pub use formats::{Archetype, CoreUniqueMark, DefenceStyle, ExpectedValues, Override, RefBuild};
pub use ops_types::{
    CheckResult, CompareRequest, Comparison, Imported, Query, QueryKind, QueryResult, Status,
    SuggestRequest, Suggestion,
};
pub use provenance::{CiteId, Source, SourceKind};
pub use snapshot::{
    Base, Class, DropInfo, Gem, GemKind, GemLevel, Mod, ModGen, ModStat, MonsterStats, Passive,
    PassiveKind, PointBudget, Requirements, SkillData, SkillLevel, Snapshot, StatCondition,
    StatFormat, StatTranslation, Stats, TranslationLine, Unique,
};
pub use traits::{Engine, OpError, OpResult, Ops, WithEvidence};
pub use version::{LoadError, SCHEMA_VERSION, Versioned, load_json, load_toml, to_canonical_json};
