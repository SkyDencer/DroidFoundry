fn main() {
    use std::process::{Command, Stdio};
    // Simulate: spawn cmd /c avdmanager.bat list avd with INHERITED env
    let out = Command::new("cmd")
        .args(["/c", r"C:\Users\wbkardo-pc1\AppData\Local\Android\Sdk\cmdline-tools\latest\bin\avdmanager.bat", "list", "avd"])
        .output()
        .map(|o| format!("exit={:?} stdout_len={} stderr={:?}", o.status.code(), o.stdout.len(), String::from_utf8_lossy(&o.stderr)));
    println!("inherited-env: {}", out.unwrap_or("spawn failed".into()));

    // Now with a STRIPPED env (like a service / fresh tokio runtime might see)
    let out2 = Command::new("cmd")
        .args(["/c", r"C:\Users\wbkardo-pc1\AppData\Local\Android\Sdk\cmdline-tools\latest\bin\avdmanager.bat", "list", "avd"])
        .env_clear()
        .env("PATH", r"C:\Windows\system32;C:\Windows")
        .output()
        .map(|o| format!("exit={:?} stdout_len={} stderr={:?}", o.status.code(), o.stdout.len(), String::from_utf8_lossy(&o.stderr).chars().take(150).collect::<String>()));
    println!("stripped-env:  {}", out2.unwrap_or("spawn failed".into()));
}
