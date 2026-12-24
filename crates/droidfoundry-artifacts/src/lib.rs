//! Artifact storage and metadata management.
//!
//! Large binary content (screenshots, videos, logs) is stored on the
//! filesystem. This crate manages the storage layout and metadata.

use droidfoundry_domain::artifact::{Artifact, ArtifactMetadata, ArtifactType};
use droidfoundry_domain::error::DomainError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Configuration for artifact storage.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ArtifactStoreConfig {
    /// Base directory for all artifacts.
    pub base_path: PathBuf,
    /// Maximum total size in bytes before cleanup is triggered.
    pub max_total_bytes: u64,
}

impl Default for ArtifactStoreConfig {
    fn default() -> Self {
        Self {
            base_path: default_artifact_path(),
            max_total_bytes: 1_073_741_824,
        }
    }
}

fn default_artifact_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var("LOCALAPPDATA")
            .map(|p| PathBuf::from(p).join("DroidFoundry").join("artifacts"))
            .unwrap_or_else(|_| PathBuf::from("artifacts"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("XDG_DATA_HOME")
            .map(|p| PathBuf::from(p).join("droidfoundry").join("artifacts"))
            .unwrap_or_else(|_| {
                std::env::var("HOME")
                    .map(|h| {
                        PathBuf::from(h)
                            .join(".local")
                            .join("share")
                            .join("droidfoundry")
                            .join("artifacts")
                    })
                    .unwrap_or_else(|_| PathBuf::from("artifacts"))
            })
    }
}

/// In-memory + filesystem artifact store.
///
/// Metadata is kept in a `BTreeMap` keyed by artifact ID.
/// Large files are stored under `<base>/<artifact_type>/<id>` on disk.
pub struct ArtifactStore {
    pub config: ArtifactStoreConfig,
    metadata: std::sync::Mutex<BTreeMap<String, ArtifactMetadata>>,
}

impl std::fmt::Debug for ArtifactStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArtifactStore").finish()
    }
}

impl ArtifactStore {
    pub fn new(config: ArtifactStoreConfig) -> Self {
        Self {
            config,
            metadata: std::sync::Mutex::new(BTreeMap::new()),
        }
    }

    pub fn with_default_config() -> Result<Self, DomainError> {
        Ok(Self::new(ArtifactStoreConfig::default()))
    }

    /// Register an artifact that has already been written to disk.
    ///
    /// # Errors
    /// Returns `DomainError::ResourceExhausted` if the artifact directory
    /// does not exist and could not be created.
    pub fn register(
        &self,
        artifact_type: ArtifactType,
        file_path: &Path,
        job_id: Option<&str>,
        serial: Option<&str>,
        description: Option<&str>,
    ) -> Result<ArtifactMetadata, DomainError> {
        let id = Uuid::new_v4().to_string();

        // Ensure the type-specific subdirectory exists
        let type_dir = self
            .config
            .base_path
            .join(artifact_type_dir_name(&artifact_type));
        std::fs::create_dir_all(&type_dir).map_err(|e| {
            DomainError::ResourceExhausted(format!("cannot create artifact dir: {}", e))
        })?;

        let metadata = ArtifactMetadata {
            id: id.clone(),
            artifact_type,
            path: file_path.to_path_buf(),
            size_bytes: std::fs::metadata(file_path).map(|m| m.len()).unwrap_or(0),
            created_at: chrono::Utc::now(),
            job_id: job_id.map(|s| s.to_string()),
            serial: serial.map(|s| s.to_string()),
            session_id: None,
            description: description.map(|s| s.to_string()),
        };

        self.metadata.lock().unwrap().insert(id, metadata.clone());

        Ok(metadata)
    }

    /// List all registered artifacts, optionally filtered by type.
    pub fn list(&self, artifact_type: Option<ArtifactType>) -> Vec<ArtifactMetadata> {
        let map = self.metadata.lock().unwrap();
        map.values()
            .filter(|m| artifact_type.is_none_or(|t| t == m.artifact_type))
            .cloned()
            .collect()
    }

    /// Get metadata for a specific artifact.
    pub fn get(&self, artifact_id: &str) -> Option<ArtifactMetadata> {
        self.metadata.lock().unwrap().get(artifact_id).cloned()
    }

    /// Remove an artifact and its file from disk.
    pub fn remove(&self, artifact_id: &str) -> Result<Option<PathBuf>, DomainError> {
        let mut map = self.metadata.lock().unwrap();
        if let Some(meta) = map.remove(artifact_id) {
            let _ = std::fs::remove_file(&meta.path); // best-effort
            Ok(Some(meta.path))
        } else {
            Ok(None)
        }
    }

    /// Compute total size of all registered artifacts.
    pub fn total_size_bytes(&self) -> u64 {
        self.metadata
            .lock()
            .unwrap()
            .values()
            .map(|m| m.size_bytes)
            .sum()
    }

    /// Base path for a new artifact file of a given type.
    pub fn path_for_type(&self, artifact_type: ArtifactType) -> PathBuf {
        self.config
            .base_path
            .join(artifact_type_dir_name(&artifact_type))
    }
}

impl Default for ArtifactStore {
    fn default() -> Self {
        Self::new(ArtifactStoreConfig::default())
    }
}

/// Return the directory name for a given artifact type.
pub fn artifact_type_dir_name(artifact_type: &ArtifactType) -> &'static str {
    match artifact_type {
        ArtifactType::Screenshot => "screenshots",
        ArtifactType::Video => "videos",
        ArtifactType::Logcat => "logcat",
        ArtifactType::TestReport => "test-reports",
        ArtifactType::CrashReport => "crash-reports",
        ArtifactType::UiHierarchy => "ui-hierarchy",
        ArtifactType::Benchmark => "benchmarks",
        ArtifactType::DiagnosticBundle => "diagnostic-bundles",
        ArtifactType::AppMetadata => "app-metadata",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_artifact_type_dir_names() {
        assert_eq!(
            artifact_type_dir_name(&ArtifactType::Screenshot),
            "screenshots"
        );
        assert_eq!(
            artifact_type_dir_name(&ArtifactType::TestReport),
            "test-reports"
        );
        assert_eq!(artifact_type_dir_name(&ArtifactType::Logcat), "logcat");
    }

    #[test]
    fn test_artifact_type_display() {
        assert_eq!(artifact_type_dir_name(&ArtifactType::Video), "videos");
    }

    #[test]
    fn test_default_artifact_path() {
        let p = default_artifact_path();
        assert!(!p.as_os_str().is_empty());
    }

    #[test]
    fn test_artifact_store_register_and_list() {
        let dir = tempfile::tempdir().unwrap();
        let store = ArtifactStore::new(ArtifactStoreConfig {
            base_path: dir.path().to_path_buf(),
            max_total_bytes: 1024,
        });

        // Create a dummy file
        let file = dir.path().join("test_screenshot.png");
        std::fs::write(&file, b"fake-png-data").unwrap();

        let meta = store
            .register(
                ArtifactType::Screenshot,
                &file,
                Some("job-1"),
                Some("emulator-5554"),
                Some("test screenshot"),
            )
            .unwrap();

        assert!(!meta.id.is_empty());
        assert_eq!(meta.size_bytes, 13);
        assert_eq!(meta.job_id.as_deref(), Some("job-1"));

        let list = store.list(None);
        assert_eq!(list.len(), 1);

        let fetched = store.get(&meta.id).unwrap();
        assert_eq!(fetched.artifact_type, ArtifactType::Screenshot);
    }

    #[test]
    fn test_artifact_store_remove() {
        let dir = tempfile::tempdir().unwrap();
        let store = ArtifactStore::new(ArtifactStoreConfig {
            base_path: dir.path().to_path_buf(),
            max_total_bytes: 1024,
        });

        let file = dir.path().join("to_remove.png");
        std::fs::write(&file, b"data").unwrap();

        let meta = store
            .register(ArtifactType::Screenshot, &file, None, None, None)
            .unwrap();

        let removed = store.remove(&meta.id).unwrap();
        assert!(removed.is_some());
        assert!(!file.exists(), "file should have been deleted");
        assert!(store.get(&meta.id).is_none());
    }

    #[test]
    fn test_artifact_store_total_size() {
        let dir = tempfile::tempdir().unwrap();
        let store = ArtifactStore::new(ArtifactStoreConfig {
            base_path: dir.path().to_path_buf(),
            max_total_bytes: 1024,
        });

        let f1 = dir.path().join("a.png");
        std::fs::write(&f1, b"12345").unwrap();
        store
            .register(ArtifactType::Screenshot, &f1, None, None, None)
            .unwrap();

        let f2 = dir.path().join("b.png");
        std::fs::write(&f2, b"1234567890").unwrap();
        store
            .register(ArtifactType::Screenshot, &f2, None, None, None)
            .unwrap();

        assert_eq!(store.total_size_bytes(), 15);
    }

    #[test]
    fn test_artifact_store_filter_by_type() {
        let dir = tempfile::tempdir().unwrap();
        let store = ArtifactStore::new(ArtifactStoreConfig {
            base_path: dir.path().to_path_buf(),
            max_total_bytes: 1024,
        });

        let f1 = dir.path().join("log.txt");
        std::fs::write(&f1, b"log").unwrap();
        store
            .register(ArtifactType::Logcat, &f1, None, None, None)
            .unwrap();

        let f2 = dir.path().join("shot.png");
        std::fs::write(&f2, b"png").unwrap();
        store
            .register(ArtifactType::Screenshot, &f2, None, None, None)
            .unwrap();

        assert_eq!(store.list(Some(ArtifactType::Logcat)).len(), 1);
        assert_eq!(store.list(Some(ArtifactType::Screenshot)).len(), 1);
        assert_eq!(store.list(None).len(), 2);
    }
}
