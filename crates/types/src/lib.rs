//! Contract types and schema generation; owner: contract PRs

pub mod build;
pub mod provenance;
pub mod snapshot;
pub mod version;

pub use build::{
    Build, ConfigRef, CoreReason, CoreTest, Cost, GemRef, ItemMod, ItemSpec, JewelSlot, SkillGroup,
    SkillRole, SupportRef, Tree,
};
pub use provenance::{CiteId, Source, SourceKind};
pub use snapshot::{
    Base, DropInfo, Gem, GemKind, GemLevel, Mod, ModGen, ModStat, MonsterStats, Passive,
    PassiveKind, Requirements, SkillData, SkillLevel, Snapshot, StatTemplate, Stats, Unique,
};
pub use version::{LoadError, SCHEMA_VERSION, Versioned, load_json, load_toml, to_canonical_json};
