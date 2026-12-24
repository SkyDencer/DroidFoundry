use crate::DeviceCommand;

pub fn run(cmd: &DeviceCommand, json: bool) -> std::process::ExitCode {
    use droidfoundry_adb::discover_adb;

    match cmd {
        DeviceCommand::List => {
            let adb = match discover_adb() {
                Ok(a) => a,
                Err(e) => { println!("adb not available: {e}"); return std::process::ExitCode::FAILURE; }
            };

            tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(async {
                    let devices = droidfoundry_adb::list_devices(&adb).await;
                    match devices {
                        Ok(list) => {
                            if json {
                                println!("{}", serde_json::to_string_pretty(&list).unwrap());
                            } else {
                                if list.devices.is_empty() {
                                    println!("No devices found.");
                                }
                                for d in &list.devices {
                                    let kind = if d.is_emulator() { "emulator" } else { "physical" };
                                    println!("  {}  [{:?}]  ({})", d.serial, d.state, kind);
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
        DeviceCommand::Info { serial } => {
            let adb = discover_adb().unwrap();
            tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(async {
                    match droidfoundry_adb::get_device_info(&adb, serial).await {
                        Ok(info) => {
                            if json {
                                println!("{}", serde_json::to_string_pretty(&info).unwrap());
                            } else {
                                println!("{:#?}", info);
                            }
                            std::process::ExitCode::SUCCESS
                        }
                        Err(e) => { println!("Error: {e}"); std::process::ExitCode::FAILURE }
                    }
                })
        }
    }
}
