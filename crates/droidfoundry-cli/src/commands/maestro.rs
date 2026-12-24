use crate::MaestroCommand;

pub fn run(cmd: &MaestroCommand, json: bool) -> std::process::ExitCode {
    use std::path::Path;

    match cmd {
        MaestroCommand::List { dir } => {
            let search_dir = dir.as_deref().unwrap_or(".");
            let path = Path::new(search_dir);
            if !path.is_dir() {
                println!("Directory not found: {search_dir}");
                return std::process::ExitCode::FAILURE;
            }

            let mut flows: Vec<String> = Vec::new();
            fn walk(dir: &Path, flows: &mut Vec<String>) {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_dir() {
                            walk(&p, flows);
                        } else if p.extension().is_some_and(|e| e == "yaml" || e == "yml") {
                            if let Some(s) = p.to_str() {
                                flows.push(s.to_string());
                            }
                        }
                    }
                }
            }
            walk(path, &mut flows);

            if json {
                println!("{}", serde_json::to_string_pretty(&flows).unwrap());
            } else {
                if flows.is_empty() {
                    println!("No Maestro flows found in '{search_dir}'.");
                }
                for f in &flows {
                    println!("  {f}");
                }
            }
            std::process::ExitCode::SUCCESS
        }
        MaestroCommand::Run { flow, device, .. } => {
            let flow_path = std::path::Path::new(flow);
            if !flow_path.exists() {
                println!("Flow file not found: {flow}");
                return std::process::ExitCode::FAILURE;
            }

            let mut args = vec!["test".to_string()];
            if let Some(dev) = device {
                args.push("--device".to_string());
                args.push(dev.clone());
            }
            args.push(flow.to_string());

            // Run maestro synchronously (blocking is acceptable for a CLI tool)
            use std::process::Command;
            let mut cmd = Command::new("maestro");
            cmd.arg("test");
            if let Some(dev) = device {
                cmd.arg("--device").arg(dev);
            }
            cmd.arg(flow);

            match cmd.output() {
                Ok(out) if out.status.success() => {
                    let output = String::from_utf8_lossy(&out.stdout).to_string();
                    if json {
                        println!(
                            "{}",
                            serde_json::json!({ "status": "completed", "output": output })
                        );
                    } else {
                        print!("{output}");
                    }
                    std::process::ExitCode::SUCCESS
                }
                Ok(out) => {
                    let err = String::from_utf8_lossy(&out.stderr).to_string();
                    println!("Maestro failed: {err}");
                    std::process::ExitCode::FAILURE
                }
                Err(e) => {
                    println!("Failed to run maestro: {e}");
                    std::process::ExitCode::FAILURE
                }
            }
        }
    }
}
