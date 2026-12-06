//! Argument-safe ADB command execution.

use droidcore_core::command::CommandRequest;
use droidcore_core::redaction::redact_secret;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use tracing::info_span;

pub const MAX_OUTPUT_BYTES: usize = 1024 * 1024; // 1 MiB

#[derive(Clone, Debug)]
pub struct ExecutionConfig {
    pub max_output_bytes: usize,
    pub poll_interval: Duration,
}

impl Default for ExecutionConfig {
    fn default() -> Self {
        Self {
            max_output_bytes: MAX_OUTPUT_BYTES,
            poll_interval: Duration::from_millis(25),
        }
    }
}

#[derive(Default)]
pub struct CommandExecutor {
    pub config: ExecutionConfig,
}

impl CommandExecutor {
    pub fn execute(&self, request: &CommandRequest) -> droidcore_core::command::CommandOutput {
        let span =
            info_span!("adb.exec", program = %request.program, timeout_ms = request.timeout_ms);
        let _guard = span.enter();
        let timeout = Duration::from_millis(request.timeout_ms);
        let start = Instant::now();

        // Validate: program must be single token (no shell interpolation).
        if request.program.trim().is_empty() || request.program.contains(' ') {
            return droidcore_core::command::CommandOutput {
                stdout: String::new(),
                stderr: "invalid program".into(),
                exit_code: -1,
                duration_ms: 0,
            };
        }

        let child = match Command::new(&request.program)
            .args(&request.args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) => {
                return droidcore_core::command::CommandOutput {
                    stdout: String::new(),
                    stderr: format!("spawn failed: {e}"),
                    exit_code: -1,
                    duration_ms: start.elapsed().as_millis() as u64,
                };
            }
        };

        let (tx, rx) = mpsc::channel();
        let child_id = child.id();
        thread::spawn(move || {
            let out = child.wait_with_output();
            let _ = tx.send(out);
        });

        // Wait with timeout and cancellation.
        let result = loop {
            if request.cancellation.is_cancelled() {
                kill_pid(child_id);
                break Err("cancelled".to_string());
            }
            let elapsed = start.elapsed();
            if elapsed >= timeout {
                kill_pid(child_id);
                break Err("timeout".to_string());
            }
            let remaining = timeout.saturating_sub(elapsed);
            let wait = remaining.min(self.config.poll_interval);
            match rx.recv_timeout(wait) {
                Ok(Ok(output)) => break Ok(output),
                Ok(Err(e)) => break Err(format!("io error: {e}")),
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => break Err("disconnected".into()),
            }
        };

        let duration_ms = start.elapsed().as_millis() as u64;

        match result {
            Ok(output) => {
                let stdout_raw = String::from_utf8_lossy(&output.stdout);
                let stderr_raw = String::from_utf8_lossy(&output.stderr);
                let stdout = truncate(&stdout_raw, self.config.max_output_bytes);
                let stderr = truncate(&stderr_raw, self.config.max_output_bytes);
                let exit_code = output.status.code().unwrap_or(-1);
                // Redact in logs only.
                tracing::debug!(
                    exit_code,
                    stdout_bytes = output.stdout.len(),
                    "adb command completed"
                );
                droidcore_core::command::CommandOutput {
                    stdout,
                    stderr,
                    exit_code,
                    duration_ms,
                }
            }
            Err(reason) => {
                let (stdout, stderr, exit_code) = if reason == "cancelled" {
                    (String::new(), "cancelled".to_string(), -2)
                } else if reason == "timeout" {
                    (String::new(), "timeout".to_string(), -3)
                } else {
                    (String::new(), reason, -1)
                };
                droidcore_core::command::CommandOutput {
                    stdout,
                    stderr,
                    exit_code,
                    duration_ms,
                }
            }
        }
    }

    /// Execute and stream stdout in chunks via callback.
    pub fn execute_streaming<F>(
        &self,
        request: &CommandRequest,
        mut on_chunk: F,
    ) -> droidcore_core::command::CommandOutput
    where
        F: FnMut(&[u8]),
    {
        // Fallback: run execute then stream the captured stdout in chunks.
        let out = self.execute(request);
        for chunk in out.stdout.as_bytes().chunks(8192) {
            on_chunk(chunk);
        }
        out
    }
}

fn kill_pid(pid: u32) {
    #[cfg(unix)]
    {
        use std::process::Command as C;
        let _ = C::new("kill").arg(pid.to_string()).status();
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
    }
}

fn truncate(s: &str, limit: usize) -> String {
    if s.len() <= limit {
        s.to_string()
    } else {
        let mut out = s[..limit].to_string();
        out.push_str("\n...[truncated]");
        out
    }
}

/// Device-scoped command queue ensuring serialization per device.
pub struct DeviceCommandQueue {
    queues:
        std::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<std::sync::Mutex<()>>>>,
}

impl DeviceCommandQueue {
    pub fn new() -> Self {
        Self {
            queues: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    pub fn lock_for(&self, device: &str) -> std::sync::Arc<std::sync::Mutex<()>> {
        let mut map = self.queues.lock().unwrap();
        map.entry(device.to_string())
            .or_insert_with(|| std::sync::Arc::new(std::sync::Mutex::new(())))
            .clone()
    }
}

impl Default for DeviceCommandQueue {
    fn default() -> Self {
        Self::new()
    }
}

// Redact helper re-export for convenience.
pub fn redact_for_log(value: &str) -> String {
    redact_secret(value, 4)
}

#[cfg(test)]
mod tests {
    use super::*;
    use droidcore_core::command::{CommandRequest, CommandTarget};
    use droidcore_core::ids::{DeviceId, OperationId};
    use droidcore_core::provenance::{ObservationSource, Provenance};

    fn make_request(program: &str, args: Vec<String>, timeout_ms: u64) -> CommandRequest {
        CommandRequest {
            id: OperationId::new("op"),
            target: CommandTarget {
                device_id: DeviceId::new("dev"),
                user_id: None,
            },
            program: program.to_string(),
            args,
            timeout_ms,
            cancellation: droidcore_core::CancellationToken::new(),
            confirmation: Default::default(),
            retry: Default::default(),
            idempotent: true,
            provenance: Provenance::new(ObservationSource::Adb, 0),
        }
    }

    #[test]
    fn rejects_empty_program() {
        let ex = CommandExecutor::default();
        let req = make_request("", vec![], 1000);
        let out = ex.execute(&req);
        assert_eq!(out.exit_code, -1);
    }

    #[test]
    fn captures_echo() {
        let ex = CommandExecutor::default();
        let req = make_request("/bin/echo", vec!["hello".into()], 1000);
        let out = ex.execute(&req);
        assert_eq!(out.exit_code, 0);
        assert!(out.stdout.contains("hello"));
    }

    #[test]
    fn captures_stderr_and_failure() {
        let ex = CommandExecutor::default();
        let req = make_request(
            "/bin/sh",
            vec!["-c".into(), "echo err 1>&2; exit 2".into()],
            1000,
        );
        let out = ex.execute(&req);
        assert_eq!(out.exit_code, 2);
        assert!(out.stderr.contains("err"));
    }

    #[test]
    fn timeout_kills() {
        let ex = CommandExecutor::default();
        let req = make_request("/bin/sleep", vec!["5".into()], 100);
        let out = ex.execute(&req);
        assert_eq!(out.exit_code, -3);
    }

    #[test]
    fn cancellation() {
        let ex = CommandExecutor::default();
        let req = make_request("/bin/sleep", vec!["5".into()], 5000);
        let token = req.cancellation.clone();
        // cancel after a short delay in another thread
        let t = token.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            t.cancel();
        });
        let out = ex.execute(&req);
        assert_eq!(out.exit_code, -2);
    }

    #[test]
    fn output_truncation() {
        let ex = CommandExecutor {
            config: ExecutionConfig {
                max_output_bytes: 4,
                ..Default::default()
            },
        };
        let req = make_request("/bin/echo", vec!["hello world".into()], 1000);
        let out = ex.execute(&req);
        assert!(out.stdout.contains("truncated"));
    }

    #[test]
    fn device_queue_serializes_per_device() {
        let q = DeviceCommandQueue::new();
        let l1 = q.lock_for("devA");
        let l2 = q.lock_for("devA");
        // same arc
        assert!(std::sync::Arc::ptr_eq(&l1, &l2));
        let l3 = q.lock_for("devB");
        assert!(!std::sync::Arc::ptr_eq(&l1, &l3));
    }
}
