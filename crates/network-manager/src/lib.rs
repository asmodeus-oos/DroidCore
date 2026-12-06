//! network-manager: connectivity and optional network policy.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectivityState {
    Unknown,
    Connected,
    Disconnected,
    VpnActive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NetworkMechanism {
    None,
    Vpn,
    Shizuku,
    RootFirewall,
}

impl NetworkMechanism {
    pub fn is_enforcement_available(&self) -> bool {
        !matches!(self, Self::None)
    }
    pub fn label(&self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Vpn => "vpn",
            Self::Shizuku => "shizuku",
            Self::RootFirewall => "root_firewall",
        }
    }
    pub fn limitations(&self) -> &'static str {
        match self {
            Self::None => "No enforcement mechanism available; controls disabled.",
            Self::Vpn => "VPN-based filtering requires user consent and may affect all traffic.",
            Self::Shizuku => "Shizuku adapter limited to supported operations.",
            Self::RootFirewall => "Root firewall requires root access and device support.",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityInput {
    pub vpn_consent: bool,
    pub shizuku_available: bool,
    pub root_available: bool,
}

pub fn detect_mechanism(input: &CapabilityInput) -> NetworkMechanism {
    if input.root_available {
        NetworkMechanism::RootFirewall
    } else if input.shizuku_available {
        NetworkMechanism::Shizuku
    } else if input.vpn_consent {
        NetworkMechanism::Vpn
    } else {
        NetworkMechanism::None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyAction {
    Allow,
    Block,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkPolicy {
    pub package_name: String,
    pub action: PolicyAction,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyPreview {
    pub mechanism: NetworkMechanism,
    pub changes: Vec<NetworkPolicy>,
    pub warnings: Vec<String>,
}

pub fn preview_policies(mechanism: NetworkMechanism, policies: &[NetworkPolicy]) -> PolicyPreview {
    let mut warnings = Vec::new();
    if !mechanism.is_enforcement_available() {
        warnings.push("No enforcement mechanism; policies will not apply.".into());
    }
    PolicyPreview {
        mechanism,
        changes: policies.to_vec(),
        warnings,
    }
}

pub fn emergency_disable() -> NetworkMechanism {
    NetworkMechanism::None
}

pub fn is_dns_ipv4_ipv6_edge_case(host: &str) -> bool {
    // simple validation helper
    host.contains(':') || host.chars().all(|c| c.is_ascii_digit() || c == '.')
}

pub fn ping() -> &'static str {
    "network-manager"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_none_without_consent() {
        let m = detect_mechanism(&CapabilityInput { vpn_consent: false, shizuku_available: false, root_available: false });
        assert_eq!(m, NetworkMechanism::None);
        assert!(!m.is_enforcement_available());
    }

    #[test]
    fn detect_vpn() {
        let m = detect_mechanism(&CapabilityInput { vpn_consent: true, shizuku_available: false, root_available: false });
        assert_eq!(m, NetworkMechanism::Vpn);
    }

    #[test]
    fn emergency_disable_works() {
        assert_eq!(emergency_disable(), NetworkMechanism::None);
    }

    #[test]
    fn preview_warns_none() {
        let p = preview_policies(NetworkMechanism::None, &[]);
        assert!(!p.warnings.is_empty());
    }

    #[test]
    fn ping_works() {
        assert_eq!(super::ping(), "network-manager");
    }
}
