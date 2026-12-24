//! Domain error type — the public error boundary for all DroidFoundry crates.

use thiserror::Error;

/// Stable error codes for the Core API.
///
/// These codes appear in IPC error responses and must be stable
/// across releases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    InvalidInput,
    UnsupportedOperation,
    DeviceNotFound,
    DeviceNotReady,
    DeviceNotAuthorized,
    PermissionDenied,
    ApprovalRequired,
    ApprovalExpired,
    ApprovalRejected,
    ApprovalWrongDevice,
    ToolUnavailable,
    ProcessFailed,
    Timeout,
    Cancelled,
    ResourceExhausted,
    InternalError,
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let code = match self {
            Self::InvalidInput => "invalid_input",
            Self::UnsupportedOperation => "unsupported_operation",
            Self::DeviceNotFound => "device_not_found",
            Self::DeviceNotReady => "device_not_ready",
            Self::DeviceNotAuthorized => "device_not_authorized",
            Self::PermissionDenied => "permission_denied",
            Self::ApprovalRequired => "approval_required",
            Self::ApprovalExpired => "approval_expired",
            Self::ApprovalRejected => "approval_rejected",
            Self::ApprovalWrongDevice => "approval_wrong_device",
            Self::ToolUnavailable => "tool_unavailable",
            Self::ProcessFailed => "process_failed",
            Self::Timeout => "timeout",
            Self::Cancelled => "cancelled",
            Self::ResourceExhausted => "resource_exhausted",
            Self::InternalError => "internal_error",
        };
        f.write_str(code)
    }
}

/// The unified error type used across all public crate boundaries.
#[derive(Error, Debug)]
pub enum DomainError {
    #[error("{code}: {message}")]
    Api {
        code: ErrorCode,
        message: String,
        cause: Option<Box<DomainError>>,
    },

    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("device not found: {0}")]
    DeviceNotFound(String),

    #[error("device not ready: {0}")]
    DeviceNotReady(String),

    #[error("device not authorized: {0}")]
    DeviceNotAuthorized(String),

    #[error("approval required for operation: {0}")]
    ApprovalRequired(String),

    #[error("approval expired: {0}")]
    ApprovalExpired(String),

    #[error("approval rejected: {0}")]
    ApprovalRejected(String),

    #[error("approval issued for different device: {0}")]
    ApprovalWrongDevice(String),

    #[error("tool unavailable: {0}")]
    ToolUnavailable(String),

    #[error("process failed: {0}")]
    ProcessFailed(String),

    #[error("timeout after {0}s")]
    Timeout(u64),

    #[error("operation cancelled")]
    Cancelled,

    #[error("resource exhausted: {0}")]
    ResourceExhausted(String),

    #[error("internal error: {0}")]
    Internal(String),
}

impl DomainError {
    /// Returns the stable error code for this error.
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Api { code, .. } => *code,
            Self::InvalidInput(_) => ErrorCode::InvalidInput,
            Self::DeviceNotFound(_) => ErrorCode::DeviceNotFound,
            Self::DeviceNotReady(_) => ErrorCode::DeviceNotReady,
            Self::DeviceNotAuthorized(_) => ErrorCode::DeviceNotAuthorized,
            Self::ApprovalRequired(_) => ErrorCode::ApprovalRequired,
            Self::ApprovalExpired(_) => ErrorCode::ApprovalExpired,
            Self::ApprovalRejected(_) => ErrorCode::ApprovalRejected,
            Self::ApprovalWrongDevice(_) => ErrorCode::ApprovalWrongDevice,
            Self::ToolUnavailable(_) => ErrorCode::ToolUnavailable,
            Self::ProcessFailed(_) => ErrorCode::ProcessFailed,
            Self::Timeout(_) => ErrorCode::Timeout,
            Self::Cancelled => ErrorCode::Cancelled,
            Self::ResourceExhausted(_) => ErrorCode::ResourceExhausted,
            Self::Internal(_) => ErrorCode::InternalError,
        }
    }

    /// Returns true if this error is retryable.
    pub fn is_retryable(&self) -> bool {
        matches!(
            self.code(),
            ErrorCode::DeviceNotReady | ErrorCode::ProcessFailed | ErrorCode::Timeout
        )
    }
}

impl From<DomainError> for ErrorCode {
    fn from(err: DomainError) -> Self {
        err.code()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_codes_display() {
        assert_eq!(ErrorCode::InvalidInput.to_string(), "invalid_input");
        assert_eq!(ErrorCode::DeviceNotFound.to_string(), "device_not_found");
        assert_eq!(ErrorCode::ApprovalRequired.to_string(), "approval_required");
    }

    #[test]
    fn test_domain_error_code() {
        let err = DomainError::DeviceNotFound("emulator-5554".into());
        assert_eq!(err.code(), ErrorCode::DeviceNotFound);
        assert!(!err.is_retryable());
    }

    #[test]
    fn test_retryable_errors() {
        let err = DomainError::Timeout(30);
        assert!(err.is_retryable());

        let err2 = DomainError::DeviceNotReady("booting".into());
        assert!(err2.is_retryable());

        let err3 = DomainError::DeviceNotFound("unknown".into());
        assert!(!err3.is_retryable());
    }

    #[test]
    fn test_error_message() {
        let err = DomainError::Timeout(42);
        assert_eq!(err.to_string(), "timeout after 42s");
    }
}
