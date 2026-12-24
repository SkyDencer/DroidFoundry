use droidfoundry_domain::device::DeviceInfo;
use serde::Serialize;

#[derive(Serialize)]
pub struct DeviceResponse {
    pub devices: Vec<DeviceInfo>,
}

#[tauri::command]
pub async fn device_list() -> Result<DeviceResponse, String> {
    let adb = droidfoundry_adb::discover_adb()
        .map_err(|e| format!("ADB not available: {e}"))?;
    let list = droidfoundry_adb::list_devices(&adb)
        .await
        .map_err(|e| format!("device list failed: {e}"))?;
    Ok(DeviceResponse { devices: list.devices })
}

#[tauri::command]
pub async fn device_info(serial: String) -> Result<DeviceInfo, String> {
    let adb = droidfoundry_adb::discover_adb()
        .map_err(|e| format!("ADB not available: {e}"))?;
    droidfoundry_adb::get_device_info(&adb, &serial)
        .await
        .map_err(|e| format!("device info failed: {e}"))
}
