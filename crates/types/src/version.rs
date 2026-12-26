//! Schema versioning: every on-disk contract carries `schema_version`, checked before deserializing.

use serde::Serialize;
use serde::de::DeserializeOwned;

/// The schema version this build reads and writes.
pub const SCHEMA_VERSION: u32 = 1;

/// A contract type that carries its own `schema_version`.
pub trait Versioned {
    fn schema_version(&self) -> u32;
}

/// Why a versioned document failed to load.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("parse error: {0}")]
    Parse(String),
    #[error("missing schema_version")]
    MissingSchemaVersion,
    #[error("unsupported schema_version {found} (this build supports {supported})")]
    UnsupportedSchemaVersion { found: u32, supported: u32 },
    #[error("non-finite number at {path}")]
    NonFinite { path: String },
}

fn check_version(found: Option<u64>, present: bool) -> Result<(), LoadError> {
    if !present {
        return Err(LoadError::MissingSchemaVersion);
    }
    let found = found.and_then(|v| u32::try_from(v).ok()).ok_or_else(|| {
        LoadError::Parse(format!(
            "schema_version must be an integer in u32 range (this build supports {SCHEMA_VERSION})"
        ))
    })?;
    if found != SCHEMA_VERSION {
        return Err(LoadError::UnsupportedSchemaVersion {
            found,
            supported: SCHEMA_VERSION,
        });
    }
    Ok(())
}

/// Parse JSON, check `schema_version`, and only then deserialize `T`.
pub fn load_json<T: DeserializeOwned + Versioned>(bytes: &[u8]) -> Result<T, LoadError> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| LoadError::Parse(e.to_string()))?;
    let field = value.get("schema_version");
    check_version(field.and_then(serde_json::Value::as_u64), field.is_some())?;
    serde_json::from_value(value).map_err(|e| LoadError::Parse(e.to_string()))
}

/// Parse TOML, check `schema_version`, and only then deserialize `T`.
pub fn load_toml<T: DeserializeOwned + Versioned>(text: &str) -> Result<T, LoadError> {
    let value: toml::Value =
        toml::from_str(text).map_err(|e: toml::de::Error| LoadError::Parse(e.to_string()))?;
    let field = value.get("schema_version");
    check_version(
        field
            .and_then(toml::Value::as_integer)
            .and_then(|i| u64::try_from(i).ok()),
        field.is_some(),
    )?;
    value
        .try_into()
        .map_err(|e: toml::de::Error| LoadError::Parse(e.to_string()))
}

/// Pretty-printed JSON with a trailing newline, for stable committed output. Fails on NaN or
/// infinite numbers (all contract numbers are finite) instead of writing `null`.
pub fn to_canonical_json<T: Serialize>(v: &T) -> Result<String, LoadError> {
    if let Some(path) = crate::finite::first_non_finite(v).map_err(LoadError::Parse)? {
        return Err(LoadError::NonFinite { path });
    }
    let mut s = serde_json::to_string_pretty(v).map_err(|e| LoadError::Parse(e.to_string()))?;
    s.push('\n');
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    #[serde(deny_unknown_fields)]
    struct Probe {
        schema_version: u32,
        x: f64,
    }

    impl Versioned for Probe {
        fn schema_version(&self) -> u32 {
            self.schema_version
        }
    }

    #[test]
    fn loads_current_version() {
        let p: Probe = load_json(br#"{"schema_version":1,"x":2.5}"#).unwrap();
        assert_eq!(
            p,
            Probe {
                schema_version: 1,
                x: 2.5
            }
        );
        assert_eq!(p.schema_version(), SCHEMA_VERSION);
    }

    #[test]
    fn rejects_future_version() {
        let err = load_json::<Probe>(br#"{"schema_version":999,"x":1}"#).unwrap_err();
        assert!(matches!(
            err,
            LoadError::UnsupportedSchemaVersion {
                found: 999,
                supported: 1
            }
        ));
        let msg = err.to_string();
        assert!(msg.contains("999") && msg.contains('1'), "{msg}");
        assert_eq!(
            msg,
            "unsupported schema_version 999 (this build supports 1)"
        );
    }

    #[test]
    fn rejects_out_of_range_or_non_integer_version() {
        for doc in [
            r#"{"schema_version":5000000000,"x":1}"#,
            r#"{"schema_version":1.5,"x":1}"#,
        ] {
            let err = load_json::<Probe>(doc.as_bytes()).unwrap_err();
            assert_eq!(
                err.to_string(),
                "parse error: schema_version must be an integer in u32 range (this build supports 1)",
                "{doc}"
            );
        }
    }

    #[test]
    fn rejects_missing_version() {
        let err = load_json::<Probe>(br#"{"x":1}"#).unwrap_err();
        assert!(matches!(err, LoadError::MissingSchemaVersion));
    }

    #[test]
    fn rejects_unknown_field() {
        let err = load_json::<Probe>(br#"{"schema_version":1,"x":1,"y":2}"#).unwrap_err();
        assert!(matches!(err, LoadError::Parse(_)));
    }

    #[test]
    fn toml_same_rules() {
        let p: Probe = load_toml("schema_version = 1\nx = 2.5\n").unwrap();
        assert_eq!(
            p,
            Probe {
                schema_version: 1,
                x: 2.5
            }
        );

        let err = load_toml::<Probe>("schema_version = 999\nx = 1.0\n").unwrap_err();
        assert!(matches!(
            err,
            LoadError::UnsupportedSchemaVersion {
                found: 999,
                supported: 1
            }
        ));

        let err = load_toml::<Probe>("x = 1.0\n").unwrap_err();
        assert!(matches!(err, LoadError::MissingSchemaVersion));

        let err = load_toml::<Probe>("schema_version = 1\nx = 1.0\ny = 2\n").unwrap_err();
        assert!(matches!(err, LoadError::Parse(_)));
    }

    #[derive(Serialize)]
    struct Inner {
        value: f64,
    }

    #[derive(Serialize)]
    struct Outer {
        problems: std::collections::BTreeMap<String, Inner>,
        list: Vec<f64>,
    }

    #[test]
    fn canonical_rejects_non_finite() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let v = Outer {
                problems: [
                    ("P1".to_string(), Inner { value: 1.0 }),
                    ("P3".to_string(), Inner { value: bad }),
                ]
                .into(),
                list: vec![],
            };
            let err = to_canonical_json(&v).unwrap_err();
            assert!(
                matches!(&err, LoadError::NonFinite { path } if path == "problems.P3.value"),
                "{err:?}"
            );
        }
        let v = Outer {
            problems: Default::default(),
            list: vec![1.0, f64::NAN],
        };
        let err = to_canonical_json(&v).unwrap_err();
        assert!(
            matches!(&err, LoadError::NonFinite { path } if path == "list[1]"),
            "{err:?}"
        );
        assert!(to_canonical_json(&Inner { value: f64::MAX }).is_ok());
    }

    #[test]
    fn canonical_is_stable() {
        let p = Probe {
            schema_version: 1,
            x: 2.5,
        };
        let a = to_canonical_json(&p).unwrap();
        let b = to_canonical_json(&p).unwrap();
        assert_eq!(a, b);
        assert!(a.ends_with('\n'));
        assert!(a.contains("\n  \"schema_version\": 1"));
    }
}
