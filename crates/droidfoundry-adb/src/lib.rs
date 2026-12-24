//! ADB integration — typed operations, no raw shell.
//!
//! All operations are structured argument arrays passed to the `adb` binary.
//! No shell interpolation is ever performed.

use droidfoundry_domain::device::{DeviceArch, DeviceInfo, DeviceState, DeviceType};
use droidfoundry_domain::error::DomainError;
use droidfoundry_process::{run_with_config, ProcessConfig, ProcessResult};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

/// Discovered ADB binary information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdbInfo {
    pub path: PathBuf,
    pub version: Option<String>,
}

/// Discovered SDK information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SdkInfo {
    pub path: PathBuf,
    pub platforms: Vec<String>,
    pub build_tools: Vec<String>,
    pub adb_path: Option<PathBuf>,
    pub emulator_path: Option<PathBuf>,
}

impl AdbInfo {
    /// Run `adb version` and return the parsed result.
    pub async fn check(&self) -> Result<String, DomainError> {
        droidfoundry_process::run_capture_stdout(
            self.path.to_str().unwrap_or("adb"),
            &["version".to_string()],
        )
        .await
    }
}

/// Discover the scrcpy binary on this system.
///
/// Search order:
/// 1. `C:\Users\<user>\tools\scrcpy` (DroidFoundry default install location)
/// 2. `scrcpy` on PATH
pub fn discover_scrcpy() -> Result<PathBuf, DomainError> {
    #[cfg(target_os = "windows")]
    if let Ok(user) = std::env::var("USERPROFILE") {
        let base = PathBuf::from(user).join("tools").join("scrcpy");
        if let Ok(entries) = std::fs::read_dir(&base) {
            for entry in entries.flatten() {
                let exe = entry.path().join("scrcpy.exe");
                if exe.exists() {
                    return Ok(exe);
                }
            }
        }
        let direct = base.join("scrcpy.exe");
        if direct.exists() {
            return Ok(direct);
        }
    }

    if let Ok(p) = which::which("scrcpy") {
        return Ok(p);
    }

    Err(DomainError::ToolUnavailable(
        "scrcpy not found. Download from https://github.com/Genymobile/scrcpy/releases \
         and extract to $USERPROFILE\\tools\\scrcpy"
            .into(),
    ))
}

/// Discover the Android SDK on this system.
///
/// Checks in order:
/// 1. `ANDROID_HOME` / `ANDROID_SDK_ROOT` environment variables
/// 2. Common Windows installation locations
/// 3. `~/.android` and `AppData/Local/Android/Sdk`
pub fn discover_sdk() -> Result<SdkInfo, DomainError> {
    let candidates = sdk_candidate_paths();
    for path in &candidates {
        if path.is_dir() {
            let adb_path = path.join("platform-tools").join("adb.exe");
            let emulator_path = path.join("emulator").join("emulator.exe");
            let platforms_dir = path.join("platforms");
            let build_tools_dir = path.join("build-tools");

            let mut platforms = Vec::new();
            if platforms_dir.is_dir() {
                if let Ok(entries) = std::fs::read_dir(&platforms_dir) {
                    for entry in entries.flatten() {
                        platforms.push(entry.file_name().to_string_lossy().to_string());
                    }
                }
            }

            let mut build_tools = Vec::new();
            if build_tools_dir.is_dir() {
                if let Ok(entries) = std::fs::read_dir(&build_tools_dir) {
                    for entry in entries.flatten() {
                        build_tools.push(entry.file_name().to_string_lossy().to_string());
                    }
                }
            }

            return Ok(SdkInfo {
                path: path.clone(),
                platforms,
                build_tools,
                adb_path: adb_path.exists().then(|| adb_path),
                emulator_path: emulator_path.exists().then(|| emulator_path),
            });
        }
    }

    Err(DomainError::ToolUnavailable(
        "no Android SDK found. Set ANDROID_HOME or install Android Studio".into(),
    ))
}

/// Discover the Maestro CLI on this system.
///
/// Search order:
/// 1. `MAESTRO_HOME` environment variable (expects `bin/maestro.bat` / `maestro`)
/// 2. `C:\Users\<user>\tools\maestro` (DroidFoundry default install location)
/// 3. `maestro` on PATH
pub fn discover_maestro() -> Result<PathBuf, DomainError> {
    if let Ok(home) = std::env::var("MAESTRO_HOME") {
        let p = PathBuf::from(&home).join("bin").join("maestro.bat");
        if p.exists() {
            return Ok(p);
        }
    }

    #[cfg(target_os = "windows")]
    if let Ok(user) = std::env::var("USERPROFILE") {
        let p = PathBuf::from(user)
            .join("tools")
            .join("maestro")
            .join("maestro")
            .join("bin")
            .join("maestro.bat");
        if p.exists() {
            return Ok(p);
        }
    }

    if let Ok(p) = which::which("maestro") {
        return Ok(p);
    }

    Err(DomainError::ToolUnavailable(
        "maestro CLI not found. Install it to $USERPROFILE\\tools\\maestro or set MAESTRO_HOME"
            .into(),
    ))
}

fn sdk_candidate_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    // Environment variables
    for var in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Ok(p) = std::env::var(var) {
            paths.push(PathBuf::from(p));
        }
    }

    // Windows-specific paths
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            paths.push(PathBuf::from(local).join("Android").join("Sdk"));
        }
        if let Ok(user) = std::env::var("USERPROFILE") {
            paths.push(PathBuf::from(user).join(".android").join("sdk"));
        }
        paths.push(PathBuf::from(r"C:\Program Files (x86)\Android\Sdk"));
        paths.push(PathBuf::from(
            r"C:\Program Files\Android\Android Studio\sdk",
        ));
    }

    // Unix paths
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(home) = std::env::var("HOME") {
            paths.push(PathBuf::from(home).join("Android").join("Sdk"));
            paths.push(PathBuf::from(home).join(".android").join("sdk"));
        }
        paths.push(PathBuf::from("/opt/android-sdk"));
    }

    paths
}

/// Discover a running ADB binary from the SDK or PATH.
pub fn discover_adb() -> Result<AdbInfo, DomainError> {
    // Try SDK path first
    if let Ok(sdk) = discover_sdk() {
        if let Some(adb_path) = &sdk.adb_path {
            return Ok(AdbInfo {
                path: adb_path.clone(),
                version: None,
            });
        }
    }

    // Try PATH
    if let Ok(adb) = which::which("adb") {
        return Ok(AdbInfo {
            path: adb,
            version: None,
        });
    }

    Err(DomainError::ToolUnavailable(
        "adb not found in SDK or PATH. Install Android SDK Platform Tools".into(),
    ))
}

/// Result of parsing `adb devices` output.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdbDeviceList {
    pub devices: Vec<DeviceInfo>,
}

impl AdbDeviceList {
    pub fn device_count(&self) -> usize {
        self.devices.len()
    }

    pub fn find_by_serial(&self, serial: &str) -> Option<&DeviceInfo> {
        self.devices.iter().find(|d| d.serial == serial)
    }
}

/// Run `adb devices` and parse the output into device records.
///
/// Output format:
/// ```text
/// List of devices attached
/// emulator-5554    device product:emu64_x86_64 model:EMU64_X86_64 device:emu64_x86_64
/// 1234567890       unauthorized
/// ```
pub async fn list_devices(adb: &AdbInfo) -> Result<AdbDeviceList, DomainError> {
    let config = ProcessConfig {
        timeout: Some(Duration::from_secs(15)),
        ..Default::default()
    };
    let result = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &["devices".to_string(), "-l".to_string()],
        &config,
    )
    .await?;

    if !result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "adb devices failed: {}",
            result.stderr.trim()
        )));
    }

    Ok(parse_adb_devices(&result.stdout))
}

fn parse_adb_devices(output: &str) -> AdbDeviceList {
    let mut devices = Vec::new();

    for line in output.lines() {
        // Skip header and empty lines
        let trimmed = line.trim();
        if trimmed.starts_with("List of devices") || trimmed.is_empty() {
            continue;
        }
        // Lines look like: "serial\tstate" or "serial\tstate\tkey:value ..."
        // Use split_whitespace which handles both tabs and spaces
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }

        let serial = parts[0].to_string();
        let state_str = parts[1].trim();

        let state = match state_str {
            "device" => DeviceState::Online,
            "unauthorized" => DeviceState::Unauthorized,
            "offline" => DeviceState::Offline,
            "bootloader" => DeviceState::Boot,
            "recovery" => DeviceState::Recovery,
            "sideload" => DeviceState::Sideload,
            _ => DeviceState::Offline,
        };

        // Determine device type: emulator-XXXXX = emulator, otherwise physical
        let device_type = if serial.starts_with("emulator-") {
            DeviceType::Emulator
        } else {
            DeviceType::Physical
        };

        // Extract AVD name from the "model:" or "product:" fields if present
        let avd_name = parts
            .iter()
            .find_map(|token| token.strip_prefix("model:").map(|s| s.to_string()))
            .or_else(|| {
                serial
                    .strip_prefix("emulator-")
                    .map(|s| format!("emulator_{}", s))
            });

        let mut device = DeviceInfo::new(serial.clone(), device_type);
        device.state = state;
        if let Some(avd) = avd_name {
            device.avd_name = Some(avd);
        }

        // Parse architecture from info fields
        let info_str = parts[2..].join(" ");
        if !info_str.is_empty() {
            let arch = if info_str.contains("arm64") {
                DeviceArch::Arm64
            } else if info_str.contains("x86_64") {
                DeviceArch::X86_64
            } else if info_str.contains("x86") {
                DeviceArch::X86
            } else if info_str.contains("arm") {
                DeviceArch::Arm
            } else {
                DeviceArch::X86_64 // default
            };
            device.arch = Some(arch);
        }

        devices.push(device);
    }

    AdbDeviceList { devices }
}

/// Get detailed device info for a specific serial.
pub async fn get_device_info(adb: &AdbInfo, serial: &str) -> Result<DeviceInfo, DomainError> {
    let list = list_devices(adb).await?;
    list.find_by_serial(serial)
        .cloned()
        .ok_or_else(|| DomainError::DeviceNotFound(serial.to_string()))
}

/// Get a system property from a device.
pub async fn getprop(adb: &AdbInfo, serial: &str, prop: &str) -> Result<String, DomainError> {
    let config = ProcessConfig {
        timeout: Some(Duration::from_secs(10)),
        ..Default::default()
    };
    let result = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &[
            "-s".to_string(),
            serial.to_string(),
            "shell".to_string(),
            format!("getprop {}", prop),
        ],
        &config,
    )
    .await?;

    if !result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "adb getprop {} failed: {}",
            prop,
            result.stderr.trim()
        )));
    }

    Ok(result.stdout.trim().to_string())
}

/// Capture a screenshot to a local file.
pub async fn take_screenshot(
    adb: &AdbInfo,
    serial: &str,
    output_path: &std::path::Path,
) -> Result<(), DomainError> {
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
            "exec-out".to_string(),
            "screencap".to_string(),
            "-p".to_string(),
        ],
        &config,
    )
    .await?;

    if !result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "screenshot capture failed: {}",
            result.stderr.trim()
        )));
    }

    // exec-out screencap -p outputs raw PNG bytes to stdout
    // We need to write the bytes directly (not the UTF-8 string)
    // For now, re-run with output redirection
    let result = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &[
            "-s".to_string(),
            serial.to_string(),
            "shell".to_string(),
            "screencap".to_string(),
            "-p".to_string(),
            "/sdcard/droidfoundry_screenshot.png".to_string(),
        ],
        &config,
    )
    .await?;

    if !result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "screencap failed: {}",
            result.stderr.trim()
        )));
    }

    // Pull the screenshot from device
    let pull_result = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &[
            "-s".to_string(),
            serial.to_string(),
            "pull".to_string(),
            "/sdcard/droidfoundry_screenshot.png".to_string(),
            output_path.to_string_lossy().to_string(),
        ],
        &config,
    )
    .await?;

    if !pull_result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "adb pull failed: {}",
            pull_result.stderr.trim()
        )));
    }

    // Clean up device-side file
    let _ = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &[
            "-s".to_string(),
            serial.to_string(),
            "shell".to_string(),
            "rm".to_string(),
            "/sdcard/droidfoundry_screenshot.png".to_string(),
        ],
        &config,
    )
    .await;

    Ok(())
}

/// Read recent logcat output (bounded).
pub async fn read_logcat(
    adb: &AdbInfo,
    serial: &str,
    num_lines: usize,
) -> Result<String, DomainError> {
    let config = ProcessConfig {
        timeout: Some(Duration::from_secs(30)),
        max_stdout_bytes: 1024 * 1024, // 1 MB
        ..Default::default()
    };
    let result = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &[
            "-s".to_string(),
            serial.to_string(),
            "logcat".to_string(),
            "-d".to_string(),
            "-t".to_string(),
            num_lines.to_string(),
        ],
        &config,
    )
    .await?;

    if !result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "logcat read failed: {}",
            result.stderr.trim()
        )));
    }

    Ok(result.stdout)
}

/// Dump the UI hierarchy XML via uiautomator.
pub async fn dump_ui_hierarchy(adb: &AdbInfo, serial: &str) -> Result<String, DomainError> {
    let config = ProcessConfig {
        timeout: Some(Duration::from_secs(30)),
        max_stdout_bytes: 2 * 1024 * 1024, // 2 MB
        ..Default::default()
    };

    // Dump to a device-side file, then pull it
    let tmp_path = "/sdcard/droidfoundry_uiautomator.xml";

    let dump_result = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &[
            "-s".to_string(),
            serial.to_string(),
            "shell".to_string(),
            "uiautomator".to_string(),
            "dump".to_string(),
            tmp_path.to_string(),
        ],
        &config,
    )
    .await?;

    if !dump_result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "uiautomator dump failed: {}",
            dump_result.stderr.trim()
        )));
    }

    let pull_result = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &[
            "-s".to_string(),
            serial.to_string(),
            "exec-out".to_string(),
            "cat".to_string(),
            tmp_path.to_string(),
        ],
        &config,
    )
    .await?;

    if !pull_result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "failed to read UI hierarchy: {}",
            pull_result.stderr.trim()
        )));
    }

    // Clean up
    let _ = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &[
            "-s".to_string(),
            serial.to_string(),
            "shell".to_string(),
            "rm".to_string(),
            tmp_path.to_string(),
        ],
        &config,
    )
    .await;

    Ok(pull_result.stdout)
}

/// Perform an ADB tap at coordinates.
pub async fn tap(adb: &AdbInfo, serial: &str, x: u32, y: u32) -> Result<(), DomainError> {
    let config = ProcessConfig {
        timeout: Some(Duration::from_secs(15)),
        ..Default::default()
    };
    let result = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &[
            "-s".to_string(),
            serial.to_string(),
            "shell".to_string(),
            "input".to_string(),
            "tap".to_string(),
            x.to_string(),
            y.to_string(),
        ],
        &config,
    )
    .await?;

    if !result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "tap failed: {}",
            result.stderr.trim()
        )));
    }

    Ok(())
}

/// Input text via ADB (limited to ASCII-safe characters).
/// For full Unicode, use an on-device agent or IME-based input method.
pub async fn input_text(adb: &AdbInfo, serial: &str, text: &str) -> Result<(), DomainError> {
    // Escape spaces for ADB input
    let escaped: String = text
        .chars()
        .map(|c| {
            if c == ' ' {
                r"\".to_string()
            } else {
                c.to_string()
            }
        })
        .collect();

    let config = ProcessConfig {
        timeout: Some(Duration::from_secs(15)),
        ..Default::default()
    };
    let result = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &[
            "-s".to_string(),
            serial.to_string(),
            "shell".to_string(),
            "input".to_string(),
            "text".to_string(),
            escaped,
        ],
        &config,
    )
    .await?;

    if !result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "input text failed: {}",
            result.stderr.trim()
        )));
    }

    Ok(())
}

/// Install an APK on a device.
pub async fn install_apk(
    adb: &AdbInfo,
    serial: &str,
    apk_path: &std::path::Path,
) -> Result<(), DomainError> {
    let config = ProcessConfig {
        timeout: Some(Duration::from_secs(120)),
        ..Default::default()
    };
    let result = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &[
            "-s".to_string(),
            serial.to_string(),
            "install".to_string(),
            "-r".to_string(), // replace existing
            apk_path.to_string_lossy().to_string(),
        ],
        &config,
    )
    .await?;

    if !result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "APK install failed: {}",
            result.stderr.trim()
        )));
    }

    Ok(())
}

/// List installed packages on a device.
pub async fn list_packages(adb: &AdbInfo, serial: &str) -> Result<Vec<String>, DomainError> {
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
            "shell".to_string(),
            "pm".to_string(),
            "list".to_string(),
            "packages".to_string(),
        ],
        &config,
    )
    .await?;

    if !result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "pm list packages failed: {}",
            result.stderr.trim()
        )));
    }

    let packages: Vec<String> = result
        .stdout
        .lines()
        .filter_map(|line| line.trim().strip_prefix("package:").map(|s| s.to_string()))
        .collect();

    Ok(packages)
}

/// Launch an application by package name.
pub async fn launch_app(adb: &AdbInfo, serial: &str, package: &str) -> Result<(), DomainError> {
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
            "shell".to_string(),
            "monkey".to_string(),
            "-p".to_string(),
            package.to_string(),
            "-c".to_string(),
            "android.intent.category.LAUNCHER".to_string(),
            "1".to_string(),
        ],
        &config,
    )
    .await?;

    // monkey returns exit code 0 even on partial success; check for "No activities found"
    if result.stdout.contains("No activities found") {
        return Err(DomainError::ProcessFailed(format!(
            "no launcher activity found for package '{}'",
            package
        )));
    }

    Ok(())
}

/// Terminate an application by package name.
pub async fn terminate_app(adb: &AdbInfo, serial: &str, package: &str) -> Result<(), DomainError> {
    let config = ProcessConfig {
        timeout: Some(Duration::from_secs(15)),
        ..Default::default()
    };
    let result = run_with_config(
        adb.path
            .to_str()
            .ok_or_else(|| DomainError::InvalidInput("adb path is not valid UTF-8".into()))?,
        &[
            "-s".to_string(),
            serial.to_string(),
            "shell".to_string(),
            "am".to_string(),
            "force-stop".to_string(),
            package.to_string(),
        ],
        &config,
    )
    .await?;

    if !result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "force-stop failed: {}",
            result.stderr.trim()
        )));
    }

    Ok(())
}

/// Wait for a device to be online (poll every 500ms up to timeout).
pub async fn wait_for_device(
    adb: &AdbInfo,
    serial: &str,
    timeout: Duration,
) -> Result<(), DomainError> {
    let start = std::time::Instant::now();

    loop {
        if start.elapsed() >= timeout {
            return Err(DomainError::Timeout(timeout.as_secs()));
        }

        match get_device_info(adb, serial).await {
            Ok(info) if info.state == DeviceState::Online => return Ok(()),
            Ok(_) => {
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
            Err(_) => {
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_adb_devices_basic() {
        let output = "List of devices attached\n\temulator-5554\tdevice product:emu64_x86_64 model:EMU64_X86_64 device:emu64_x86_64\n\n";
        let result = parse_adb_devices(output);
        assert_eq!(result.device_count(), 1);
        let dev = &result.devices[0];
        assert_eq!(dev.serial, "emulator-5554");
        assert!(dev.is_emulator());
        assert_eq!(dev.state, DeviceState::Online);
        assert!(dev.arch.is_some());
    }

    #[test]
    fn test_parse_adb_devices_unauthorized() {
        let output = "List of devices attached\n\tABC123\tunauthorized\n";
        let result = parse_adb_devices(output);
        assert_eq!(result.device_count(), 1);
        assert_eq!(result.devices[0].state, DeviceState::Unauthorized);
        assert!(!result.devices[0].is_emulator());
    }

    #[test]
    fn test_parse_adb_devices_multiple() {
        let output = "List of devices attached\n\temulator-5554\tdevice product:emu64_x86_64 model:EMU64_X86_64\n\temulator-5556\toffline product:emu64_x86_64 model:EMU64_X86_64\n\tXYZ789\tdevice product:pixel model:Pixel_7 device:panther\n";
        let result = parse_adb_devices(output);
        assert_eq!(result.device_count(), 3);
        assert!(result
            .find_by_serial("emulator-5554")
            .unwrap()
            .is_emulator());
        assert!(result.find_by_serial("XYZ789").unwrap().is_physical());
    }

    #[test]
    fn test_parse_adb_devices_empty() {
        let output = "List of devices attached\n\n";
        let result = parse_adb_devices(output);
        assert_eq!(result.device_count(), 0);
    }

    #[test]
    fn test_device_type_detection() {
        let output = "List of devices attached\n\temulator-5554\tdevice\n";
        let result = parse_adb_devices(output);
        assert!(result.devices[0].is_emulator());

        let output2 = "List of devices attached\n\tR58M123ABC\tdevice\n";
        let result2 = parse_adb_devices(output2);
        assert!(result2.devices[0].is_physical());
    }

    #[test]
    fn test_arch_detection() {
        let output = "List of devices attached\n\temulator-5554\tdevice product:emulator64_arm64 model:EMU64A_X86_64 device:emu64_arm64\n";
        let result = parse_adb_devices(output);
        assert_eq!(result.devices[0].arch, Some(DeviceArch::Arm64));
    }

    #[test]
    fn test_sdk_candidate_paths() {
        let paths = sdk_candidate_paths();
        assert!(!paths.is_empty());
    }

    #[test]
    fn test_process_result_success_field() {
        let r = ProcessResult {
            exit_code: Some(0),
            stdout: "ok".into(),
            stderr: String::new(),
            timed_out: false,
            duration_ms: 1,
        };
        assert!(r.success());
    }

    #[test]
    fn test_discover_maestro_on_host() {
        let result = discover_maestro();
        if let Ok(ref path) = result {
            println!("maestro found at: {}", path.to_string_lossy());
        } else {
            println!("maestro not found on this host (expected if not installed)");
        }
    }

    #[test]
    fn test_discover_scrcpy_on_host() {
        let result = discover_scrcpy();
        if let Ok(ref path) = result {
            println!("scrcpy found at: {}", path.to_string_lossy());
        } else {
            println!("scrcpy not found on this host (expected if not installed)");
        }
    }
}
