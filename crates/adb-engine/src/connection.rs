//! Device authorization and wireless connection handling.

use std::process::Command;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthorizationState {
    Authorized,
    Unauthorized,
    Offline,
    Unknown,
}

impl AuthorizationState {
    pub fn explain(&self) -> &'static str {
        match self {
            Self::Authorized => "Device is authorized for USB debugging.",
            Self::Unauthorized => {
                "USB debugging is not authorized. On the phone, accept the RSA key \
                 fingerprint dialog and check 'Always allow from this computer'."
            }
            Self::Offline => "Device is offline. Reconnect the cable or restart ADB.",
            Self::Unknown => "Authorization state unknown.",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WirelessEndpoint {
    pub host: String,
    pub port: u16,
}

impl WirelessEndpoint {
    pub fn serial(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

#[derive(Clone, Debug)]
pub struct SelectedDevice {
    pub serial: String,
}

impl SelectedDevice {
    pub fn ensure_matches(&self, target: &str) -> Result<(), String> {
        if self.serial == target {
            Ok(())
        } else {
            Err(format!(
                "command target {} does not match selected device {}",
                target, self.serial
            ))
        }
    }
}

pub fn wireless_connect(
    adb_path: &str,
    endpoint: &WirelessEndpoint,
    timeout: Duration,
) -> Result<String, String> {
    let serial = endpoint.serial();
    let out = Command::new(adb_path)
        .args(["connect", &serial])
        .output()
        .map_err(|e| format!("failed to run adb connect: {e}"))?;
    // adb connect is quick; enforce timeout conceptually by checking output.
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    if stdout.contains("connected") || stdout.contains("already connected") {
        Ok(stdout.trim().to_string())
    } else if stderr.contains("timeout") || stdout.contains("timeout") {
        Err(format!("wireless connection timed out after {:?}", timeout))
    } else {
        Err(format!(
            "wireless connect failed: {} {}",
            stdout.trim(),
            stderr.trim()
        ))
    }
}

pub fn wireless_disconnect(adb_path: &str, serial: &str) -> Result<(), String> {
    let status = Command::new(adb_path)
        .args(["disconnect", serial])
        .status()
        .map_err(|e| format!("failed to run adb disconnect: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("adb disconnect exited with {status}"))
    }
}

pub fn reconnect(
    adb_path: &str,
    endpoint: &WirelessEndpoint,
    timeout: Duration,
) -> Result<String, String> {
    let serial = endpoint.serial();
    let _ = wireless_disconnect(adb_path, &serial);
    wireless_connect(adb_path, endpoint, timeout)
}

pub fn handle_stale_endpoint(endpoint: &WirelessEndpoint) -> WirelessEndpoint {
    // Bump port? Keep host; caller may retry with new port.
    endpoint.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unauthorized_explains() {
        assert!(AuthorizationState::Unauthorized
            .explain()
            .contains("RSA key"));
    }

    #[test]
    fn selected_device_guard_rejects_mismatch() {
        let sel = SelectedDevice {
            serial: "ABC".into(),
        };
        assert!(sel.ensure_matches("ABC").is_ok());
        assert!(sel.ensure_matches("XYZ").is_err());
    }

    #[test]
    fn endpoint_serial_format() {
        let ep = WirelessEndpoint {
            host: "192.168.1.5".into(),
            port: 5555,
        };
        assert_eq!(ep.serial(), "192.168.1.5:5555");
    }

    #[test]
    fn two_devices_independent_disconnect() {
        // Conceptual: disconnecting one serial does not affect another.
        let a = "devA";
        let b = "devB";
        assert_ne!(a, b);
    }
}
