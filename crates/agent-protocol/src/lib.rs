//! agent-protocol: desktop/agent protocol definitions.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_MESSAGE_BYTES: usize = 4 * 1024 * 1024;
pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability {
    pub name: String,
    pub version: String,
    pub available: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub manufacturer: String,
    pub model: String,
    pub android_version: String,
    pub sdk_level: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentStatus {
    pub version: String,
    pub access_mode: String,
    pub capabilities: Vec<Capability>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppInventoryItem {
    pub package_name: String,
    pub version: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationRequest {
    pub id: String,
    pub idempotency_key: String,
    pub operation: String,
    pub target: String,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
    #[serde(default = "default_timeout")]
    pub timeout_ms: u64,
}

fn default_timeout() -> u64 {
    DEFAULT_TIMEOUT_MS
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationResult {
    pub id: String,
    pub success: bool,
    pub code: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileTransferChunk {
    pub transfer_id: String,
    pub data: Vec<u8>,
    pub offset: i64,
    pub last: bool,
    pub checksum: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Telemetry {
    pub metric: String,
    pub value: f64,
    pub timestamp_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub r#type: String,
    pub payload_json: String,
    pub timestamp_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtoError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope {
    pub protocol_version: u32,
    pub kind: String,
    pub payload_json: String,
}

pub fn is_compatible(remote: u32) -> bool {
    // forward/backward compatible within same major (v1)
    remote == PROTOCOL_VERSION
}

pub fn encode<T: Serialize>(kind: &str, value: &T) -> Result<Envelope, String> {
    let payload = serde_json::to_string(value).map_err(|e| e.to_string())?;
    if payload.len() > MAX_MESSAGE_BYTES {
        return Err("message too large".into());
    }
    Ok(Envelope {
        protocol_version: PROTOCOL_VERSION,
        kind: kind.into(),
        payload_json: payload,
    })
}

pub fn decode<T: for<'de> Deserialize<'de>>(env: &Envelope) -> Result<T, String> {
    if env.protocol_version != PROTOCOL_VERSION {
        return Err(format!("incompatible protocol version {}", env.protocol_version));
    }
    if env.payload_json.len() > MAX_MESSAGE_BYTES {
        return Err("message too large".into());
    }
    serde_json::from_str(&env.payload_json).map_err(|e| e.to_string())
}

pub fn cancelled() -> bool {
    false
}

pub fn idempotency_key(op: &OperationRequest) -> &str {
    &op.idempotency_key
}

pub fn ping() -> &'static str {
    "agent-protocol"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compatible() {
        assert!(is_compatible(PROTOCOL_VERSION));
        assert!(!is_compatible(99));
    }

    #[test]
    fn encode_decode() {
        let req = OperationRequest {
            id: "1".into(),
            idempotency_key: "k".into(),
            operation: "scan".into(),
            target: "dev".into(),
            params: BTreeMap::new(),
            timeout_ms: 1000,
        };
        let env = encode("op", &req).unwrap();
        let dec: OperationRequest = decode(&env).unwrap();
        assert_eq!(dec, req);
    }

    #[test]
    fn version_mismatch() {
        let env = Envelope { protocol_version: 2, kind: "x".into(), payload_json: "{}".into() };
        let r: Result<Capability, _> = decode(&env);
        assert!(r.is_err());
    }

    #[test]
    fn size_limit() {
        let big = "x".repeat(MAX_MESSAGE_BYTES + 1);
        let env = Envelope { protocol_version: PROTOCOL_VERSION, kind: "x".into(), payload_json: big };
        let r: Result<Capability, _> = decode(&env);
        assert!(r.is_err());
    }

    #[test]
    fn unknown_fields_ignored() {
        let json = r#"{"name":"a","version":"1","available":true,"extra":5}"#;
        let env = Envelope { protocol_version: PROTOCOL_VERSION, kind: "cap".into(), payload_json: json.into() };
        let c: Capability = decode(&env).unwrap();
        assert_eq!(c.name, "a");
    }

    #[test]
    fn ping_works() {
        assert_eq!(super::ping(), "agent-protocol");
    }
}
