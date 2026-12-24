//! Device registry — in-memory registry of discovered devices.
//!
//! The registry is the authoritative source of device state within the
//! Rust Core. ADB discovery populates it; the safety engine consults it
//! before any operation.

use droidfoundry_domain::device::DeviceInfo;
use droidfoundry_domain::error::DomainError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// In-memory device registry with async-safe locking.
pub type DeviceRegistry = Arc<RwLock<DeviceRegistryInner>>;

pub struct DeviceRegistryInner {
    /// Keyed by ADB serial.
    devices: HashMap<String, DeviceInfo>,
}

impl DeviceRegistryInner {
    pub fn new() -> Self {
        Self {
            devices: HashMap::new(),
        }
    }

    /// Insert or update a device record.
    pub fn upsert(&mut self, device: DeviceInfo) {
        self.devices.insert(device.serial.clone(), device);
    }

    /// Remove a device from the registry.
    pub fn remove(&mut self, serial: &str) -> Option<DeviceInfo> {
        self.devices.remove(serial)
    }

    /// Get a device by serial.
    pub fn get(&self, serial: &str) -> Option<&DeviceInfo> {
        self.devices.get(serial)
    }

    /// List all registered devices.
    pub fn list(&self) -> Vec<DeviceInfo> {
        self.devices.values().cloned().collect()
    }

    /// List devices in a given state.
    pub fn list_by_state(
        &self,
        state: droidfoundry_domain::device::DeviceState,
    ) -> Vec<DeviceInfo> {
        self.devices
            .values()
            .filter(|d| d.state == state)
            .cloned()
            .collect()
    }

    /// Total number of registered devices.
    pub fn count(&self) -> usize {
        self.devices.len()
    }

    /// Clear the entire registry.
    pub fn clear(&mut self) {
        self.devices.clear();
    }
}

impl Default for DeviceRegistryInner {
    fn default() -> Self {
        Self::new()
    }
}

/// Create a new shared device registry.
pub fn new_registry() -> DeviceRegistry {
    Arc::new(RwLock::new(DeviceRegistryInner::new()))
}

/// Resolve a device by serial, returning a clear error if not found.
pub async fn resolve_device(
    registry: &DeviceRegistry,
    serial: &str,
) -> Result<DeviceInfo, DomainError> {
    let guard = registry.read().await;
    guard
        .get(serial)
        .cloned()
        .ok_or_else(|| DomainError::DeviceNotFound(serial.to_string()))
}

/// Register a batch of devices discovered from ADB.
pub async fn upsert_devices(registry: &DeviceRegistry, devices: Vec<DeviceInfo>) {
    let mut guard = registry.write().await;
    for device in devices {
        guard.upsert(device);
    }
}

/// Remove a device from the registry (e.g. on disconnect event).
pub async fn remove_device(registry: &DeviceRegistry, serial: &str) -> Option<DeviceInfo> {
    let mut guard = registry.write().await;
    guard.remove(serial)
}

/// Snapshot of all devices for serialization (IPC responses).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceSnapshot {
    pub devices: Vec<DeviceInfo>,
}

pub async fn snapshot(registry: &DeviceRegistry) -> DeviceSnapshot {
    let guard = registry.read().await;
    DeviceSnapshot {
        devices: guard.list(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use droidfoundry_domain::device::{DeviceState, DeviceType};

    async fn test_device(serial: &str) -> DeviceInfo {
        let mut d = DeviceInfo::new(serial.into(), DeviceType::Emulator);
        d.state = DeviceState::Online;
        d
    }

    #[tokio::test]
    async fn test_registry_upsert_and_get() {
        let reg = new_registry();
        let device = test_device("emulator-5554").await;
        upsert_devices(&reg, vec![device.clone()]).await;

        let resolved = resolve_device(&reg, "emulator-5554").await.unwrap();
        assert_eq!(resolved.serial, "emulator-5554");
        assert!(resolved.is_emulator());
    }

    #[tokio::test]
    async fn test_registry_remove() {
        let reg = new_registry();
        upsert_devices(&reg, vec![test_device("emulator-5554").await]).await;
        assert_eq!(reg.read().await.count(), 1);

        remove_device(&reg, "emulator-5554").await;
        assert_eq!(reg.read().await.count(), 0);
        assert!(resolve_device(&reg, "emulator-5554").await.is_err());
    }

    #[tokio::test]
    async fn test_registry_unknown_serial() {
        let reg = new_registry();
        let err = resolve_device(&reg, "unknown").await.unwrap_err();
        assert_eq!(
            err.code(),
            droidfoundry_domain::error::ErrorCode::DeviceNotFound
        );
    }

    #[tokio::test]
    async fn test_registry_list_by_state() {
        let reg = new_registry();
        let mut online = test_device("emulator-5554").await;
        let mut offline = test_device("emulator-5556").await;
        offline.state = DeviceState::Offline;

        upsert_devices(&reg, vec![online, offline]).await;

        let online_devices = reg.read().await.list_by_state(DeviceState::Online);
        assert_eq!(online_devices.len(), 1);
        assert_eq!(online_devices[0].serial, "emulator-5554");
    }

    #[tokio::test]
    async fn test_registry_snapshot() {
        let reg = new_registry();
        upsert_devices(
            &reg,
            vec![
                test_device("emulator-5554").await,
                test_device("emulator-5556").await,
            ],
        )
        .await;

        let snap = snapshot(&reg).await;
        assert_eq!(snap.devices.len(), 2);
    }

    #[tokio::test]
    async fn test_registry_upsert_overwrites() {
        let reg = new_registry();
        let mut d1 = test_device("emulator-5554").await;
        d1.state = DeviceState::Online;
        upsert_devices(&reg, vec![d1]).await;

        let mut d2 = test_device("emulator-5554").await;
        d2.state = DeviceState::Offline;
        upsert_devices(&reg, vec![d2]).await;

        let resolved = resolve_device(&reg, "emulator-5554").await.unwrap();
        assert_eq!(resolved.state, DeviceState::Offline);
    }

    #[tokio::test]
    async fn test_registry_concurrent_reads() {
        let reg = new_registry();
        upsert_devices(&reg, vec![test_device("emulator-5554").await]).await;

        let reg_clone = Arc::clone(&reg);
        let handle = tokio::spawn(async move {
            let snapshot = snapshot(&reg_clone).await;
            assert_eq!(snapshot.devices.len(), 1);
        });
        handle.await.unwrap();
    }
}
