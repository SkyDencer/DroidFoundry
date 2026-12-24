use serde::Serialize;

#[derive(Serialize)]
pub struct EnvStatus {
    pub sdk_found: bool,
    pub adb_path: Option<String>,
    pub platforms: Vec<String>,
}

#[tauri::command]
pub fn env_status() -> EnvStatus {
    match droidfoundry_adb::discover_sdk() {
        Ok(sdk) => {
            let adb = droidfoundry_adb::discover_adb().ok().map(|a| a.path.to_string_lossy().to_string());
            EnvStatus {
                sdk_found: true,
                adb_path: adb,
                platforms: sdk.platforms,
            }
        }
        Err(_) => EnvStatus {
            sdk_found: false,
            adb_path: None,
            platforms: vec![],
        },
    }
}
