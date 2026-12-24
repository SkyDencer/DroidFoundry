use crate::AppCommand;

pub fn run(cmd: &AppCommand, json: bool) -> std::process::ExitCode {
    use droidfoundry_adb::discover_adb;

    let adb = match discover_adb() {
        Ok(a) => a,
        Err(e) => {
            println!("adb not available: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };

    match cmd {
        AppCommand::List { serial } => tokio::runtime::Runtime::new().unwrap().block_on(async {
            match droidfoundry_adb::list_packages(&adb, serial).await {
                Ok(pkgs) => {
                    if json {
                        println!("{}", serde_json::to_string_pretty(&pkgs).unwrap());
                    } else {
                        for p in &pkgs {
                            println!("{p}");
                        }
                    }
                    std::process::ExitCode::SUCCESS
                }
                Err(e) => {
                    println!("Error: {e}");
                    std::process::ExitCode::FAILURE
                }
            }
        }),
        AppCommand::Install { serial, apk } => {
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                match droidfoundry_adb::install_apk(&adb, serial, std::path::Path::new(apk)).await {
                    Ok(()) => {
                        if json {
                            println!(
                                "{}",
                                serde_json::json!({ "status": "installed", "package": apk })
                            );
                        } else {
                            println!("APK installed: {apk}");
                        }
                        std::process::ExitCode::SUCCESS
                    }
                    Err(e) => {
                        println!("Error: {e}");
                        std::process::ExitCode::FAILURE
                    }
                }
            })
        }
        AppCommand::Launch { serial, package } => {
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                match droidfoundry_adb::launch_app(&adb, serial, package).await {
                    Ok(()) => {
                        if json {
                            println!(
                                "{}",
                                serde_json::json!({ "status": "launched", "package": package })
                            );
                        } else {
                            println!("Launched: {package}");
                        }
                        std::process::ExitCode::SUCCESS
                    }
                    Err(e) => {
                        println!("Error: {e}");
                        std::process::ExitCode::FAILURE
                    }
                }
            })
        }
    }
}
