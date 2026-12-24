use serde::Serialize;

#[derive(Serialize)]
pub struct McpStatus {
    pub server: String,
    pub version: String,
    pub transport: String,
    pub core_running: bool,
}

#[tauri::command]
pub fn mcp_status() -> McpStatus {
    McpStatus {
        server: "droidfoundry-mcp".into(),
        version: "0.1.0".into(),
        transport: "stdio".into(),
        core_running: false, // will be updated when Core IPC is live
    }
}
