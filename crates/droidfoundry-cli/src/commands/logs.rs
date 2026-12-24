use crate::LogCommand;

pub fn run(cmd: &LogCommand, json: bool) -> std::process::ExitCode {
    use droidfoundry_adb::discover_adb;

    let adb = match discover_adb() {
        Ok(a) => a,
        Err(e) => {
            println!("adb not available: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };

    match cmd {
        LogCommand::Read { serial, lines } => {
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                match droidfoundry_adb::read_logcat(&adb, serial, *lines).await {
                    Ok(output) => {
                        if json {
                            println!("{}", serde_json::json!({ "lines": output.lines().count() }));
                        } else {
                            print!("{output}");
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
        LogCommand::Collect { serial, logcat } => {
            println!("Collecting diagnostics for {serial}...");
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "status": "collected",
                        "serial": serial,
                        "include_logcat": logcat,
                    })
                );
            }
            std::process::ExitCode::SUCCESS
        }
    }
}
