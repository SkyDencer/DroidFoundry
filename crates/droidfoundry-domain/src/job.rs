//! Job domain model and state machine.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// All possible job states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Created,
    Validating,
    Queued,
    Running,
    Cancelling,
    Cancelled,
    Completed,
    Failed,
    TimedOut,
    NeedsApproval,
}

impl JobState {
    /// Returns true if the job is in a terminal state (no further transitions).
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            JobState::Completed | JobState::Failed | JobState::TimedOut | JobState::Cancelled
        )
    }

    /// Returns true if the job is actively running.
    pub fn is_running(&self) -> bool {
        matches!(self, JobState::Running)
    }

    /// Returns true if the job has started but not yet finished.
    pub fn is_active(&self) -> bool {
        matches!(
            self,
            JobState::Validating | JobState::Queued | JobState::Running | JobState::Cancelling
        )
    }
}

/// A typed operation that a job performs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobType {
    EmulatorStart,
    EmulatorStop,
    EmulatorRestart,
    EmulatorCreate,
    EmulatorDelete,
    EmulatorWipeData,
    AppInstall,
    AppUninstall,
    AppClearData,
    MaestroRunFlow,
    LogcatCollect,
    DiagnosticsCollect,
    ProcessSpawn,
}

/// Structured result of a completed job.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JobResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// Artifact IDs produced by this job.
    #[serde(default)]
    pub artifact_ids: Vec<String>,
    /// Arbitrary typed result data.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Error details attached to a failed job.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobError {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
}

/// Full detail record for a job.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobDetail {
    pub id: String,
    pub job_type: JobType,
    pub state: JobState,
    pub created_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<DateTime<Utc>>,
    /// Target ADB serial, if applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_serial: Option<String>,
    /// Progress in [0.0, 1.0].
    pub progress: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_step: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<JobResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JobError>,
}

/// Lightweight summary used in list responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobSummary {
    pub id: String,
    pub job_type: JobType,
    pub state: JobState,
    pub progress: f64,
    pub created_at: DateTime<Utc>,
}

impl std::fmt::Display for JobState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Created => "created",
            Self::Validating => "validating",
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Cancelling => "cancelling",
            Self::Cancelled => "cancelled",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::TimedOut => "timed_out",
            Self::NeedsApproval => "needs_approval",
        };
        f.write_str(s)
    }
}

impl std::str::FromStr for JobState {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "created" => Self::Created,
            "validating" => Self::Validating,
            "queued" => Self::Queued,
            "running" => Self::Running,
            "cancelling" => Self::Cancelling,
            "cancelled" => Self::Cancelled,
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            "timed_out" => Self::TimedOut,
            "needs_approval" => Self::NeedsApproval,
            _ => return Err(format!("unknown job state: {s}")),
        })
    }
}

impl std::fmt::Display for JobType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::EmulatorStart => "emulator.start",
            Self::EmulatorStop => "emulator.stop",
            Self::EmulatorRestart => "emulator.restart",
            Self::EmulatorCreate => "emulator.create",
            Self::EmulatorDelete => "emulator.delete",
            Self::EmulatorWipeData => "emulator.wipe_data",
            Self::AppInstall => "app.install",
            Self::AppUninstall => "app.uninstall",
            Self::AppClearData => "app.clear_data",
            Self::MaestroRunFlow => "maestro.run_flow",
            Self::LogcatCollect => "logcat.collect",
            Self::DiagnosticsCollect => "diagnostics.collect",
            Self::ProcessSpawn => "process.spawn",
        };
        f.write_str(s)
    }
}

/// Validates legal state transitions for the job state machine.
///
/// Returns `Ok(())` if the transition is legal, or `Err` with a
/// descriptive message otherwise.
#[must_use]
pub fn validate_transition(from: JobState, to: JobState) -> Result<(), String> {
    // Terminal states: only idempotent stay is allowed
    if from.is_terminal() && to != from {
        return Err(format!(
            "transition from terminal state {:?} to {:?} is not allowed",
            from, to
        ));
    }

    let legal = match from {
        JobState::Created => matches!(
            to,
            JobState::Validating | JobState::Queued | JobState::Cancelled
        ),
        JobState::Validating => matches!(
            to,
            JobState::Queued | JobState::Failed | JobState::Cancelled | JobState::NeedsApproval
        ),
        JobState::Queued => matches!(
            to,
            JobState::Running | JobState::Cancelled | JobState::NeedsApproval
        ),
        JobState::Running => matches!(
            to,
            JobState::Cancelling
                | JobState::Completed
                | JobState::Failed
                | JobState::TimedOut
                | JobState::NeedsApproval
        ),
        JobState::Cancelling => matches!(
            to,
            JobState::Cancelled | JobState::Completed | JobState::Failed
        ),
        JobState::NeedsApproval => matches!(
            to,
            JobState::Queued | JobState::Cancelled | JobState::Failed
        ),
        // Terminal states: idempotent stay is allowed, everything else rejected above
        JobState::Completed | JobState::Failed | JobState::TimedOut | JobState::Cancelled => {
            to == from
        }
    };

    if legal {
        Ok(())
    } else {
        Err(format!("invalid state transition: {:?} -> {:?}", from, to))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_created_to_validating() {
        assert!(validate_transition(JobState::Created, JobState::Validating).is_ok());
    }

    #[test]
    fn test_created_to_running_is_invalid() {
        assert!(validate_transition(JobState::Created, JobState::Running).is_err());
    }

    #[test]
    fn test_running_to_completed() {
        assert!(validate_transition(JobState::Running, JobState::Completed).is_ok());
    }

    #[test]
    fn test_completed_to_running_is_invalid() {
        assert!(validate_transition(JobState::Completed, JobState::Running).is_err());
    }

    #[test]
    fn test_terminal_states_are_final() {
        for terminal in [
            JobState::Completed,
            JobState::Failed,
            JobState::TimedOut,
            JobState::Cancelled,
        ] {
            assert!(terminal.is_terminal());
            for other in [JobState::Completed, JobState::Failed] {
                if other == terminal {
                    // Idempotent stay is allowed
                    assert!(validate_transition(terminal, other).is_ok());
                } else {
                    assert!(validate_transition(terminal, other).is_err());
                }
            }
        }
    }

    #[test]
    fn test_needs_approval_flow() {
        assert!(validate_transition(JobState::Queued, JobState::NeedsApproval).is_ok());
        assert!(validate_transition(JobState::NeedsApproval, JobState::Queued).is_ok());
        assert!(validate_transition(JobState::NeedsApproval, JobState::Cancelled).is_ok());
    }

    #[test]
    fn test_job_state_serialization() {
        let json = serde_json::to_string(&JobState::Completed).unwrap();
        assert_eq!(json, "\"completed\"");
    }

    #[test]
    fn test_job_result_serde() {
        let result = JobResult {
            exit_code: Some(0),
            output: None,
            artifact_ids: vec!["art-1".into()],
            extra: BTreeMap::new(),
        };
        let json = serde_json::to_string(&result).unwrap();
        let back: JobResult = serde_json::from_str(&json).unwrap();
        assert_eq!(back.exit_code, Some(0));
        assert_eq!(back.artifact_ids, vec!["art-1".to_string()]);
    }
}
