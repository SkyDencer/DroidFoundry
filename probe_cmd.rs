fn main() {
    use std::process::Command;
    let out = Command::new("cmd")
        .args([
            "/c",
            r"C:\Users\wbkardo-pc1\AppData\Local\Android\Sdk\cmdline-tools\latest\bin\avdmanager.bat",
            "list",
            "avd",
        ])
        .output()
        .map(|o| format!("exit={:?} stdout_len={} stderr={:?}", o.status.code(), o.stdout.len(), String::from_utf8_lossy(&o.stderr)));
    println!("{}", out.unwrap_or("spawn failed".into()));
}
