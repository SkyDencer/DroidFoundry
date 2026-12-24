//! Diagnostics collection — crash reports, diagnostic bundles, log aggregation.

use droidfoundry_domain::artifact::ArtifactType;
use droidfoundry_domain::error::DomainError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A structured crash record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrashRecord {
    pub package: String,
    pub crash_type: CrashType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stack_trace: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal: Option<String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_action: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CrashType {
    /// Confirmed via `am` crash dump.
    Confirmed,
    /// Inferred from logcat (app disappeared / ANR).
    Inferred,
}

/// A diagnostic bundle — a portable collection of context for a single incident.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticBundle {
    pub id: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub device_serial: Option<String>,
    pub app_package: Option<String>,
    /// Crashes detected in the collection window.
    pub crashes: Vec<CrashRecord>,
    /// Logcat excerpt (bounded).
    pub logcat_excerpt: Vec<String>,
    /// Screenshot artifact IDs.
    pub screenshot_artifact_ids: Vec<String>,
    /// UI hierarchy artifact ID, if captured.
    pub ui_hierarchy_artifact_id: Option<String>,
    /// Device properties snapshot.
    pub device_props: BTreeMap<String, String>,
}

impl DiagnosticBundle {
    pub fn new(device_serial: Option<String>, app_package: Option<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            created_at: chrono::Utc::now(),
            device_serial,
            app_package,
            crashes: Vec::new(),
            logcat_excerpt: Vec::new(),
            screenshot_artifact_ids: Vec::new(),
            ui_hierarchy_artifact_id: None,
            device_props: BTreeMap::new(),
        }
    }

    /// Add a crash to the bundle.
    pub fn add_crash(&mut self, crash: CrashRecord) {
        self.crashes.push(crash);
    }

    /// Add a bounded logcat excerpt.
    pub fn add_logcat_lines(&mut self, lines: Vec<String>) {
        // Cap at 5000 lines to keep bundles portable
        self.logcat_excerpt = lines.into_iter().take(5000).collect();
    }

    /// Serialize to JSON string (for artifact storage).
    pub fn to_json(&self) -> Result<String, DomainError> {
        serde_json::to_string_pretty(self)
            .map_err(|e| DomainError::Internal(format!("bundle serialize: {}", e)))
    }
}

/// Parse a logcat line into a structured entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: Option<String>,
    pub pid: Option<u32>,
    pub tid: Option<u32>,
    pub level: LogLevel,
    pub tag: String,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum LogLevel {
    Verbose,
    Debug,
    Info,
    Warning,
    Error,
    Fatal,
}

impl LogLevel {
    pub fn from_char(c: &str) -> Self {
        match c.to_uppercase().as_str() {
            "V" => Self::Verbose,
            "D" => Self::Debug,
            "I" => Self::Info,
            "W" => Self::Warning,
            "E" => Self::Error,
            "F" => Self::Fatal,
            _ => Self::Info,
        }
    }
}

/// Parse a standard logcat line: `MM-DD HH:MM:SS.mmm  PID  TID L TAG: message`
pub fn parse_logcat_line(line: &str) -> Option<LogEntry> {
    // Modern logcat format: "01-15 10:20:30.123  1234  5678 I TAG: message"
    let parts: Vec<&str> = line.splitn(7, ' ').collect();
    if parts.len() < 5 {
        return None;
    }

    let timestamp = format!("{} {}", parts[0], parts[1]);
    let pid = parts.get(2)?.parse().ok();
    let tid = parts.get(3)?.parse().ok();
    let level = LogLevel::from_char(parts[4]);
    let rest = parts[5..].join(" ");

    // Split tag from message at first ':'
    let (tag, message) = match rest.find(':') {
        Some(idx) => (&rest[..idx], rest[idx + 1..].trim()),
        None => (rest.as_str(), ""),
    };

    Some(LogEntry {
        timestamp: Some(timestamp),
        pid,
        tid,
        level,
        tag: tag.trim().to_string(),
        message: message.to_string(),
    })
}

/// Detect crashes in a logcat excerpt.
pub fn detect_crashes(log_lines: &[String]) -> Vec<CrashRecord> {
    let mut crashes = Vec::new();

    for line in log_lines {
        // Look for AndroidRuntime FATAL EXCEPTION lines
        if line.contains("FATAL EXCEPTION") || line.contains("Fatal signal") {
            crashes.push(CrashRecord {
                package: String::new(),
                crash_type: CrashType::Confirmed,
                stack_trace: None,
                signal: line.contains("Fatal signal").then(|| "signal".to_string()),
                timestamp: chrono::Utc::now(),
                app_version: None,
                last_action: None,
            });
        }
        // ANR detection
        else if line.contains("ANR in") {
            crashes.push(CrashRecord {
                package: String::new(),
                crash_type: CrashType::Inferred,
                stack_trace: None,
                signal: None,
                timestamp: chrono::Utc::now(),
                app_version: None,
                last_action: Some("ANR".to_string()),
            });
        }
    }

    crashes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_logcat_line_basic() {
        let line = "01-15 10:20:30.123 1234 5678 I ActivityManager: Start proc com.example";
        let entry = parse_logcat_line(line).unwrap();
        assert_eq!(entry.tag, "ActivityManager");
        assert_eq!(entry.level, LogLevel::Info);
        assert_eq!(entry.pid, Some(1234));
        assert_eq!(entry.tid, Some(5678));
        assert!(entry.message.contains("Start proc"));
    }

    #[test]
    fn test_parse_logcat_line_error() {
        let line = "01-15 10:20:30.123 1234 5678 E AndroidRuntime: FATAL EXCEPTION";
        let entry = parse_logcat_line(line).unwrap();
        assert_eq!(entry.level, LogLevel::Error);
        assert_eq!(entry.tag, "AndroidRuntime");
    }

    #[test]
    fn test_parse_logcat_line_invalid() {
        assert!(parse_logcat_line("not a logcat line").is_none());
    }

    #[test]
    fn test_detect_crashes_fatal() {
        let lines = vec![
            "01-15 10:20:30.123  1234  5678 E AndroidRuntime: FATAL EXCEPTION: main".to_string(),
            "01-15 10:20:30.124  1234  5678 I ActivityManager: Process died".to_string(),
        ];
        let crashes = detect_crashes(&lines);
        assert_eq!(crashes.len(), 1);
        assert_eq!(crashes[0].crash_type, CrashType::Confirmed);
    }

    #[test]
    fn test_detect_crashes_anr() {
        let lines = vec![
            "01-15 10:20:30.123  1234  5678 I ActivityManager: ANR in com.example (com.example/.MainActivity)".to_string(),
        ];
        let crashes = detect_crashes(&lines);
        assert_eq!(crashes.len(), 1);
        assert_eq!(crashes[0].crash_type, CrashType::Inferred);
    }

    #[test]
    fn test_detect_crashes_none() {
        let lines =
            vec!["01-15 10:20:30.123  1234  5678 I ActivityManager: normal line".to_string()];
        let crashes = detect_crashes(&lines);
        assert!(crashes.is_empty());
    }

    #[test]
    fn test_diagnostic_bundle_new() {
        let bundle =
            DiagnosticBundle::new(Some("emulator-5554".into()), Some("com.example".into()));
        assert!(!bundle.id.is_empty());
        assert_eq!(bundle.device_serial.as_deref(), Some("emulator-5554"));
    }

    #[test]
    fn test_diagnostic_bundle_to_json() {
        let mut bundle = DiagnosticBundle::new(None, None);
        bundle.add_crash(CrashRecord {
            package: "com.example".into(),
            crash_type: CrashType::Confirmed,
            stack_trace: Some("java.lang.NullPointerException".into()),
            signal: None,
            timestamp: chrono::Utc::now(),
            app_version: Some("1.0.0".into()),
            last_action: None,
        });
        let json = bundle.to_json().unwrap();
        let back: DiagnosticBundle = serde_json::from_str(&json).unwrap();
        assert_eq!(back.crashes.len(), 1);
    }

    #[test]
    fn test_log_level_from_char() {
        assert_eq!(LogLevel::from_char("E"), LogLevel::Error);
        assert_eq!(LogLevel::from_char("I"), LogLevel::Info);
        assert_eq!(LogLevel::from_char("F"), LogLevel::Fatal);
        assert_eq!(LogLevel::from_char("W"), LogLevel::Warning);
    }

    #[test]
    fn test_log_entry_serde() {
        let entry = LogEntry {
            timestamp: Some("01-15 10:20:30".into()),
            pid: Some(1234),
            tid: Some(5678),
            level: LogLevel::Error,
            tag: "Test".into(),
            message: "Something failed".into(),
        };
        let json = serde_json::to_string(&entry).unwrap();
        let back: LogEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tag, "Test");
        assert_eq!(back.level, LogLevel::Error);
    }
}
