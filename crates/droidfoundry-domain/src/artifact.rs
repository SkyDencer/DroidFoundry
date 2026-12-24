//! Artifact domain model.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

/// Classification of stored artifacts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactType {
    Screenshot,
    Video,
    Logcat,
    TestReport,
    CrashReport,
    UiHierarchy,
    Benchmark,
    DiagnosticBundle,
    AppMetadata,
}

/// Metadata about a stored artifact. Large binary content is NOT stored here.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactMetadata {
    pub id: String,
    pub artifact_type: ArtifactType,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub created_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serial: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    pub description: Option<String>,
}

/// A reference to a stored artifact (used in IPC responses).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub id: String,
    pub artifact_type: ArtifactType,
    /// Absolute path to the artifact file on disk.
    pub path: PathBuf,
    pub created_at: DateTime<Utc>,
}

impl Artifact {
    pub fn new(artifact_type: ArtifactType, path: PathBuf) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            artifact_type,
            path,
            created_at: Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_artifact_new() {
        let art = Artifact::new(ArtifactType::Screenshot, PathBuf::from("/tmp/test.png"));
        assert!(!art.id.is_empty());
        assert_eq!(art.artifact_type, ArtifactType::Screenshot);
    }

    #[test]
    fn test_artifact_metadata_serde_roundtrip() {
        let meta = ArtifactMetadata {
            id: "test-id".into(),
            artifact_type: ArtifactType::TestReport,
            path: PathBuf::from("/tmp/report.json"),
            size_bytes: 1024,
            created_at: Utc::now(),
            job_id: Some("job-1".into()),
            serial: Some("emulator-5554".into()),
            session_id: None,
            description: Some("test".into()),
        };
        let json = serde_json::to_string(&meta).unwrap();
        let back: ArtifactMetadata = serde_json::from_str(&json).unwrap();
        assert_eq!(back.id, "test-id");
        assert_eq!(back.job_id.as_deref(), Some("job-1"));
    }
}
