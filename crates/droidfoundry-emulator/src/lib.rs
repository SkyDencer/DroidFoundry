//! Emulator lifecycle management.
//!
//! Provides:
//! - AVD discovery via `avdmanager`
//! - Emulator start/stop/restart with boot readiness detection
//! - AVD creation and deletion (destructive operations)
//! - Resource checking before multi-emulator scenarios

use droidfoundry_domain::error::DomainError;
use droidfoundry_process::{run_with_config, ProcessConfig};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

/// Information about an Android Virtual Device.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvdInfo {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_profile: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hardware_profile: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abi: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_level: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_path: Option<PathBuf>,
    /// Runtime state of the AVD.
    pub state: AvdState,
}

/// AVD runtime state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AvdState {
    /// Not running.
    Stopped,
    /// Process is starting.
    Starting,
    /// Fully booted and ready.
    Ready,
    /// Boot failed.
    Failed,
}

/// Parameters for creating a new AVD.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAvdParams {
    pub name: String,
    /// System image package, e.g. "system-images;android-34;google_apis;x86_64".
    pub image: String,
    /// Device profile, e.g. "pixel_8".
    #[serde(default = "default_device_profile")]
    pub device_profile: String,
    /// RAM allocation in MB.
    #[serde(default = "default_ram")]
    pub ram_mb: u32,
    /// Internal storage in MB.
    #[serde(default = "default_disk")]
    pub disk_mb: u32,
}

fn default_device_profile() -> String {
    "pixel_8".to_string()
}
fn default_ram() -> u32 {
    2048
}
fn default_disk() -> u32 {
    8192
}

/// Emulator manager — owns the SDK path and avdmanager/emulator binary locations.
#[derive(Debug, Clone)]
pub struct EmulatorManager {
    sdk_path: PathBuf,
}

impl EmulatorManager {
    /// Create a manager for a specific SDK path.
    pub fn new(sdk_path: PathBuf) -> Self {
        Self { sdk_path }
    }

    /// Discover an EmulatorManager from the default SDK location.
    pub fn discover() -> Result<Self, DomainError> {
        let sdk = droidfoundry_adb::discover_sdk()?;
        Ok(Self::new(sdk.path))
    }

    /// Path to the `emulator` binary.
    pub fn emulator_binary(&self) -> PathBuf {
        self.sdk_path.join("emulator").join("emulator.exe")
    }

    /// Path to `avdmanager`.
    #[cfg(target_os = "windows")]
    pub fn avdmanager_binary(&self) -> PathBuf {
        self.sdk_path
            .join("cmdline-tools")
            .join("latest")
            .join("bin")
            .join("avdmanager.bat")
    }
    #[cfg(not(target_os = "windows"))]
    pub fn avdmanager_binary(&self) -> PathBuf {
        self.sdk_path
            .join("cmdline-tools")
            .join("latest")
            .join("bin")
            .join("avdmanager")
    }

    /// List all AVDs on this system.
    pub async fn list_avds(&self) -> Result<Vec<AvdInfo>, DomainError> {
        let bin = self.avdmanager_binary();
        let config = ProcessConfig {
            timeout: Some(Duration::from_secs(30)),
            ..Default::default()
        };
        let result = run_with_config(
            bin.to_str().ok_or_else(|| {
                DomainError::InvalidInput("avdmanager path is not valid UTF-8".into())
            })?,
            &[
                "list".to_string(),
                "avd".to_string(),
                "--verbose".to_string(),
            ],
            &config,
        )
        .await?;

        if !result.success() {
            return Err(DomainError::ProcessFailed(format!(
                "avdmanager list failed: {}",
                result.stderr.trim()
            )));
        }

        Ok(parse_avdmanager_output(&result.stdout))
    }

    /// Start an emulator for the given AVD.
    ///
    /// The emulator is started in headless mode by default to avoid
    /// UI window creation issues in CI environments.
    pub async fn start(
        &self,
        avd_name: &str,
        headless: bool,
        extra_args: &[String],
    ) -> Result<(), DomainError> {
        let bin = self.emulator_binary();
        if !bin.exists() {
            return Err(DomainError::ToolUnavailable(format!(
                "emulator binary not found at {}",
                bin.display()
            )));
        }

        let mut args: Vec<String> = Vec::new();
        args.push("-avd".to_string());
        args.push(avd_name.to_string());
        if headless {
            args.push("-no-window".to_string());
        }
        args.extend_from_slice(extra_args);

        let config = ProcessConfig {
            timeout: Some(Duration::from_secs(30)),
            ..Default::default()
        };

        let result = run_with_config(bin.to_str().unwrap_or("emulator"), &args, &config).await?;

        // The emulator process is spawned in the background by the emulator binary
        // (it forks). A non-zero exit here means the fork failed.
        if !result.success() {
            return Err(DomainError::ProcessFailed(format!(
                "emulator start failed: {}",
                result.stderr.trim()
            )));
        }

        Ok(())
    }

    /// Wait for an emulator to reach the ready state.
    ///
    /// Polls `adb` for `sys.boot_completed=1` on the given serial.
    pub async fn wait_until_ready(
        &self,
        serial: &str,
        timeout: Duration,
    ) -> Result<u64, DomainError> {
        let adb = droidfoundry_adb::discover_adb()?;
        let start = std::time::Instant::now();

        loop {
            if start.elapsed() >= timeout {
                return Err(DomainError::Timeout(timeout.as_secs()));
            }

            match droidfoundry_adb::getprop(&adb, serial, "sys.boot_completed").await {
                Ok(val) if val.trim() == "1" => {
                    return Ok(start.elapsed().as_secs());
                }
                Ok(_) => {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
                Err(e) => {
                    // Device not yet registered — keep polling
                    if matches!(
                        e,
                        droidfoundry_domain::error::DomainError::DeviceNotFound(_)
                            | droidfoundry_domain::error::DomainError::ProcessFailed(_)
                    ) {
                        tokio::time::sleep(Duration::from_secs(1)).await;
                    } else {
                        return Err(e);
                    }
                }
            }
        }
    }

    /// Stop an emulator by serial.
    pub async fn stop(&self, serial: &str) -> Result<(), DomainError> {
        let adb = droidfoundry_adb::discover_adb()?;
        let config = ProcessConfig {
            timeout: Some(Duration::from_secs(30)),
            ..Default::default()
        };
        let result = run_with_config(
            adb.path
                .to_str()
                .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
            &[
                "-s".to_string(),
                serial.to_string(),
                "emu".to_string(),
                "kill".to_string(),
            ],
            &config,
        )
        .await?;

        if !result.success() {
            return Err(DomainError::ProcessFailed(format!(
                "emulator stop failed: {}",
                result.stderr.trim()
            )));
        }

        Ok(())
    }

    /// Create a new AVD.
    pub async fn create_avd(&self, params: &CreateAvdParams) -> Result<(), DomainError> {
        let bin = self.avdmanager_binary();
        let config = ProcessConfig {
            timeout: Some(Duration::from_secs(120)),
            ..Default::default()
        };

        let mut args = vec![
            "create".to_string(),
            "avd".to_string(),
            "--name".to_string(),
            params.name.clone(),
            "--package".to_string(),
            params.image.clone(),
            "--device".to_string(),
            params.device_profile.clone(),
            "--ram".to_string(),
            format!("{}MB", params.ram_mb),
            "--disk".to_string(),
            format!("{}MB", params.disk_mb),
        ];

        // The image string already contains the API level; no separate handling needed.

        let result = run_with_config(
            bin.to_str().ok_or_else(|| {
                DomainError::InvalidInput("avdmanager path is not valid UTF-8".into())
            })?,
            &args,
            &config,
        )
        .await?;

        if !result.success() {
            return Err(DomainError::ProcessFailed(format!(
                "avdmanager create failed: {}",
                result.stderr.trim()
            )));
        }

        Ok(())
    }

    /// Delete an AVD (destructive — requires approval in the safety engine).
    pub async fn delete_avd(&self, name: &str) -> Result<(), DomainError> {
        let bin = self.avdmanager_binary();
        let config = ProcessConfig {
            timeout: Some(Duration::from_secs(60)),
            ..Default::default()
        };
        let result = run_with_config(
            bin.to_str().ok_or_else(|| {
                DomainError::InvalidInput("avdmanager path is not valid UTF-8".into())
            })?,
            &["delete".to_string(), "avd".to_string(), name.to_string()],
            &config,
        )
        .await?;

        if !result.success() {
            return Err(DomainError::ProcessFailed(format!(
                "avdmanager delete failed: {}",
                result.stderr.trim()
            )));
        }

        Ok(())
    }
}

/// Parse `avdmanager list avd --verbose` output.
///
/// Output format:
/// ```text
/// Avd name: Pixel_8_API_34
///   Path: C:\Users\user\.android\avd\Pixel_8_API_34
///   Device: pixel_8
///   Abi: emulator64_x86_64
///   Skin: 1080x1920
///   SdCard Path: ...
/// ```
pub fn parse_avdmanager_output(output: &str) -> Vec<AvdInfo> {
    let mut avds = Vec::new();

    let lines: Vec<&str> = output.lines().collect();
    let mut current_avd: Option<AvdInfo> = None;

    for line in &lines {
        let trimmed = line.trim();

        if let Some(name) = trimmed.strip_prefix("Avd name:") {
            // Push the previous AVD if any
            if let Some(avd) = current_avd.take() {
                avds.push(avd);
            }
            current_avd = Some(AvdInfo {
                name: name.trim().to_string(),
                device_profile: None,
                hardware_profile: None,
                abi: None,
                api_level: None,
                image_path: None,
                state: AvdState::Stopped,
            });
        } else if let Some(avd) = &mut current_avd {
            if let Some(v) = trimmed.strip_prefix("Device:") {
                avd.device_profile = Some(v.trim().to_string());
            } else if let Some(v) = trimmed.strip_prefix("Abi:") {
                let abi = v.trim();
                avd.abi = Some(abi.to_string());
            } else if let Some(v) = trimmed.strip_prefix("Path:") {
                avd.image_path = Some(PathBuf::from(v.trim()));
            }
        }
    }
    // Push the last AVD
    if let Some(avd) = current_avd {
        avds.push(avd);
    }

    avds
}

/// Check available host resources before starting emulators.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceCheck {
    pub total_ram_mb: u64,
    pub available_ram_mb: u64,
    pub sufficient_for_single_emulator: bool,
    pub sufficient_for_multiple: bool,
}

pub async fn check_host_resources() -> Result<ResourceCheck, DomainError> {
    #[cfg(target_os = "windows")]
    {
        // Use PowerShell to get memory info
        let result = droidfoundry_process::run(
            "powershell",
            &["-NoProfile".into(), "-Command".into(),
             "(Get-CimInstance Win32_OperatingSystem) | Select-Object @{n='Total';e={$_.TotalVisibleMemorySize/1024}},@{n='Free';e={$_.FreePhysicalMemory/1024}} | ConvertTo-Json".into()],
        ).await.map_err(|_| DomainError::Internal("failed to get memory info".into()))?;

        let stdout = result.stdout.trim();
        let json: serde_json::Value = serde_json::from_str(stdout)
            .map_err(|_| DomainError::Internal("failed to parse memory JSON".into()))?;

        let total = json["Total"].as_u64().unwrap_or(0);
        let free = json["Free"].as_u64().unwrap_or(0);

        Ok(ResourceCheck {
            total_ram_mb: total,
            available_ram_mb: free,
            sufficient_for_single_emulator: free > 2048,
            sufficient_for_multiple: free > 6144,
        })
    }
    #[cfg(not(target_os = "windows"))]
    {
        // Read /proc/meminfo
        let meminfo = std::fs::read_to_string("/proc/meminfo")
            .map_err(|_| DomainError::Internal("cannot read /proc/meminfo".into()))?;

        let mut total = 0u64;
        let mut available = 0u64;
        for line in meminfo.lines() {
            if let Some(v) = line.strip_prefix("MemTotal:") {
                total = parse_kb(v);
            }
            if let Some(v) = line.strip_prefix("MemAvailable:") {
                available = parse_kb(v);
            }
        }
        Ok(ResourceCheck {
            total_ram_mb: total,
            available_ram_mb: available,
            sufficient_for_single_emulator: available > 2048,
            sufficient_for_multiple: available > 6144,
        })
    }
}

#[cfg(not(target_os = "windows"))]
fn parse_kb(s: &str) -> u64 {
    s.trim().trim_end_matches(" kB").parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_avdmanager_output_basic() {
        let output = "Avd name: Pixel_8_API_34\n  Path: C:\\.android\\avd\\Pixel_8_API_34\n  Device: pixel_8\n  Abi: emulator64_x86_64\n\n";
        let avds = parse_avdmanager_output(output);
        assert_eq!(avds.len(), 1);
        assert_eq!(avds[0].name, "Pixel_8_API_34");
        assert_eq!(avds[0].device_profile.as_deref(), Some("pixel_8"));
        assert_eq!(avds[0].abi.as_deref(), Some("emulator64_x86_64"));
        assert_eq!(avds[0].state, AvdState::Stopped);
    }

    #[test]
    fn test_parse_avdmanager_multiple() {
        let output = "Avd name: Pixel_8_API_34\n  Device: pixel_8\n  Abi: emulator64_x86_64\n\nAvd name: Pixel_4a_API_30\n  Device: pixel_4a\n  Abi: emulator64_arm64\n\n";
        let avds = parse_avdmanager_output(output);
        assert_eq!(avds.len(), 2);
        assert_eq!(avds[0].name, "Pixel_8_API_34");
        assert_eq!(avds[1].name, "Pixel_4a_API_30");
    }

    #[test]
    fn test_parse_avdmanager_empty() {
        let output = "Android Virtual Devices\n";
        let avds = parse_avdmanager_output(output);
        assert_eq!(avds.len(), 0);
    }

    #[test]
    fn test_create_avd_params_defaults() {
        let params: CreateAvdParams = serde_json::from_value(serde_json::json!({
            "name": "test_avd",
            "image": "system-images;android-34;google_apis;x86_64"
        }))
        .unwrap();
        assert_eq!(params.device_profile, "pixel_8");
        assert_eq!(params.ram_mb, 2048);
        assert_eq!(params.disk_mb, 8192);
    }

    #[test]
    fn test_avd_state_serialization() {
        let json = serde_json::to_string(&AvdState::Ready).unwrap();
        assert_eq!(json, "\"ready\"");
    }

    #[test]
    fn test_avd_info_serde_roundtrip() {
        let avd = AvdInfo {
            name: "Test".into(),
            device_profile: Some("pixel".into()),
            hardware_profile: None,
            abi: Some("emulator64_x86_64".into()),
            api_level: Some(34),
            image_path: Some(PathBuf::from("/path/to/image")),
            state: AvdState::Stopped,
        };
        let json = serde_json::to_string(&avd).unwrap();
        let back: AvdInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(back.name, "Test");
        assert_eq!(back.api_level, Some(34));
    }

    #[test]
    fn test_emulator_manager_new() {
        let m = EmulatorManager::new(PathBuf::from("C:\\Android\\Sdk"));
        assert!(m.emulator_binary().to_string_lossy().contains("emulator"));
    }

    #[test]
    fn test_resource_check_type_serialization() {
        let rc = ResourceCheck {
            total_ram_mb: 16384,
            available_ram_mb: 8192,
            sufficient_for_single_emulator: true,
            sufficient_for_multiple: true,
        };
        let json = serde_json::to_string(&rc).unwrap();
        let back: ResourceCheck = serde_json::from_str(&json).unwrap();
        assert_eq!(back.total_ram_mb, 16384);
    }
}


impl Default for CreateAvdParams {
    fn default() -> Self {
        Self {
            name: String::new(),
            image: String::new(),
            device_profile: default_device_profile(),
            ram_mb: default_ram(),
            disk_mb: default_disk(),
        }
    }
}
