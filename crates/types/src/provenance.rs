//! Provenance: where a datum came from, and the stable citation id derived from it.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Kind of upstream a [`Source`] points at.
#[derive(
    Serialize, Deserialize, JsonSchema, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum SourceKind {
    Repoe,
    GggTree,
    Wiki,
    Notes,
    Economy,
    Ladder,
    Ingame,
    AnswerKey,
    Fixture,
}

impl SourceKind {
    fn as_str(self) -> &'static str {
        match self {
            SourceKind::Repoe => "repoe",
            SourceKind::GggTree => "ggg_tree",
            SourceKind::Wiki => "wiki",
            SourceKind::Notes => "notes",
            SourceKind::Economy => "economy",
            SourceKind::Ladder => "ladder",
            SourceKind::Ingame => "ingame",
            SourceKind::AnswerKey => "answer_key",
            SourceKind::Fixture => "fixture",
        }
    }
}

/// A pinned reference to a piece of upstream data.
#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub kind: SourceKind,
    pub repo_or_url: String,
    #[serde(rename = "ref")]
    pub r#ref: String,
    pub path: String,
    pub key: String,
    pub fetched_at: Option<String>,
}

/// Citation id, formatted `{kind}@{ref}:{path}#{key}` with separators escaped.
#[derive(
    Serialize, Deserialize, JsonSchema, Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[serde(transparent)]
pub struct CiteId(String);

fn escape(s: &str) -> String {
    // `%` must be escaped first so later escapes are not double-escaped.
    s.replace('%', "%25")
        .replace('@', "%40")
        .replace(':', "%3A")
        .replace('#', "%23")
}

impl CiteId {
    pub fn from_source(source: &Source) -> CiteId {
        CiteId(format!(
            "{}@{}:{}#{}",
            source.kind.as_str(),
            escape(&source.r#ref),
            escape(&source.path),
            escape(&source.key)
        ))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CiteId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(key: &str) -> Source {
        Source {
            kind: SourceKind::Repoe,
            repo_or_url: "https://example.invalid/repoe".into(),
            r#ref: "abc123".into(),
            path: "mods.json".into(),
            key: key.into(),
            fetched_at: None,
        }
    }

    #[test]
    fn cite_format() {
        let id = CiteId::from_source(&src("FireResist1"));
        assert_eq!(id.as_str(), "repoe@abc123:mods.json#FireResist1");
        assert_eq!(id.to_string(), "repoe@abc123:mods.json#FireResist1");
    }

    #[test]
    fn cite_escapes_separators() {
        let id = CiteId::from_source(&src("a:b#c@d%e"));
        assert!(id.as_str().ends_with("#a%3Ab%23c%40d%25e"), "{id}");
    }

    #[test]
    fn cite_keeps_unicode() {
        let id = CiteId::from_source(&src("Zalatl's Ire Ü"));
        assert!(id.as_str().ends_with("#Zalatl's Ire Ü"), "{id}");
    }

    #[test]
    fn cite_distinct_for_distinct_keys() {
        let a = CiteId::from_source(&src("a#b"));
        let b = CiteId::from_source(&src("a%23b"));
        assert_ne!(a, b);
    }

    #[test]
    fn source_kind_snake_case() {
        assert_eq!(
            serde_json::to_string(&SourceKind::GggTree).unwrap(),
            "\"ggg_tree\""
        );
        assert_eq!(
            serde_json::to_string(&SourceKind::AnswerKey).unwrap(),
            "\"answer_key\""
        );
    }

    #[test]
    fn source_kind_serde_matches_as_str() {
        use SourceKind::*;
        for k in [
            Repoe, GggTree, Wiki, Notes, Economy, Ladder, Ingame, AnswerKey, Fixture,
        ] {
            assert_eq!(
                serde_json::to_string(&k).unwrap(),
                format!("\"{}\"", k.as_str())
            );
        }
    }

    #[test]
    fn cite_id_serde_roundtrip_escaped_and_unicode() {
        let id = CiteId::from_source(&src("a:b#c@d%e Ü \"q\""));
        let json = serde_json::to_string(&id).unwrap();
        let back: CiteId = serde_json::from_str(&json).unwrap();
        assert_eq!(back, id);
        assert!(back.as_str().contains("a%3Ab%23c%40d%25e Ü"), "{back}");
    }

    #[test]
    fn source_roundtrip() {
        let s = src("FireResist1");
        let json = serde_json::to_string(&s).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["ref"], "abc123");
        assert!(v.get("r#ref").is_none());
        let back: Source = serde_json::from_str(&json).unwrap();
        assert_eq!(back, s);
        let id = serde_json::to_string(&CiteId::from_source(&s)).unwrap();
        assert_eq!(id, "\"repoe@abc123:mods.json#FireResist1\"");
    }
}
