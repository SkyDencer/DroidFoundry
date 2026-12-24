//! Job scheduler — in-memory job store with state machine enforcement.
//!
//! Jobs are the primary unit of work in DroidFoundry. Every long-running
//! operation (emulator start, Maestro flow, APK install) is tracked as a
//! Job with a validated state machine.

use droidfoundry_domain::error::DomainError;
use droidfoundry_domain::job::{validate_transition, JobDetail, JobState, JobSummary, JobType};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Shared job store.
pub type JobStore = Arc<RwLock<JobStoreInner>>;

pub struct JobStoreInner {
    jobs: HashMap<String, JobDetail>,
    /// Creation sequence per job ID — stable insertion order (UUIDs are random).
    seq_jobs: HashMap<String, u64>,
    /// Monotonic counter.
    seq: u64,
}

impl JobStoreInner {
    pub fn new() -> Self {
        Self {
            jobs: HashMap::new(),
            seq_jobs: HashMap::new(),
            seq: 0,
        }
    }

    /// Create a new job in the Created state.
    pub fn create_job(&mut self, job_type: JobType, target_serial: Option<&str>) -> JobDetail {
        let id = Uuid::new_v4().to_string();
        let seq = self.seq;
        self.seq += 1;
        let job = JobDetail {
            id: id.clone(),
            job_type,
            state: JobState::Created,
            created_at: chrono::Utc::now(),
            started_at: None,
            ended_at: None,
            target_serial: target_serial.map(|s| s.to_string()),
            progress: 0.0,
            current_step: None,
            result: None,
            error: None,
        };
        self.seq_jobs.insert(id.clone(), seq);
        self.jobs.insert(id, job.clone());
        job
    }

    /// Transition a job to a new state, validating the transition.
    pub fn transition(&mut self, job_id: &str, to: JobState) -> Result<JobDetail, DomainError> {
        let job = self
            .jobs
            .get_mut(job_id)
            .ok_or_else(|| DomainError::InvalidInput(format!("unknown job: {}", job_id)))?;

        validate_transition(job.state, to).map_err(|msg| DomainError::InvalidInput(msg))?;

        job.state = to;
        if to == JobState::Running {
            job.started_at = Some(chrono::Utc::now());
        }
        if to.is_terminal() {
            job.ended_at = Some(chrono::Utc::now());
        }

        Ok(job.clone())
    }

    /// Update job progress (0.0–1.0) and current step description.
    pub fn set_progress(
        &mut self,
        job_id: &str,
        progress: f64,
        step: Option<&str>,
    ) -> Result<(), DomainError> {
        let job = self
            .jobs
            .get_mut(job_id)
            .ok_or_else(|| DomainError::InvalidInput(format!("unknown job: {}", job_id)))?;
        job.progress = progress.clamp(0.0, 1.0);
        if let Some(s) = step {
            job.current_step = Some(s.to_string());
        }
        Ok(())
    }

    /// Get a job by ID.
    pub fn get(&self, job_id: &str) -> Option<&JobDetail> {
        self.jobs.get(job_id)
    }

    /// List all jobs, optionally filtered by state.
    pub fn list(&self, state: Option<JobState>) -> Vec<JobDetail> {
        self.jobs
            .values()
            .filter(|j| state.is_none_or(|s| s == j.state))
            .cloned()
            .collect()
    }

    /// List job summaries (lightweight), newest first (by creation order).
    pub fn list_summaries(&self, limit: Option<usize>) -> Vec<JobSummary> {
        let mut entries: Vec<JobSummary> = self
            .jobs
            .values()
            .map(|j| JobSummary {
                id: j.id.clone(),
                job_type: j.job_type,
                state: j.state,
                progress: j.progress,
                created_at: j.created_at,
            })
            .collect();
        // Stable sort by creation sequence (reverse = newest first)
        entries.sort_by(|a, b| {
            let sa = self.seq_jobs.get(&a.id).copied().unwrap_or(0);
            let sb = self.seq_jobs.get(&b.id).copied().unwrap_or(0);
            sb.cmp(&sa)
        });
        if let Some(n) = limit {
            entries.truncate(n);
        }
        entries
    }

    pub fn count(&self) -> usize {
        self.jobs.len()
    }
}

impl Default for JobStoreInner {
    fn default() -> Self {
        Self::new()
    }
}

/// Create a new shared job store.
pub fn new_job_store() -> JobStore {
    Arc::new(RwLock::new(JobStoreInner::new()))
}

/// A typed, cancellable job handle for long-running operations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobHandle {
    pub job_id: String,
    pub job_type: JobType,
}

/// Result of a completed or failed job (for event emission).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobOutcome {
    pub job_id: String,
    pub state: JobState,
    pub progress: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_job() {
        let store = new_job_store();
        let mut guard = store.write().await;
        let job = guard.create_job(JobType::EmulatorStart, Some("emulator-5554"));
        assert_eq!(job.state, JobState::Created);
        assert_eq!(job.target_serial.as_deref(), Some("emulator-5554"));
        assert_eq!(guard.count(), 1);
    }

    #[tokio::test]
    async fn test_job_transition_lifecycle() {
        let store = new_job_store();
        let mut guard = store.write().await;
        let job = guard.create_job(JobType::MaestroRunFlow, None);
        let id = job.id.clone();

        guard.transition(&id, JobState::Queued).unwrap();
        guard.transition(&id, JobState::Running).unwrap();
        guard.transition(&id, JobState::Completed).unwrap();

        let final_state = guard.get(&id).unwrap().state;
        assert_eq!(final_state, JobState::Completed);
        assert!(guard.get(&id).unwrap().ended_at.is_some());
    }

    #[tokio::test]
    async fn test_invalid_transition_rejected() {
        let store = new_job_store();
        let mut guard = store.write().await;
        let job = guard.create_job(JobType::EmulatorStop, None);
        let id = job.id.clone();

        // Created -> Running is not allowed
        let err = guard.transition(&id, JobState::Running).unwrap_err();
        assert!(matches!(err, DomainError::InvalidInput(_)));
    }

    #[tokio::test]
    async fn test_terminal_state_rejects_further_transitions() {
        let store = new_job_store();
        let mut guard = store.write().await;
        let job = guard.create_job(JobType::AppInstall, None);
        let id = job.id.clone();

        guard.transition(&id, JobState::Queued).unwrap();
        guard.transition(&id, JobState::Running).unwrap();
        guard.transition(&id, JobState::Failed).unwrap();

        // Failed is terminal — cannot go to Running
        assert!(guard.transition(&id, JobState::Running).is_err());
    }

    #[tokio::test]
    async fn test_set_progress() {
        let store = new_job_store();
        let mut guard = store.write().await;
        let job = guard.create_job(JobType::MaestroRunFlow, None);
        let id = job.id.clone();
        guard.transition(&id, JobState::Queued).unwrap();
        guard.transition(&id, JobState::Running).unwrap();

        guard.set_progress(&id, 0.5, Some("Step 3/7")).unwrap();
        let detail = guard.get(&id).unwrap();
        assert_eq!(detail.progress, 0.5);
        assert_eq!(detail.current_step.as_deref(), Some("Step 3/7"));
    }

    #[tokio::test]
    async fn test_list_summaries_newest_first() {
        let store = new_job_store();
        let mut guard = store.write().await;
        let j1 = guard.create_job(JobType::EmulatorStart, None);
        let j2 = guard.create_job(JobType::EmulatorStop, None);

        let summaries = guard.list_summaries(None);
        assert_eq!(summaries.len(), 2);
        assert_eq!(summaries[0].id, j2.id); // newest first
        assert_eq!(summaries[1].id, j1.id);
    }

    #[tokio::test]
    async fn test_job_handle_serialization() {
        let h = JobHandle {
            job_id: "job-1".into(),
            job_type: JobType::MaestroRunFlow,
        };
        let json = serde_json::to_string(&h).unwrap();
        let back: JobHandle = serde_json::from_str(&json).unwrap();
        assert_eq!(back.job_id, "job-1");
    }
}
