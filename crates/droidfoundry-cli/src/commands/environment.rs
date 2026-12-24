use crate::EnvCommand;

pub fn run(cmd: &EnvCommand, json: bool) -> std::process::ExitCode {
    use droidfoundry_adb::{discover_adb, discover_sdk};

    match cmd {
        EnvCommand::Inspect => {
            let sdk = discover_sdk().ok();
            let adb = discover_adb().ok();

            let data = serde_json::json!({
                "sdk": sdk.as_ref().map(|s| serde_json::json!({
                    "path": s.path.to_string_lossy(),
                    "platforms": s.platforms,
                    "build_tools": s.build_tools,
                })),
                "adb": adb.as_ref().map(|a| serde_json::json!({
                    "path": a.path.to_string_lossy(),
                })),
            });

            if json {
                println!("{}", serde_json::to_string_pretty(&data).unwrap());
            } else {
                println!("{:#}", data);
            }
            std::process::ExitCode::SUCCESS
        }
        EnvCommand::Check => {
            let mut missing: Vec<&str> = vec![];
            if discover_sdk().is_err() {
                missing.push("Android SDK");
            }
            if discover_adb().is_err() {
                missing.push("ADB");
            }

            if json {
                println!(
                    "{}",
                    serde_json::json!({ "missing": missing, "satisfied": missing.is_empty() })
                );
            } else {
                if missing.is_empty() {
                    println!("All required tools present.");
                } else {
                    println!("Missing: {}", missing.join(", "));
                }
            }
            std::process::ExitCode::SUCCESS
        }
    }
}
