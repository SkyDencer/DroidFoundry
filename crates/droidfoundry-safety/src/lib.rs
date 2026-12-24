//! Safety and permission engine.
//!
//! Implements the fail-closed safety model:
//! - Emulator-only by default
//! - No physical device access unless explicitly opted in
//! - Destructive operations require approval tokens
//! - Unknown/ambiguous serials are rejected

use droidfoundry_domain::device::{DeviceInfo, DeviceType};
use droidfoundry_domain::error::DomainError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::time::Duration;
use uuid::Uuid;

/// Operation classification for safety checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationClass {
    /// No side effects; always allowed if device is in policy.
    ReadOnly,
    /// Non-destructive state change; allowed without approval.
    NonDestructiveWrite,
    /// Destructive; requires an explicit approval token.
    Destructive,
}

impl OperationClass {
    pub fn requires_approval(&self) -> bool {
        matches!(self, OperationClass::Destructive)
    }
}

/// Approval token state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalState {
    NotRequired,
    Pending,
    Approved,
    Rejected,
    Expired,
}

/// An approval token tied to a specific operation and device.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalToken {
    pub id: String,
    /// The operation this token authorizes (e.g. "emulator.wipe_data").
    pub operation: String,
    /// The device serial this token authorizes.
    pub device_serial: String,
    pub state: ApprovalState,
    pub issued_at: chrono::DateTime<chrono::Utc>,
    /// How long the token is valid.
    pub ttl_secs: u64,
}

impl ApprovalToken {
    /// Returns true if this token authorizes the given operation on the given device
    /// and is still within its validity window.
    pub fn authorizes(&self, operation: &str, serial: &str) -> bool {
        self.state == ApprovalState::Approved
            && self.operation == operation
            && self.device_serial == serial
            && !self.is_expired()
    }

    /// Returns true if this token has expired (now > issued_at + ttl).
    pub fn is_expired(&self) -> bool {
        if self.state == ApprovalState::Pending || self.state == ApprovalState::Approved {
            let ttl = chrono::Duration::seconds(self.ttl_secs as i64);
            chrono::Utc::now() > self.issued_at + ttl
        } else {
            false
        }
    }
}

/// The safety policy governing which devices and operations are permitted.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyPolicy {
    /// Serials explicitly registered and allowed for operation.
    pub allowed_serials: BTreeSet<String>,
    /// When true, physical devices are permitted (requires explicit opt-in).
    pub allow_physical_devices: bool,
    /// When true, unrestricted shell execution is permitted.
    pub allow_raw_shell: bool,
    /// Default TTL for approval tokens.
    pub approval_ttl: Duration,
    /// When true, no safety checks are performed (admin override).
    pub disabled: bool,
}

impl Default for SafetyPolicy {
    fn default() -> Self {
        Self {
            allowed_serials: BTreeSet::new(),
            allow_physical_devices: false,
            allow_raw_shell: false,
            approval_ttl: Duration::from_secs(300),
            disabled: false,
        }
    }
}

impl SafetyPolicy {
    /// Check whether a device is permitted for operation under this policy.
    pub fn check_device(&self, device: &DeviceInfo) -> Result<(), DomainError> {
        if self.disabled {
            return Ok(());
        }

        // Fail-closed: physical devices require explicit opt-in
        if device.is_physical() && !self.allow_physical_devices {
            return Err(DomainError::DeviceNotAuthorized(
                "physical devices are disabled by default; set allow_physical_devices=true in config".into(),
            ));
        }

        // Serial must be in the allowed set
        if !self.allowed_serials.contains(&device.serial) {
            return Err(DomainError::DeviceNotFound(format!(
                "device '{}' is not registered in the safety policy",
                device.serial
            )));
        }

        Ok(())
    }

    /// Check whether a destructive operation is authorized for a device.
    pub fn check_operation(
        &self,
        device: &DeviceInfo,
        operation: &str,
        class: OperationClass,
        approval: Option<&ApprovalToken>,
    ) -> Result<(), DomainError> {
        // Device check first
        self.check_device(device)?;

        if class == OperationClass::Destructive {
            let token = approval.ok_or_else(|| {
                DomainError::ApprovalRequired(format!(
                    "destructive operation '{}' requires an approval token",
                    operation
                ))
            })?;

            if token.is_expired() {
                return Err(DomainError::ApprovalExpired(format!(
                    "approval token '{}' has expired",
                    token.id
                )));
            }

            if !token.authorizes(operation, &device.serial) {
                return Err(DomainError::ApprovalWrongDevice(format!(
                    "approval token '{}' was issued for device '{}', not '{}'",
                    token.id, token.device_serial, device.serial
                )));
            }
        }

        Ok(())
    }

    /// Create a new pending approval token.
    pub fn create_approval(&self, operation: &str, serial: &str) -> ApprovalToken {
        ApprovalToken {
            id: Uuid::new_v4().to_string(),
            operation: operation.into(),
            device_serial: serial.into(),
            state: ApprovalState::Pending,
            issued_at: chrono::Utc::now(),
            ttl_secs: self.approval_ttl.as_secs(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_emulator(serial: &str) -> DeviceInfo {
        let mut d = DeviceInfo::new(serial.into(), DeviceType::Emulator);
        d.state = droidfoundry_domain::device::DeviceState::Online;
        d
    }

    fn test_physical(serial: &str) -> DeviceInfo {
        let mut d = DeviceInfo::new(serial.into(), DeviceType::Physical);
        d.state = droidfoundry_domain::device::DeviceState::Online;
        d
    }

    fn test_policy() -> SafetyPolicy {
        let mut p = SafetyPolicy::default();
        p.allowed_serials.insert("emulator-5554".into());
        p
    }

    #[test]
    fn test_emulator_passes_policy() {
        let policy = test_policy();
        let device = test_emulator("emulator-5554");
        assert!(policy.check_device(&device).is_ok());
    }

    #[test]
    fn test_physical_rejected_by_default() {
        let policy = test_policy();
        let device = test_physical("physical-abc123");
        let err = policy.check_device(&device).unwrap_err();
        assert_eq!(
            err.code(),
            droidfoundry_domain::error::ErrorCode::DeviceNotAuthorized
        );
    }

    #[test]
    fn test_unknown_serial_rejected() {
        let policy = test_policy();
        let device = test_emulator("emulator-9999");
        let err = policy.check_device(&device).unwrap_err();
        assert_eq!(
            err.code(),
            droidfoundry_domain::error::ErrorCode::DeviceNotFound
        );
    }

    #[test]
    fn test_read_only_passes() {
        let policy = test_policy();
        let device = test_emulator("emulator-5554");
        assert!(policy
            .check_operation(&device, "device.get_info", OperationClass::ReadOnly, None)
            .is_ok());
    }

    #[test]
    fn test_destructive_requires_approval() {
        let policy = test_policy();
        let device = test_emulator("emulator-5554");
        let err = policy
            .check_operation(
                &device,
                "emulator.wipe_data",
                OperationClass::Destructive,
                None,
            )
            .unwrap_err();
        assert_eq!(
            err.code(),
            droidfoundry_domain::error::ErrorCode::ApprovalRequired
        );
    }

    #[test]
    fn test_destructive_with_valid_approval() {
        let mut policy = test_policy();
        let device = test_emulator("emulator-5554");
        let token = policy.create_approval("emulator.wipe_data", "emulator-5554");
        let approved_token = ApprovalToken {
            state: ApprovalState::Approved,
            ..token
        };
        assert!(policy
            .check_operation(
                &device,
                "emulator.wipe_data",
                OperationClass::Destructive,
                Some(&approved_token)
            )
            .is_ok());
    }

    #[test]
    fn test_approval_wrong_device_rejected() {
        let policy = test_policy();
        let device = test_emulator("emulator-5554");
        let mut token = policy.create_approval("emulator.wipe_data", "emulator-5556");
        token.state = ApprovalState::Approved;
        let err = policy
            .check_operation(
                &device,
                "emulator.wipe_data",
                OperationClass::Destructive,
                Some(&token),
            )
            .unwrap_err();
        assert_eq!(
            err.code(),
            droidfoundry_domain::error::ErrorCode::ApprovalWrongDevice
        );
    }

    #[test]
    fn test_policy_disabled_bypasses_checks() {
        let mut policy = test_policy();
        policy.disabled = true;
        let device = test_physical("physical-abc123");
        assert!(policy.check_device(&device).is_ok());
    }

    #[test]
    fn test_operation_class_serialization() {
        let json = serde_json::to_string(&OperationClass::Destructive).unwrap();
        assert_eq!(json, "\"destructive\"");
    }

    #[test]
    fn test_approval_token_serialization() {
        let token = test_policy().create_approval("test.op", "serial-1");
        let json = serde_json::to_string(&token).unwrap();
        let back: ApprovalToken = serde_json::from_str(&json).unwrap();
        assert_eq!(back.operation, "test.op");
        assert_eq!(back.device_serial, "serial-1");
    }
}
