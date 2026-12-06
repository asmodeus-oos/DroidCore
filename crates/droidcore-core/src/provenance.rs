//! Source and provenance metadata for device observations.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObservationSource {
    Adb,
    Agent,
    Shizuku,
    Root,
    Manual,
    Cached,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub source: ObservationSource,
    pub collected_at_ms: i64,
    pub device_id: Option<crate::ids::DeviceId>,
    pub agent_session: Option<crate::ids::AgentSessionId>,
}

impl Provenance {
    pub fn new(source: ObservationSource, collected_at_ms: i64) -> Self {
        Self {
            source,
            collected_at_ms,
            device_id: None,
            agent_session: None,
        }
    }
}
