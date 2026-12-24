use crate::EmulatorCommand;

fn format_state(s: &droidfoundry_emulator::AvdState) -> String {
    match s {
        droidfoundry_emulator::AvdState::Stopped => "stopped".to_string(),
        droidfoundry_emulator::AvdState::Starting => "starting".to_string(),
        droidfoundry_emulator::AvdState::Ready => "ready".to_string(),
        droidfoundry_emulator::AvdState::Failed => "failed".to_string(),
    }
}

pub fn run(cmd: &EmulatorCommand, json: bool) -> std::process::ExitCode {
    use droidfoundry_adb::discover_sdk;
    use droidfoundry_emulator::EmulatorManager;

    match cmd {
        EmulatorCommand::List => {
            let sdk = match discover_sdk() {
                Ok(s) => s,
                Err(e) => {
                    println!("SDK not found: {e}");
                    return std::process::ExitCode::FAILURE;
                }
            };
            let mgr = EmulatorManager::new(sdk.path);
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                match mgr.list_avds().await {
                    Ok(avds) => {
                        if json {
                            println!("{}", serde_json::to_string_pretty(&avds).unwrap());
                        } else {
                            if avds.is_empty() {
                                println!("No AVDs found.");
                            }
                            for a in &avds {
                                println!("  {}  [{}]", a.name, format_state(&a.state));
                            }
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
        EmulatorCommand::Start { avd, headless } => {
            let sdk = discover_sdk().unwrap();
            let mgr = EmulatorManager::new(sdk.path);
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                match mgr.start(avd, *headless, &[]).await {
                    Ok(()) => {
                        if json {
                            println!("{}", serde_json::json!({ "status": "started", "avd": avd }));
                        } else {
                            println!("Emulator '{avd}' starting.");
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
        EmulatorCommand::Stop { serial } => {
            let sdk = discover_sdk().unwrap();
            let mgr = EmulatorManager::new(sdk.path);
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                match mgr.stop(serial).await {
                    Ok(()) => {
                        if json {
                            println!(
                                "{}",
                                serde_json::json!({ "status": "stopped", "serial": serial })
                            );
                        } else {
                            println!("Emulator {serial} stopped.");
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
        EmulatorCommand::Create { name, image } => {
            let sdk = discover_sdk().unwrap();
            let mgr = EmulatorManager::new(sdk.path);
            let params = droidfoundry_emulator::CreateAvdParams {
                name: name.clone(),
                image: image.clone(),
                ..Default::default()
            };
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                match mgr.create_avd(&params).await {
                    Ok(()) => {
                        if json {
                            println!(
                                "{}",
                                serde_json::json!({ "status": "created", "avd": name })
                            );
                        } else {
                            println!("AVD '{name}' created.");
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
