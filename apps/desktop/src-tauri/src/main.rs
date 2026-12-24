// DroidFoundry Desktop — Tauri Rust backend commands.
//
// These commands are the typed bridge between the React UI and the
// DroidFoundry Rust Core. No shell execution is exposed.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::device::device_list,
            commands::device::device_info,
            commands::emulator::emulator_list,
            commands::emulator::emulator_start,
            commands::emulator::emulator_stop,
            commands::jobs::job_list,
            commands::jobs::job_get,
            commands::mcp::mcp_status,
            commands::env::env_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
