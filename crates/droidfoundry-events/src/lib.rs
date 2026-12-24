//! DroidFoundry event model — versioned event types for the event bus.
//!
//! All events are pushed by the Core to IPC clients. Clients that miss
//! events should resync via the corresponding `*.list` or `*.get_state`
//! method.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Current event schema version.
pub const EVENT_VERSION: u32 = 1;

/// A typed event envelope pushed to all IPC clients.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    /// Stable event type string, e.g. `event.device.connected`.
    pub r#type: String,
    /// Schema version of this event.
    #[serde(rename = "version")]
    pub version: u32,
    /// UTC timestamp when the event was emitted.
    pub ts: DateTime<Utc>,
    /// Opaque correlation ID (useful for tracing a request → response chain).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    /// Typed payload.
    pub payload: EventPayload,
}

/// All event payload variants.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EventPayload {
    // ── Device events ──────────────────────────────────────────────
    DeviceConnected {
        serial: String,
    },
    DeviceDisconnected {
        serial: String,
    },
    DeviceStateChanged {
        serial: String,
        from: String,
        to: String,
    },

    // ── Emulator events ────────────────────────────────────────────
    EmulatorStarting {
        avd_name: String,
        serial: Option<String>,
        job_id: Option<String>,
    },
    EmulatorReady {
        serial: String,
        avd_name: Option<String>,
        boot_time_secs: u64,
    },
    EmulatorFailed {
        serial: Option<String>,
        avd_name: Option<String>,
        job_id: Option<String>,
        error: String,
    },
    EmulatorStopped {
        serial: String,
    },

    // ── Job events ─────────────────────────────────────────────────
    JobCreated {
        job_id: String,
        job_type: String,
        target_serial: Option<String>,
    },
    JobStarted {
        job_id: String,
        started_at: DateTime<Utc>,
    },
    JobProgress {
        job_id: String,
        progress: f64,
        current_step: Option<String>,
    },
    JobCompleted {
        job_id: String,
        artifact_ids: Vec<String>,
    },
    JobFailed {
        job_id: String,
        error: String,
        artifact_ids: Vec<String>,
    },
    JobCancelled {
        job_id: String,
    },
    JobTimedOut {
        job_id: String,
        timeout_secs: u64,
    },
    JobNeedsApproval {
        job_id: String,
        approval_id: String,
        operation: String,
        target_serial: String,
    },

    // ── Approval events ────────────────────────────────────────────
    ApprovalRequired {
        approval_id: String,
        operation: String,
        target_serial: String,
        expires_at: DateTime<Utc>,
    },
    ApprovalResolved {
        approval_id: String,
        approved: bool,
    },

    // ── Artifact events ────────────────────────────────────────────
    ArtifactCreated {
        artifact_id: String,
        artifact_type: String,
        job_id: Option<String>,
        path: String,
    },

    // ── Test events ────────────────────────────────────────────────
    TestStarted {
        job_id: String,
        flow_name: String,
        serial: String,
    },
    TestCompleted {
        job_id: String,
        passed: bool,
        duration_secs: u64,
        report_artifact_id: Option<String>,
    },
    TestFailed {
        job_id: String,
        failed_step: String,
        error: String,
        screenshot_artifact_id: Option<String>,
    },
}

impl Event {
    /// Create a new event with the given payload.
    pub fn new(payload: EventPayload) -> Self {
        let r#type = event_type_str(&payload);
        Self {
            r#type,
            version: EVENT_VERSION,
            ts: Utc::now(),
            correlation_id: Some(Uuid::new_v4().to_string()),
            payload,
        }
    }

    /// Set the correlation ID (used for request/response tracing).
    pub fn with_correlation_id(mut self, id: &str) -> Self {
        self.correlation_id = Some(id.to_string());
        self
    }

    /// Convenience: check if this event is a job event.
    pub fn is_job_event(&self) -> bool {
        matches!(
            self.payload,
            EventPayload::JobCreated { .. }
                | EventPayload::JobStarted { .. }
                | EventPayload::JobProgress { .. }
                | EventPayload::JobCompleted { .. }
                | EventPayload::JobFailed { .. }
                | EventPayload::JobCancelled { .. }
                | EventPayload::JobTimedOut { .. }
                | EventPayload::JobNeedsApproval { .. }
        )
    }

    /// Convenience: check if this event is an approval event.
    pub fn is_approval_event(&self) -> bool {
        matches!(
            self.payload,
            EventPayload::ApprovalRequired { .. } | EventPayload::ApprovalResolved { .. }
        )
    }
}

fn event_type_str(payload: &EventPayload) -> String {
    match payload {
        EventPayload::DeviceConnected { .. } => "event.device.connected".into(),
        EventPayload::DeviceDisconnected { .. } => "event.device.disconnected".into(),
        EventPayload::DeviceStateChanged { .. } => "event.device.state_changed".into(),
        EventPayload::EmulatorStarting { .. } => "event.emulator.starting".into(),
        EventPayload::EmulatorReady { .. } => "event.emulator.ready".into(),
        EventPayload::EmulatorFailed { .. } => "event.emulator.failed".into(),
        EventPayload::EmulatorStopped { .. } => "event.emulator.stopped".into(),
        EventPayload::JobCreated { .. } => "event.job.created".into(),
        EventPayload::JobStarted { .. } => "event.job.started".into(),
        EventPayload::JobProgress { .. } => "event.job.progress".into(),
        EventPayload::JobCompleted { .. } => "event.job.completed".into(),
        EventPayload::JobFailed { .. } => "event.job.failed".into(),
        EventPayload::JobCancelled { .. } => "event.job.cancelled".into(),
        EventPayload::JobTimedOut { .. } => "event.job.timed_out".into(),
        EventPayload::JobNeedsApproval { .. } => "event.job.needs_approval".into(),
        EventPayload::ApprovalRequired { .. } => "event.approval.required".into(),
        EventPayload::ApprovalResolved { .. } => "event.approval.resolved".into(),
        EventPayload::ArtifactCreated { .. } => "event.artifact.created".into(),
        EventPayload::TestStarted { .. } => "event.test.started".into(),
        EventPayload::TestCompleted { .. } => "event.test.completed".into(),
        EventPayload::TestFailed { .. } => "event.test.failed".into(),
    }
}

/// Thin synchronous event bus.
///
/// The full async bus lives in `droidfoundry-core`. This type is used
/// for unit tests and simple synchronous scenarios.
pub struct EventBus {
    listeners: std::sync::Mutex<Vec<Box<dyn Fn(&Event) + Send + Sync>>>,
}

impl std::fmt::Debug for EventBus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventBus").finish()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            listeners: std::sync::Mutex::new(Vec::new()),
        }
    }

    /// Register a listener that will be called synchronously on every event.
    pub fn subscribe(&self, listener: impl Fn(&Event) + Send + Sync + 'static) {
        self.listeners.lock().unwrap().push(Box::new(listener));
    }

    /// Publish an event to all registered listeners.
    pub fn publish(&self, event: &Event) {
        let listeners = self.listeners.lock().unwrap();
        for listener in listeners.iter() {
            listener(event);
        }
    }

    /// Remove all listeners (useful in tests).
    pub fn clear(&self) {
        self.listeners.lock().unwrap().clear();
    }

    /// Number of registered listeners.
    pub fn listener_count(&self) -> usize {
        self.listeners.lock().unwrap().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn test_event_new_device_connected() {
        let event = Event::new(EventPayload::DeviceConnected {
            serial: "emulator-5554".into(),
        });
        assert_eq!(event.r#type, "event.device.connected");
        assert_eq!(event.version, EVENT_VERSION);
        assert!(event.correlation_id.is_some());
    }

    #[test]
    fn test_event_is_job_event() {
        let e = Event::new(EventPayload::JobCompleted {
            job_id: "job-1".into(),
            artifact_ids: vec![],
        });
        assert!(e.is_job_event());
        assert!(!e.is_approval_event());
    }

    #[test]
    fn test_event_is_approval_event() {
        let e = Event::new(EventPayload::ApprovalRequired {
            approval_id: "apr-1".into(),
            operation: "emulator.wipe_data".into(),
            target_serial: "emulator-5554".into(),
            expires_at: Utc::now(),
        });
        assert!(e.is_approval_event());
        assert!(!e.is_job_event());
    }

    #[test]
    fn test_event_serde_roundtrip() {
        let event = Event::new(EventPayload::EmulatorReady {
            serial: "emulator-5554".into(),
            avd_name: Some("Pixel_8".into()),
            boot_time_secs: 42,
        });
        let json = serde_json::to_string(&event).unwrap();
        let back: Event = serde_json::from_str(&json).unwrap();
        assert_eq!(back.r#type, "event.emulator.ready");
        match back.payload {
            EventPayload::EmulatorReady { boot_time_secs, .. } => assert_eq!(boot_time_secs, 42),
            _ => panic!("wrong payload variant"),
        }
    }

    #[test]
    fn test_event_type_strings() {
        let cases = vec![
            (
                EventPayload::DeviceConnected { serial: "s".into() },
                "event.device.connected",
            ),
            (
                EventPayload::JobCreated {
                    job_id: "j".into(),
                    job_type: "t".into(),
                    target_serial: None,
                },
                "event.job.created",
            ),
            (
                EventPayload::TestFailed {
                    job_id: "j".into(),
                    failed_step: "step1".into(),
                    error: "err".into(),
                    screenshot_artifact_id: None,
                },
                "event.test.failed",
            ),
        ];
        for (payload, expected) in cases {
            assert_eq!(event_type_str(&payload), expected);
        }
    }

    #[test]
    fn test_event_bus_publish() {
        let bus = EventBus::new();
        let called = Arc::new(AtomicBool::new(false));
        let called_clone = Arc::clone(&called);
        bus.subscribe(move |e| {
            if e.r#type == "event.device.connected" {
                called_clone.store(true, Ordering::SeqCst);
            }
        });

        let event = Event::new(EventPayload::DeviceConnected {
            serial: "emulator-5554".into(),
        });
        bus.publish(&event);
        assert!(called.load(Ordering::SeqCst));
    }

    #[test]
    fn test_event_bus_multiple_listeners() {
        let bus = EventBus::new();
        let count = Arc::new(AtomicUsize::new(0));

        for _ in 0..3 {
            let c = Arc::clone(&count);
            bus.subscribe(move |_| {
                c.fetch_add(1, Ordering::SeqCst);
            });
        }

        assert_eq!(bus.listener_count(), 3);
        let event = Event::new(EventPayload::DeviceDisconnected { serial: "x".into() });
        bus.publish(&event);
        assert_eq!(count.load(Ordering::SeqCst), 3);

        bus.clear();
        assert_eq!(bus.listener_count(), 0);
    }

    #[test]
    fn test_event_correlation_id() {
        let event = Event::new(EventPayload::JobCancelled {
            job_id: "j1".into(),
        })
        .with_correlation_id("req-abc123");
        assert_eq!(event.correlation_id.as_deref(), Some("req-abc123"));
    }
}
