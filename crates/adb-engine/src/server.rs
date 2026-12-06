//! ADB server lifecycle management.

use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerState {
    Running,
    NotRunning,
    Unknown,
}

#[derive(Clone, Debug)]
pub struct ServerInfo {
    pub state: ServerState,
    pub version: Option<String>,
}

pub struct AdbServer {
    pub adb_path: String,
}

impl AdbServer {
    pub fn new(adb_path: impl Into<String>) -> Self {
        Self {
            adb_path: adb_path.into(),
        }
    }

    /// Detect whether an ADB server is already running.
    pub fn detect(&self) -> ServerState {
        let output = Command::new(&self.adb_path).args(["devices"]).output();
        match output {
            Ok(o) => {
                if o.status.success() {
                    ServerState::Running
                } else {
                    ServerState::NotRunning
                }
            }
            Err(_) => ServerState::Unknown,
        }
    }

    /// Start the ADB server if not running. Does not kill an existing server.
    pub fn start(&self) -> Result<(), String> {
        let status = Command::new(&self.adb_path)
            .arg("start-server")
            .status()
            .map_err(|e| format!("failed to start adb server: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("adb start-server exited with {status}"))
        }
    }

    /// Restart the server (kill + start). Requires explicit consent because it
    /// may terminate a server owned by another application.
    pub fn restart(&self, consent: bool) -> Result<(), String> {
        if !consent {
            return Err("restart requires explicit user consent".into());
        }
        let _ = Command::new(&self.adb_path).arg("kill-server").status();
        self.start()
    }

    /// Ensure a server is available, starting one if needed.
    pub fn ensure(&self) -> Result<ServerState, String> {
        match self.detect() {
            ServerState::Running => Ok(ServerState::Running),
            _ => {
                self.start()?;
                Ok(self.detect())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_server_stores_path() {
        let s = AdbServer::new("/usr/bin/adb");
        assert_eq!(s.adb_path, "/usr/bin/adb");
    }
}
