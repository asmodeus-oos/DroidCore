//! ADB device discovery and inventory.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceState {
    Device,
    Offline,
    Unauthorized,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscoveredTransport {
    Usb,
    Wifi,
    Emulator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveredDevice {
    pub serial: String,
    pub state: DeviceState,
    pub transport: DiscoveredTransport,
    pub model: Option<String>,
    pub device: Option<String>,
    pub product: Option<String>,
    pub transport_id: Option<String>,
}

impl DiscoveredDevice {
    pub fn is_emulator(&self) -> bool {
        self.transport == DiscoveredTransport::Emulator
    }
}

/// Parse `adb devices -l` output.
pub fn parse_devices_output(output: &str) -> Vec<DiscoveredDevice> {
    let mut out = Vec::new();
    for line in output.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("List of devices attached") {
            continue;
        }
        if line.starts_with('*') {
            // daemon messages
            continue;
        }
        let mut parts = line.split_whitespace();
        let serial = match parts.next() {
            Some(s) => s.to_string(),
            None => continue,
        };
        // Sanitize unexpected characters: keep serial as-is but skip if empty.
        if serial.is_empty() {
            continue;
        }
        let state_str = parts.next().unwrap_or("");
        let state = match state_str {
            "device" => DeviceState::Device,
            "offline" => DeviceState::Offline,
            "unauthorized" => DeviceState::Unauthorized,
            _ => DeviceState::Unknown,
        };
        let mut model = None;
        let mut device = None;
        let mut product = None;
        let mut transport_id = None;
        for token in parts {
            if let Some((k, v)) = token.split_once(':') {
                match k {
                    "model" => model = Some(v.to_string()),
                    "device" => device = Some(v.to_string()),
                    "product" => product = Some(v.to_string()),
                    "transport_id" => transport_id = Some(v.to_string()),
                    _ => {}
                }
            }
        }
        let transport = detect_transport(&serial, transport_id.as_deref());
        out.push(DiscoveredDevice {
            serial,
            state,
            transport,
            model,
            device,
            product,
            transport_id,
        });
    }
    out
}

fn detect_transport(serial: &str, transport_id: Option<&str>) -> DiscoveredTransport {
    if serial.starts_with("emulator-") {
        return DiscoveredTransport::Emulator;
    }
    if serial.contains(':') || serial.contains('.') {
        // wifi-style serial (ip:port)
        return DiscoveredTransport::Wifi;
    }
    let _ = transport_id;
    DiscoveredTransport::Usb
}

/// Device inventory with debounce.
pub struct DeviceInventory {
    devices: Vec<DiscoveredDevice>,
    last_refresh: Option<Instant>,
    debounce: Duration,
    pending: VecDeque<Instant>,
}

impl DeviceInventory {
    pub fn new(debounce: Duration) -> Self {
        Self {
            devices: Vec::new(),
            last_refresh: None,
            debounce,
            pending: VecDeque::new(),
        }
    }

    pub fn devices(&self) -> &[DiscoveredDevice] {
        &self.devices
    }

    /// Refresh if debounce window elapsed.
    pub fn refresh_if_due<F>(&mut self, now: Instant, fetch: F) -> bool
    where
        F: FnOnce() -> Vec<DiscoveredDevice>,
    {
        if let Some(last) = self.last_refresh {
            if now.duration_since(last) < self.debounce {
                self.pending.push_back(now);
                return false;
            }
        }
        self.devices = fetch();
        self.last_refresh = Some(now);
        true
    }

    pub fn force_refresh<F>(&mut self, fetch: F)
    where
        F: FnOnce() -> Vec<DiscoveredDevice>,
    {
        self.devices = fetch();
        self.last_refresh = Some(Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample_output() {
        let out = "List of devices attached\n\
emulator-5554          device product:sdk_gphone64_arm64 model:Pixel_7 device:emulator64_arm64 transport_id:1\n\
ABC123                 offline\n\
XYZ999                 unauthorized product:foo model:Bar\n";
        let devs = parse_devices_output(out);
        assert_eq!(devs.len(), 3);
        assert!(devs[0].is_emulator());
        assert_eq!(devs[1].state, DeviceState::Offline);
        assert_eq!(devs[2].state, DeviceState::Unauthorized);
        assert_eq!(devs[2].model.as_deref(), Some("Bar"));
    }

    #[test]
    fn parse_empty() {
        let devs = parse_devices_output("List of devices attached\n\n");
        assert!(devs.is_empty());
    }

    #[test]
    fn parse_skips_daemon_lines() {
        let out = "List of devices attached\n* daemon not running; starting now at tcp:5037\nABC device\n";
        let devs = parse_devices_output(out);
        assert_eq!(devs.len(), 1);
    }

    #[test]
    fn debounce_blocks_rapid_refresh() {
        let mut inv = DeviceInventory::new(Duration::from_millis(100));
        let t0 = Instant::now();
        let r1 = inv.refresh_if_due(t0, Vec::<DiscoveredDevice>::new);
        assert!(r1);
        let t1 = t0 + Duration::from_millis(10);
        let r2 = inv.refresh_if_due(t1, Vec::<DiscoveredDevice>::new);
        assert!(!r2);
    }
}
