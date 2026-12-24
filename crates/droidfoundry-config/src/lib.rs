//! Configuration management with schema versioning and safe defaults.

use droidfoundry_domain::error::DomainError;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

/// The root configuration for DroidFoundry.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DroidFoundryConfig {
    /// Configuration schema version.
    pub schema_version: u32,
    /// Android SDK paths.
    pub sdk: SdkConfig,
    /// Safety policy.
    pub safety: SafetyConfig,
    /// Artifact storage.
    pub artifacts: ArtifactConfig,
    /// Logging configuration.
    pub logging: LoggingConfig,
    /// MCP server settings.
    pub mcp: McpConfig,
}

impl Default for DroidFoundryConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            sdk: SdkConfig::default(),
            safety: SafetyConfig::default(),
            artifacts: ArtifactConfig::default(),
            logging: LoggingConfig::default(),
            mcp: McpConfig::default(),
        }
    }
}

/// Android SDK and tool paths.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SdkConfig {
    /// Explicit SDK path (overrides discovery).
    pub sdk_path: Option<PathBuf>,
    /// Explicit ADB path.
    pub adb_path: Option<PathBuf>,
    /// Explicit emulator binary path.
    pub emulator_path: Option<PathBuf>,
    /// Extra PATH directories to search.
    pub extra_paths: Vec<PathBuf>,
}

impl Default for SdkConfig {
    fn default() -> Self {
        Self {
            sdk_path: None,
            adb_path: None,
            emulator_path: None,
            extra_paths: Vec::new(),
        }
    }
}

/// Safety policy configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SafetyConfig {
    /// Whether physical devices are permitted.
    pub allow_physical_devices: bool,
    /// Whether raw shell execution is permitted.
    pub allow_raw_shell: bool,
    /// Approval token TTL in seconds.
    pub approval_ttl_secs: u64,
    /// Explicitly registered device serials.
    pub allowed_serials: Vec<String>,
}

impl Default for SafetyConfig {
    fn default() -> Self {
        Self {
            allow_physical_devices: false,
            allow_raw_shell: false,
            approval_ttl_secs: 300,
            allowed_serials: Vec::new(),
        }
    }
}

/// Artifact storage configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ArtifactConfig {
    /// Base directory for artifact storage.
    pub base_path: Option<PathBuf>,
    /// Maximum total artifact size in bytes before cleanup is triggered.
    pub max_total_bytes: u64,
    /// Number of days to retain artifacts.
    pub retention_days: u32,
}

impl Default for ArtifactConfig {
    fn default() -> Self {
        Self {
            base_path: None,
            max_total_bytes: 1_073_741_824, // 1 GB
            retention_days: 30,
        }
    }
}

/// Logging configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LoggingConfig {
    /// Log level: "error", "warn", "info", "debug", "trace".
    pub level: String,
    /// Output to stdout.
    pub stdout: bool,
    /// Log file path (if set, logs are also written here).
    pub file_path: Option<PathBuf>,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".into(),
            stdout: true,
            file_path: None,
        }
    }
}

/// MCP server configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct McpConfig {
    /// Enable the MCP server on startup.
    pub enabled: bool,
    /// Transport mode: "stdio" or "http".
    pub transport: String,
    /// HTTP bind address (only used when transport is "http").
    pub http_bind: String,
    /// HTTP port.
    pub http_port: u16,
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            transport: "stdio".into(),
            http_bind: "127.0.0.1".into(),
            http_port: 9527,
        }
    }
}

impl DroidFoundryConfig {
    /// Load configuration from a TOML file.
    ///
    /// Missing file returns the default configuration.
    /// Invalid configuration produces a useful diagnostic.
    pub fn load(path: &std::path::Path) -> Result<Self, DomainError> {
        match std::fs::read_to_string(path) {
            Ok(contents) => {
                let cfg: Self = toml::from_str(&contents).map_err(|e| {
                    DomainError::InvalidInput(format!("invalid config file: {}", e))
                })?;
                Ok(cfg)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(DomainError::Internal(format!(
                "failed to read config file: {}",
                e
            ))),
        }
    }

    /// Save configuration to a TOML file.
    pub fn save(&self, path: &std::path::Path) -> Result<(), DomainError> {
        let toml_str = toml::to_string_pretty(self)
            .map_err(|e| DomainError::Internal(format!("failed to serialize config: {}", e)))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                DomainError::Internal(format!("failed to create config dir: {}", e))
            })?;
        }
        std::fs::write(path, toml_str)
            .map_err(|e| DomainError::Internal(format!("failed to write config: {}", e)))
    }

    /// Return the approval TTL as a `Duration`.
    pub fn approval_ttl(&self) -> Duration {
        Duration::from_secs(self.safety.approval_ttl_secs)
    }

    /// Validate that the configuration is internally consistent.
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.schema_version == 0 {
            return Err(DomainError::InvalidInput(
                "config schema_version is 0; expected >= 1".into(),
            ));
        }
        if self.safety.approval_ttl_secs < 10 {
            return Err(DomainError::InvalidInput(
                "approval_ttl_secs must be >= 10".into(),
            ));
        }
        if self.mcp.transport != "stdio" && self.mcp.transport != "http" {
            return Err(DomainError::InvalidInput(format!(
                "invalid mcp transport '{}'; expected 'stdio' or 'http'",
                self.mcp.transport
            )));
        }
        Ok(())
    }
}

/// Default config path for the current user.
pub fn default_config_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var("APPDATA")
            .map(|p| {
                std::path::PathBuf::from(p)
                    .join("DroidFoundry")
                    .join("config.toml")
            })
            .unwrap_or_else(|_| PathBuf::from("config.toml"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("HOME")
            .map(|p| {
                std::path::PathBuf::from(p)
                    .join(".config")
                    .join("droidfoundry")
                    .join("config.toml")
            })
            .unwrap_or_else(|_| PathBuf::from("config.toml"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let cfg = DroidFoundryConfig::default();
        assert_eq!(cfg.schema_version, 1);
        assert!(!cfg.safety.allow_physical_devices);
        assert!(!cfg.safety.allow_raw_shell);
        assert_eq!(cfg.mcp.transport, "stdio");
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn test_config_load_missing_file() {
        let cfg = DroidFoundryConfig::load(std::path::Path::new("/nonexistent/path/config.toml"));
        assert!(cfg.is_ok());
    }

    #[test]
    fn test_config_save_and_load() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut cfg = DroidFoundryConfig::default();
        cfg.safety.allow_physical_devices = true;
        cfg.mcp.http_port = 12345;
        cfg.save(&path).unwrap();
        let loaded = DroidFoundryConfig::load(&path).unwrap();
        assert!(loaded.safety.allow_physical_devices);
        assert_eq!(loaded.mcp.http_port, 12345);
    }

    #[test]
    fn test_config_validate_bad_transport() {
        let mut cfg = DroidFoundryConfig::default();
        cfg.mcp.transport = "invalid".into();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn test_config_validate_bad_ttl() {
        let mut cfg = DroidFoundryConfig::default();
        cfg.safety.approval_ttl_secs = 5;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn test_safety_config_serialization() {
        let sc = SafetyConfig::default();
        let json = serde_json::to_string(&sc).unwrap();
        let back: SafetyConfig = serde_json::from_str(&json).unwrap();
        assert!(!back.allow_physical_devices);
        assert_eq!(back.approval_ttl_secs, 300);
    }

    #[test]
    fn test_default_config_path() {
        let p = default_config_path();
        assert!(!p.as_os_str().is_empty());
    }
}
