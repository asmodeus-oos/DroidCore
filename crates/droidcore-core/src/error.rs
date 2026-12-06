//! Structured error taxonomy.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DroidCoreError {
    #[error("transport error: {0}")]
    Transport(String),

    #[error("device not found: {0}")]
    DeviceNotFound(String),

    #[error("permission denied: {0}")]
    PermissionDenied(String),

    #[error("missing capability: {0:?}")]
    CapabilityMissing(crate::capability::Capability),

    #[error("invalid argument: {0}")]
    InvalidArgument(String),

    #[error("operation timed out: {0}")]
    Timeout(String),

    #[error("operation cancelled")]
    Cancelled,

    #[error("io error: {0}")]
    Io(String),

    #[error("parse error: {0}")]
    Parse(String),

    #[error("unknown error: {0}")]
    Unknown(String),
}

pub type Result<T> = std::result::Result<T, DroidCoreError>;
