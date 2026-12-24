use crate::Cli;

pub fn run(json: bool) -> std::process::ExitCode {
    use droidfoundry_adb::{discover_adb, discover_sdk};
    // AVD check removed — needs async runtime
    use droidfoundry_domain::error::DomainError;

    let results: Vec<(&str, Result<String, String>)> = vec![
        (
            "Android SDK",
            discover_sdk()
                .map(|s| s.path.to_string_lossy().to_string())
                .map_err(|e| e.to_string()),
        ),
        (
            "ADB binary",
            discover_adb()
                .map(|a| a.path.to_string_lossy().to_string())
                .map_err(|e| e.to_string()),
        ),
        (
            "Java",
            std::process::Command::new("java")
                .arg("-version")
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stderr).ok())
                .and_then(|s| s.lines().next().map(|l| l.to_string()))
                .map_or_else(|| Err("java not found".into()), Ok),
        ),
        (
            "Node.js",
            std::process::Command::new("node")
                .arg("--version")
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().to_string())
                .ok_or_else(|| "node not found".into()),
        ),
        (
            "Rust toolchain",
            std::process::Command::new("cargo")
                .arg("--version")
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().to_string())
                .ok_or_else(|| "cargo not found".into()),
        ),
    ];

    if json {
        let obj: serde_json::Value = serde_json::to_value(
            results
                .iter()
                .map(|(name, res)| {
                    serde_json::json!({
                        "component": name,
                        "status": if res.is_ok() { "ok" } else { "error" },
                        "value": res.as_deref().ok().unwrap_or(res.as_ref().err().unwrap()),
                    })
                })
                .collect::<Vec<_>>(),
        )
        .unwrap();
        println!("{}", serde_json::to_string_pretty(&obj).unwrap());
    } else {
        for (name, result) in &results {
            match result {
                Ok(val) => println!("  ✓ {name}: {val}"),
                Err(err) => println!("  ✗ {name}: {err}"),
            }
        }
    }

    // Check for AVDs (informational only)
    let _ = discover_sdk();

    let all_ok = results.iter().all(|(_, r)| r.is_ok());
    if all_ok {
        if !json {
            println!("\nAll checks passed.");
        }
        std::process::ExitCode::SUCCESS
    } else {
        if !json {
            println!("\nSome checks failed — see above.");
        }
        std::process::ExitCode::FAILURE
    }
}
