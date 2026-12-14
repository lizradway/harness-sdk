//! Snapshot types shared by agent and multi-agent snapshots.

use serde::{Deserialize, Serialize};

use super::json::JsonObject;

/// The current snapshot schema version (`SNAPSHOT_SCHEMA_VERSION`).
pub const SNAPSHOT_SCHEMA_VERSION: &str = "1.0";

/// The context a snapshot belongs to (`Scope`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum Scope {
    /// An agent, `"agent"`.
    Agent,
    /// A multi-agent orchestrator, `"multiAgent"`.
    MultiAgent,
}

/// A point-in-time capture of agent or orchestrator state (`Snapshot`).
///
/// Written in camelCase. The snake_case aliases read snapshots from strands-py, which writes
/// `schema_version`, `created_at` and `app_data` ([#6804](https://github.com/strands-agents/harness-sdk/issues/6804)).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Snapshot {
    /// The context the snapshot belongs to.
    pub scope: Scope,
    /// Schema version, for forward compatibility.
    #[serde(alias = "schema_version")]
    pub schema_version: String,
    /// ISO 8601 creation time in UTC with milliseconds, such as `2026-11-11T12:00:00.000Z`.
    #[serde(alias = "created_at")]
    pub created_at: String,
    /// Framework-owned state.
    pub data: JsonObject,
    /// Application-owned data. Strands never reads or modifies it.
    #[serde(alias = "app_data")]
    pub app_data: JsonObject,
}

impl Snapshot {
    /// Creates a snapshot at the current schema version with empty app data.
    pub fn new(scope: Scope, created_at: impl Into<String>, data: JsonObject) -> Self {
        Self {
            scope,
            schema_version: SNAPSHOT_SCHEMA_VERSION.to_owned(),
            created_at: created_at.into(),
            data,
            app_data: JsonObject::new(),
        }
    }

    /// Sets the application-owned data.
    #[must_use]
    pub fn with_app_data(mut self, app_data: JsonObject) -> Self {
        self.app_data = app_data;
        self
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn snapshot_serializes_in_ts_key_order() {
        let mut data = JsonObject::new();
        data.insert("messages".into(), json!([]));
        let snapshot = Snapshot::new(Scope::Agent, "2026-11-11T12:00:00.000Z", data)
            .with_app_data(json!({"k": 1}).as_object().unwrap().clone());
        assert_eq!(
            serde_json::to_string(&snapshot).unwrap(),
            r#"{"scope":"agent","schemaVersion":"1.0","createdAt":"2026-11-11T12:00:00.000Z","data":{"messages":[]},"appData":{"k":1}}"#
        );
    }

    #[test]
    fn multi_agent_scope_uses_camel_case() {
        assert_eq!(serde_json::to_value(Scope::MultiAgent).unwrap(), json!("multiAgent"));
    }

    /// A snapshot written by strands-py loads here, so a session is portable between the two
    /// ([#6804](https://github.com/strands-agents/harness-sdk/issues/6804)).
    #[test]
    fn deserializes_the_snake_case_envelope_strands_py_writes() {
        let written_by_python = r#"{"scope":"agent","schema_version":"1.0","created_at":"2026-11-11T12:00:00.000Z","data":{"messages":[]},"app_data":{"k":1}}"#;
        let snapshot: Snapshot = serde_json::from_str(written_by_python).unwrap();
        assert_eq!(snapshot.scope, Scope::Agent);
        assert_eq!(snapshot.schema_version, SNAPSHOT_SCHEMA_VERSION);
        assert_eq!(snapshot.created_at, "2026-11-11T12:00:00.000Z");
        assert_eq!(snapshot.app_data, json!({"k": 1}).as_object().unwrap().clone());
    }
}
