//! Swift/Rust bridge contract types.

use droidcore_core::{DroidCoreError, Result as CoreResult};
use std::sync::Arc;
use thiserror::Error;

/// Bridge-facing error type. Never exposes Rust internals.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum BridgeError {
    #[error("transport: {0}")]
    Transport(String),
    #[error("device not found: {0}")]
    DeviceNotFound(String),
    #[error("permission denied: {0}")]
    PermissionDenied(String),
    #[error("missing capability")]
    CapabilityMissing,
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    #[error("timeout: {0}")]
    Timeout(String),
    #[error("cancelled")]
    Cancelled,
    #[error("io: {0}")]
    Io(String),
    #[error("parse: {0}")]
    Parse(String),
    #[error("unknown: {0}")]
    Unknown(String),
}

impl From<DroidCoreError> for BridgeError {
    fn from(err: DroidCoreError) -> Self {
        match err {
            DroidCoreError::Transport(s) => Self::Transport(s),
            DroidCoreError::DeviceNotFound(s) => Self::DeviceNotFound(s),
            DroidCoreError::PermissionDenied(s) => Self::PermissionDenied(s),
            DroidCoreError::CapabilityMissing(_) => Self::CapabilityMissing,
            DroidCoreError::InvalidArgument(s) => Self::InvalidArgument(s),
            DroidCoreError::Timeout(s) => Self::Timeout(s),
            DroidCoreError::Cancelled => Self::Cancelled,
            DroidCoreError::Io(s) => Self::Io(s),
            DroidCoreError::Parse(s) => Self::Parse(s),
            DroidCoreError::Unknown(s) => Self::Unknown(s),
        }
    }
}

pub type BridgeResult<T> = std::result::Result<T, BridgeError>;

/// Convert a core result into a bridge result.
pub fn convert<T>(result: CoreResult<T>) -> BridgeResult<T> {
    result.map_err(BridgeError::from)
}

/// Opaque handle passed to Swift. Internally wraps an Arc of state.
#[derive(Clone)]
pub struct BridgeHandle {
    inner: Arc<()>,
}

impl BridgeHandle {
    /// Returns true if the handle is still alive.
    pub fn is_alive(&self) -> bool {
        Arc::strong_count(&self.inner) >= 1
    }
}

impl BridgeHandle {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(()),
        }
    }
}

impl Default for BridgeHandle {
    fn default() -> Self {
        Self::new()
    }
}

/// Progress update delivered from Rust to Swift.
#[derive(Clone, Debug, PartialEq)]
pub struct BridgeProgress {
    pub operation_id: String,
    pub fraction: f64,
    pub message: Option<String>,
}

/// Cancellation token shared between Swift and Rust.
#[derive(Clone, Default)]
pub struct CancellationToken {
    cancelled: Arc<std::sync::atomic::AtomicBool>,
}

impl CancellationToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.cancelled
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use droidcore_core::DroidCoreError;

    #[test]
    fn error_conversion_preserves_variant() {
        let core = DroidCoreError::Cancelled;
        let bridge = BridgeError::from(core);
        assert_eq!(bridge, BridgeError::Cancelled);
    }

    #[test]
    fn cancellation_token_works() {
        let token = CancellationToken::new();
        assert!(!token.is_cancelled());
        token.cancel();
        assert!(token.is_cancelled());
    }

    #[test]
    fn convert_ok() {
        let r: CoreResult<i32> = Ok(42);
        assert_eq!(convert(r), Ok(42));
    }

    #[test]
    fn convert_err() {
        let r: CoreResult<i32> = Err(DroidCoreError::Timeout("x".into()));
        assert_eq!(convert(r), Err(BridgeError::Timeout("x".into())));
    }
}
