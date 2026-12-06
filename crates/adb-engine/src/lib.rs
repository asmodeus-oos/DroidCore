//! adb-engine: ADB lifecycle and transport.

pub mod connection;
pub mod device_info;
pub mod diagnostics;
pub mod discovery;
pub mod executor;
pub mod integrity;
pub mod locator;
pub mod server;
pub mod version;

pub use connection::{
    wireless_connect, wireless_disconnect, AuthorizationState, SelectedDevice, WirelessEndpoint,
};
pub use device_info::{DeviceInfo, DeviceInfoCollector};
pub use diagnostics::AdbDiagnostics;
pub use discovery::{
    parse_devices_output, DeviceInventory, DeviceState, DiscoveredDevice, DiscoveredTransport,
};
pub use executor::{CommandExecutor, DeviceCommandQueue, ExecutionConfig};
pub use integrity::{verify, IntegrityResult, PINNED_VERSION};
pub use locator::{locate, AdbLocation, AdbSource};
pub use server::{AdbServer, ServerState};
pub use version::{detect as detect_version, AdbVersion};

pub fn ping() -> &'static str {
    "adb-engine"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_returns_crate_name() {
        assert_eq!(ping(), "adb-engine");
    }
}
