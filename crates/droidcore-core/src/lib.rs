//! droidcore-core: shared domain types, errors, and utilities.

pub mod cancellation;
pub mod capability;
pub mod command;
pub mod enums;
pub mod error;
pub mod ids;
pub mod provenance;
pub mod redaction;
pub mod time;

pub use cancellation::CancellationToken;
pub use capability::{Capabilities, Capability};
pub use command::{
    adb_args, CommandOutput, CommandRequest, CommandTarget, ConcurrencyPolicy, Confirmation,
    RetryPolicy,
};
pub use enums::{AccessMode, ConnectionState, OperationStatus, Reversibility, Transport};
pub use error::{DroidCoreError, Result};
pub use ids::{AgentSessionId, DeviceId, OperationId, PackageId, TaskId, UserId};
pub use provenance::{ObservationSource, Provenance};
pub use redaction::{redact_email, redact_secret, redact_serial};
pub use time::{utc_now_ms, TimeZoneName, TimestampMs};

pub fn ping() -> &'static str {
    "droidcore-core"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_returns_crate_name() {
        assert_eq!(ping(), "droidcore-core");
    }
}
