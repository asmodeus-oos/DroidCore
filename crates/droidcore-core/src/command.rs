//! Command execution contract.

use crate::cancellation::CancellationToken;
use crate::ids::{DeviceId, OperationId, UserId};
use crate::provenance::Provenance;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandTarget {
    pub device_id: DeviceId,
    pub user_id: Option<UserId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub duration_ms: u64,
}

impl CommandOutput {
    pub fn success(&self) -> bool {
        self.exit_code == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RetryCondition {
    Never,
    OnTransientFailure,
    OnTimeout,
    Always,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub backoff_ms: u64,
    pub condition: RetryCondition,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 1,
            backoff_ms: 0,
            condition: RetryCondition::Never,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Confirmation {
    pub required: bool,
    pub prompt: Option<String>,
    pub risk: RiskLevel,
}

impl Default for Confirmation {
    fn default() -> Self {
        Self {
            required: false,
            prompt: None,
            risk: RiskLevel::Low,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConcurrencyPolicy {
    pub max_per_device: usize,
}

impl Default for ConcurrencyPolicy {
    fn default() -> Self {
        Self { max_per_device: 4 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CommandRequest {
    pub id: OperationId,
    pub target: CommandTarget,
    pub program: String,
    /// Argument array. Never a shell string.
    pub args: Vec<String>,
    pub timeout_ms: u64,
    pub cancellation: CancellationToken,
    pub confirmation: Confirmation,
    pub retry: RetryPolicy,
    pub idempotent: bool,
    pub provenance: Provenance,
}

impl CommandRequest {
    pub fn validate(&self) -> Result<(), String> {
        if self.program.trim().is_empty() {
            return Err("program must not be empty".into());
        }
        if self.program.contains(' ') {
            return Err("program must be a single executable name".into());
        }
        if self.timeout_ms == 0 {
            return Err("timeout_ms must be greater than zero".into());
        }
        Ok(())
    }
}

/// Build an ADB argument array safely (no shell interpolation).
pub fn adb_args(device_id: &str, user_id: Option<&str>, subcommand: &[&str]) -> Vec<String> {
    let mut args = Vec::new();
    args.push("-s".to_string());
    args.push(device_id.to_string());
    if let Some(user) = user_id {
        args.push("--user".to_string());
        args.push(user.to_string());
    }
    for part in subcommand {
        args.push((*part).to_string());
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_rejects_empty_program() {
        let mut req = sample_request();
        req.program = String::new();
        assert!(req.validate().is_err());
    }

    #[test]
    fn validate_rejects_program_with_space() {
        let mut req = sample_request();
        req.program = "adb shell".into();
        assert!(req.validate().is_err());
    }

    #[test]
    fn validate_rejects_zero_timeout() {
        let mut req = sample_request();
        req.timeout_ms = 0;
        assert!(req.validate().is_err());
    }

    #[test]
    fn adb_args_builds_array() {
        let args = adb_args("dev1", Some("0"), &["shell", "pm", "list", "packages"]);
        assert_eq!(
            args,
            vec!["-s", "dev1", "--user", "0", "shell", "pm", "list", "packages"]
        );
    }

    #[test]
    fn adb_args_no_user() {
        let args = adb_args("dev1", None, &["devices"]);
        assert_eq!(args, vec!["-s", "dev1", "devices"]);
    }

    fn sample_request() -> CommandRequest {
        use crate::ids::DeviceId;
        use crate::provenance::{ObservationSource, Provenance};
        CommandRequest {
            id: crate::ids::OperationId::new("op1"),
            target: CommandTarget {
                device_id: DeviceId::new("dev1"),
                user_id: None,
            },
            program: "adb".into(),
            args: vec!["devices".into()],
            timeout_ms: 5000,
            cancellation: CancellationToken::new(),
            confirmation: Confirmation::default(),
            retry: RetryPolicy::default(),
            idempotent: true,
            provenance: Provenance::new(ObservationSource::Adb, 0),
        }
    }
}
