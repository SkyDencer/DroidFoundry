use crate::AutomationCommand;

pub fn run(cmd: &AutomationCommand, json: bool) -> std::process::ExitCode {
    use droidfoundry_adb::discover_adb;

    let adb = match discover_adb() {
        Ok(a) => a,
        Err(e) => {
            println!("adb not available: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };

    match cmd {
        AutomationCommand::Providers => {
            let providers = vec!["adb_uiautomator", "maestro"];
            if json {
                println!("{}", serde_json::to_string_pretty(&providers).unwrap());
            } else {
                for p in &providers {
                    println!("  {p}");
                }
            }
            std::process::ExitCode::SUCCESS
        }
        AutomationCommand::Observe { serial } => {
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                match droidfoundry_adb::dump_ui_hierarchy(&adb, serial).await {
                    Ok(xml) => {
                        if json {
                            println!("{}", serde_json::json!({ "hierarchy": xml }));
                        } else {
                            println!("{xml}");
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
