use droidfoundry_emulator::{AvdInfo, CreateAvdParams, EmulatorManager};
use serde::Serialize;
use std::time::Duration;

#[tauri::command]
pub async fn emulator_list() -> Result<Vec<AvdInfo>, String> {
    let sdk = droidfoundry_adb::discover_sdk()
        .map_err(|e| format!("SDK not found: {e}"))?;
    let mgr = EmulatorManager::new(sdk.path);
    mgr.list_avds().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn emulator_start(avd_name: String, headless: Option<bool>) -> Result<String, String> {
    let sdk = droidfoundry_adb::discover_sdk()
        .map_err(|e| format!("SDK not found: {e}"))?;
    let mgr = EmulatorManager::new(sdk.path);
    mgr.start(&avd_name, headless.unwrap_or(true), &[])
        .await
        .map_err(|e| e.to_string())?;
    Ok(avd_name)
}

#[tauri::command]
pub async fn emulator_stop(serial: String) -> Result<(), String> {
    let sdk = droidfoundry_adb::discover_sdk()
        .map_err(|e| format!("SDK not found: {e}"))?;
    let mgr = EmulatorManager::new(sdk.path);
    mgr.stop(&serial).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn emulator_wait_ready(serial: String, timeout_sec: Option<u64>) -> Result<u64, String> {
    let sdk = droidfoundry_adb::discover_sdk()
        .map_err(|e| format!("SDK not found: {e}"))?;
    let mgr = EmulatorManager::new(sdk.path);
    mgr.wait_until_ready(&serial, Duration::from_secs(timeout_sec.unwrap_or(300)))
        .await
        .map_err(|e| e.to_string())
}
