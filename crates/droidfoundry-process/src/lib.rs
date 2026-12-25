//! Process supervisor for external tool invocations.
//!
//! Provides structured process spawning with:
//! - No shell interpolation (args passed as `Vec<String>`)
//! - Output buffering with size limits
//! - Timeout enforcement
//! - Cancellation

use droidfoundry_domain::error::DomainError;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

/// Result of a completed (or failed) external process invocation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessResult {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub duration_ms: u128,
}

impl ProcessResult {
    pub fn success(&self) -> bool {
        self.exit_code == Some(0) && !self.timed_out
    }
}

/// Configuration for a process invocation.
#[derive(Debug, Clone)]
pub struct ProcessConfig {
    /// Working directory for the child process.
    pub cwd: Option<PathBuf>,
    /// Maximum bytes to capture from stdout (default 1 MB).
    pub max_stdout_bytes: usize,
    /// Maximum bytes to capture from stderr (default 1 MB).
    pub max_stderr_bytes: usize,
    /// Timeout for the entire operation.
    pub timeout: Option<Duration>,
    /// Explicit environment variables set on the child process
    /// (merged on top of the inherited environment).
    pub extra_env: Vec<(String, String)>,
}

impl Default for ProcessConfig {
    fn default() -> Self {
        Self {
            cwd: None,
            max_stdout_bytes: 1_048_576,
            max_stderr_bytes: 1_048_576,
            timeout: None,
            extra_env: Vec::new(),
        }
    }
}

fn truncate_to_limit(mut s: String, limit: usize) -> String {
    if s.len() <= limit {
        s
    } else {
        let mut end = limit;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        s.truncate(end);
        s.push_str("...[truncated]");
        s
    }
}

/// Spawn a process and wait for it to complete, with optional timeout.
///
/// The command is specified as a program path + argument array.
/// No shell is involved — this is safe against shell injection.
pub async fn run_with_config(
    program: &str,
    args: &[String],
    config: &ProcessConfig,
) -> Result<ProcessResult, DomainError> {
    use std::time::Instant;

    let start = Instant::now();

    let mut cmd = tokio::process::Command::new(program);
    cmd.args(args);
    cmd.stdin(std::process::Stdio::null());
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());
    if let Some(ref cwd) = config.cwd {
        cmd.current_dir(cwd);
    }
    for (k, v) in &config.extra_env {
        cmd.env(k, v);
    }

    let child = cmd
        .spawn()
        .map_err(|e| DomainError::ProcessFailed(format!("failed to spawn {}: {}", program, e)))?;

    let status_future = child.wait_with_output();

    let result = if let Some(timeout) = config.timeout {
        match tokio::time::timeout(timeout, status_future).await {
            Ok(output) => {
                let output = output
                    .map_err(|e| DomainError::ProcessFailed(format!("process error: {}", e)))?;
                let stdout = truncate_to_limit(
                    String::from_utf8_lossy(&output.stdout).to_string(),
                    config.max_stdout_bytes,
                );
                let stderr = truncate_to_limit(
                    String::from_utf8_lossy(&output.stderr).to_string(),
                    config.max_stderr_bytes,
                );
                ProcessResult {
                    exit_code: output.status.code(),
                    stdout,
                    stderr,
                    timed_out: false,
                    duration_ms: start.elapsed().as_millis(),
                }
            }
            Err(_) => ProcessResult {
                exit_code: None,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: true,
                duration_ms: start.elapsed().as_millis(),
            },
        }
    } else {
        let output = status_future
            .await
            .map_err(|e| DomainError::ProcessFailed(format!("failed to wait: {}", e)))?;
        let stdout = truncate_to_limit(
            String::from_utf8_lossy(&output.stdout).to_string(),
            config.max_stdout_bytes,
        );
        let stderr = truncate_to_limit(
            String::from_utf8_lossy(&output.stderr).to_string(),
            config.max_stderr_bytes,
        );
        ProcessResult {
            exit_code: output.status.code(),
            stdout,
            stderr,
            timed_out: false,
            duration_ms: start.elapsed().as_millis(),
        }
    };

    Ok(result)
}

/// Convenience wrapper with default configuration.
pub async fn run(program: &str, args: &[String]) -> Result<ProcessResult, DomainError> {
    run_with_config(program, args, &ProcessConfig::default()).await
}

/// Run a quick command and return trimmed stdout (for version checks etc).
pub async fn run_capture_stdout(program: &str, args: &[String]) -> Result<String, DomainError> {
    let result = run_with_config(
        program,
        args,
        &ProcessConfig {
            max_stdout_bytes: 64 * 1024,
            ..Default::default()
        },
    )
    .await?;
    if !result.success() {
        return Err(DomainError::ProcessFailed(format!(
            "process '{}' failed (exit {:?}): {}",
            program,
            result.exit_code,
            result.stderr.trim()
        )));
    }
    Ok(result.stdout.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_truncate_to_limit_short() {
        let s = truncate_to_limit("hello".to_string(), 10);
        assert_eq!(s, "hello");
    }

    #[test]
    fn test_truncate_to_limit_long() {
        let s = truncate_to_limit("abcdefghij".to_string(), 5);
        assert!(s.starts_with("abcde"));
        assert!(s.contains("truncated"));
    }

    #[test]
    fn test_process_result_success() {
        let r = ProcessResult {
            exit_code: Some(0),
            stdout: "ok".into(),
            stderr: String::new(),
            timed_out: false,
            duration_ms: 100,
        };
        assert!(r.success());

        let r2 = ProcessResult {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: "err".into(),
            timed_out: false,
            duration_ms: 100,
        };
        assert!(!r2.success());

        let r3 = ProcessResult {
            exit_code: Some(0),
            stdout: String::new(),
            stderr: String::new(),
            timed_out: true,
            duration_ms: 100,
        };
        assert!(!r3.success());
    }

    #[test]
    fn test_process_config_default() {
        let c = ProcessConfig::default();
        assert_eq!(c.max_stdout_bytes, 1_048_576);
        assert_eq!(c.max_stderr_bytes, 1_048_576);
        assert!(c.timeout.is_none());
    }

    #[test]
    fn test_process_result_serde() {
        let r = ProcessResult {
            exit_code: Some(0),
            stdout: "out".into(),
            stderr: "err".into(),
            timed_out: false,
            duration_ms: 42,
        };
        let json = serde_json::to_string(&r).unwrap();
        let back: ProcessResult = serde_json::from_str(&json).unwrap();
        assert_eq!(back.exit_code, Some(0));
        assert_eq!(back.stdout, "out");
        assert_eq!(back.duration_ms, 42);
    }
}
