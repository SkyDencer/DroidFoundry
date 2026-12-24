//! DroidFoundry core domain models.
//!
//! This crate defines the shared data structures used across all
//! DroidFoundry subsystems. It has no I/O dependencies and is the
//! foundational crate of the workspace.

pub mod artifact;
pub mod device;
pub mod error;
pub mod job;
pub mod session;

pub use artifact::{Artifact, ArtifactMetadata, ArtifactType};
pub use device::{DeviceInfo, DeviceType};
pub use error::DomainError;
pub use job::{JobDetail, JobState};
pub use session::{AutomationSession, SessionStatus};
