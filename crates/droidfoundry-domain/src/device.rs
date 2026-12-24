//! Device domain model.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Classification of a device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceType {
    Emulator,
    Physical,
}

/// Connection state reported by ADB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceState {
    Offline,
    Online,
    Unauthorized,
    Boot,
    Recovery,
    Sideload,
}

/// Architecture of the device system image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceArch {
    X86,
    X86_64,
    Arm,
    Arm64,
}

/// Full device identity and capability record.
///
/// The ADB serial is the primary identity. Display names are unreliable
/// and must never be used as the sole identifier.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    /// ADB serial, e.g. `emulator-5554` or a physical device serial.
    pub serial: String,
    pub device_type: DeviceType,
    pub state: DeviceState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_level: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arch: Option<DeviceArch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screen_width_px: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screen_height_px: Option<u32>,
    /// AVD name if this is an emulator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avd_name: Option<String>,
    /// Currently focused app package, if known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_package: Option<String>,
    /// Capabilities the device is known to support.
    pub capabilities: Vec<String>,
    /// Safety classification assigned by the safety engine.
    #[serde(default)]
    pub safety_class: String,
    pub last_seen: DateTime<Utc>,
    /// Arbitrary key/value properties discovered from `adb` sysfs or
    /// `getprop`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, String>,
}

impl DeviceInfo {
    /// Create a minimal device record with only the serial known.
    pub fn new(serial: String, device_type: DeviceType) -> Self {
        Self {
            serial,
            device_type,
            state: DeviceState::Offline,
            android_version: None,
            api_level: None,
            arch: None,
            screen_width_px: None,
            screen_height_px: None,
            avd_name: None,
            current_package: None,
            capabilities: Vec::new(),
            safety_class: "unclassified".into(),
            last_seen: Utc::now(),
            extra: BTreeMap::new(),
        }
    }

    /// Returns true if this device is an emulator.
    pub fn is_emulator(&self) -> bool {
        matches!(self.device_type, DeviceType::Emulator)
    }

    /// Returns true if this device is a physical device.
    pub fn is_physical(&self) -> bool {
        matches!(self.device_type, DeviceType::Physical)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_device_new() {
        let d = DeviceInfo::new("emulator-5554".into(), DeviceType::Emulator);
        assert!(d.is_emulator());
        assert!(!d.is_physical());
        assert_eq!(d.state, DeviceState::Offline);
    }

    #[test]
    fn test_device_serde_roundtrip() {
        let mut d = DeviceInfo::new("emulator-5554".into(), DeviceType::Emulator);
        d.android_version = Some("14".into());
        d.api_level = Some(34);
        let json = serde_json::to_string(&d).unwrap();
        let back: DeviceInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(back.android_version.as_deref(), Some("14"));
        assert_eq!(back.api_level, Some(34));
    }

    #[test]
    fn test_device_type_serialization() {
        let json = serde_json::to_string(&DeviceType::Emulator).unwrap();
        assert_eq!(json, "\"emulator\"");
    }
}
