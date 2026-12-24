//! Automation session domain model.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Provider identifier for automation engines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutomationProvider {
    /// ADB uiautomator-based (default, no APK install required).
    AdbUiautomator,
    /// Maestro CLI (deterministic E2E flows).
    Maestro,
    /// Android Agent MCP (on-device accessibility service).
    AndroidAgentMcp,
    /// Mobile MCP (optional, telemetry must be disabled).
    MobileMcp,
}

/// Session lifecycle status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    Active,
    Paused,
    Completed,
    Error,
}

/// A typed automation action.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum AutomationAction {
    Tap {
        x: f64,
        y: f64,
    },
    LongPress {
        x: f64,
        y: f64,
        duration_ms: u32,
    },
    Swipe {
        from_x: f64,
        from_y: f64,
        to_x: f64,
        to_y: f64,
        duration_ms: u32,
    },
    Scroll {
        direction: ScrollDirection,
        steps: Option<u32>,
    },
    InputText {
        text: String,
    },
    PressKey {
        key: String,
    },
    FindElement {
        selector: UiSelector,
    },
    Screenshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScrollDirection {
    Up,
    Down,
    Left,
    Right,
}

/// A UI element selector for semantic interaction.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UiSelector {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_type: Option<String>,
}

/// Structured result of an automation action.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionResult {
    pub verified: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Artifact ID of the post-action screenshot, if captured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screenshot_artifact_id: Option<String>,
}

/// An observed UI state snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiObservation {
    pub observed_at: DateTime<Utc>,
    /// Raw XML hierarchy (uiautomator dump format).
    pub hierarchy_xml: Option<String>,
    /// Normalized element list.
    pub elements: Vec<UiElementInfo>,
    pub screenshot_artifact_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiElementInfo {
    pub text: Option<String>,
    pub content_description: Option<String>,
    pub resource_id: Option<String>,
    pub class_name: Option<String>,
    pub bounds: Option<String>,
    pub is_enabled: bool,
    pub is_clickable: bool,
    pub is_scrollable: bool,
}

/// An active automation session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationSession {
    pub id: String,
    pub serial: String,
    pub provider: AutomationProvider,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_app: Option<String>,
    pub status: SessionStatus,
    pub started_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_action: Option<AutomationAction>,
    /// Collected artifact IDs during this session.
    pub artifact_ids: Vec<String>,
    pub permissions: Vec<String>,
}

impl AutomationSession {
    pub fn new(id: String, serial: String, provider: AutomationProvider) -> Self {
        Self {
            id,
            serial,
            provider,
            target_app: None,
            status: SessionStatus::Active,
            started_at: Utc::now(),
            last_action: None,
            artifact_ids: Vec::new(),
            permissions: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_new() {
        let s = AutomationSession::new(
            "sess-1".into(),
            "emulator-5554".into(),
            AutomationProvider::AdbUiautomator,
        );
        assert_eq!(s.status, SessionStatus::Active);
    }

    #[test]
    fn test_ui_selector_serde() {
        let sel = UiSelector {
            text: Some("Login".into()),
            resource_id: Some("com.example:id/login".into()),
            ..Default::default()
        };
        let json = serde_json::to_string(&sel).unwrap();
        let back: UiSelector = serde_json::from_str(&json).unwrap();
        assert_eq!(back.text.as_deref(), Some("Login"));
        assert_eq!(back.resource_id.as_deref(), Some("com.example:id/login"));
    }

    #[test]
    fn test_action_result_serde() {
        let result = ActionResult {
            verified: true,
            message: Some("tap confirmed".into()),
            screenshot_artifact_id: Some("art-1".into()),
        };
        let json = serde_json::to_string(&result).unwrap();
        let back: ActionResult = serde_json::from_str(&json).unwrap();
        assert!(back.verified);
    }
}
