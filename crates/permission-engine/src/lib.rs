//! permission-engine: app permissions and AppOps.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionState {
    Declared,
    Granted,
    Denied,
    Special,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProtectionLevel {
    Normal,
    Dangerous,
    Signature,
    Special,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionInfo {
    pub name: String,
    pub state: PermissionState,
    pub protection: ProtectionLevel,
    pub group: Option<String>,
    pub description: Option<String>,
    pub source: String, // declared/granted
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppOp {
    pub name: String,
    pub mode: String, // allow/ignore/deny/foreground/default
    pub supported: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionSnapshot {
    pub package_name: String,
    pub user_id: Option<String>,
    pub declared: Vec<String>,
    pub granted: Vec<String>,
    pub denied: Vec<String>,
    pub special: Vec<String>,
    pub appops: Vec<AppOp>,
}

pub fn parse_permissions_dumpsys(output: &str) -> PermissionSnapshot {
    let mut snapshot = PermissionSnapshot {
        package_name: String::new(),
        user_id: None,
        declared: Vec::new(),
        granted: Vec::new(),
        denied: Vec::new(),
        special: Vec::new(),
        appops: Vec::new(),
    };
    let mut in_perms = false;
    for line in output.lines() {
        let t = line.trim();
        if t.starts_with("Package [") {
            if let Some(start) = t.find('[') {
                if let Some(end) = t.find(']') {
                    snapshot.package_name = t[start + 1..end].to_string();
                }
            }
            continue;
        }
        if t.starts_with("requested permissions:") || t.starts_with("install permissions:") || t.starts_with("runtime permissions:") {
            in_perms = true;
            continue;
        }
        if t.is_empty() {
            in_perms = false;
            continue;
        }
        if in_perms {
            // lines like "android.permission.CAMERA: granted=true, flags=..."
            if t.contains(':') {
                let name = t.split(':').next().unwrap_or("").trim();
                if name.starts_with("android.permission.") || name.contains('.') {
                    if !snapshot.declared.contains(&name.to_string()) {
                        snapshot.declared.push(name.to_string());
                    }
                    if t.contains("granted=true") {
                        if !snapshot.granted.contains(&name.to_string()) {
                            snapshot.granted.push(name.to_string());
                        }
                    } else if t.contains("granted=false") {
                        if !snapshot.denied.contains(&name.to_string()) {
                            snapshot.denied.push(name.to_string());
                        }
                    }
                }
            }
        }
        // appops: "android:coarse_location: ignore" etc
        if t.starts_with("AppOps") {
            // skip header
        }
    }
    // special permissions heuristic: SYSTEM_ALERT_WINDOW etc
    for p in &snapshot.declared {
        if p.contains("SYSTEM_ALERT_WINDOW") || p.contains("WRITE_SETTINGS") || p.contains("MANAGE_EXTERNAL_STORAGE") {
            if !snapshot.special.contains(p) {
                snapshot.special.push(p.clone());
            }
        }
    }
    snapshot
}

pub fn protection_level(perm: &str) -> ProtectionLevel {
    let p = perm.to_lowercase();
    if p.contains("system_alert_window") || p.contains("write_settings") || p.contains("manage_external_storage") {
        ProtectionLevel::Special
    } else if p.contains("camera") || p.contains("location") || p.contains("microphone") || p.contains("storage") || p.contains("contacts") {
        ProtectionLevel::Dangerous
    } else if p.contains("signature") {
        ProtectionLevel::Signature
    } else if p.is_empty() {
        ProtectionLevel::Unknown
    } else {
        ProtectionLevel::Normal
    }
}

pub fn is_special_permission(perm: &str) -> bool {
    matches!(protection_level(perm), ProtectionLevel::Special)
}

pub fn grant_command(device_id: &str, user_id: Option<&str>, package: &str, permission: &str) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string()];
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push("shell".to_string());
    args.push("pm".to_string());
    args.push("grant".to_string());
    args.push(package.to_string());
    args.push(permission.to_string());
    args
}

pub fn revoke_command(device_id: &str, user_id: Option<&str>, package: &str, permission: &str) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string()];
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push("shell".to_string());
    args.push("pm".to_string());
    args.push("revoke".to_string());
    args.push(package.to_string());
    args.push(permission.to_string());
    args
}

pub fn appops_set_command(device_id: &str, user_id: Option<&str>, package: &str, op: &str, mode: &str) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string(), "shell".to_string()];
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push("appops".to_string());
    args.push("set".to_string());
    args.push(package.to_string());
    args.push(op.to_string());
    args.push(mode.to_string());
    args
}

pub fn appops_get_command(device_id: &str, package: &str) -> Vec<String> {
    vec![
        "-s".to_string(),
        device_id.to_string(),
        "shell".to_string(),
        "appops".to_string(),
        "get".to_string(),
        package.to_string(),
    ]
}

pub fn supports_grant(perm: &str, state: PermissionState) -> bool {
    // runtime dangerous permissions can be granted/revoked
    !is_special_permission(perm) && state != PermissionState::Special
}

pub fn unsupported_reason(perm: &str, op: &str) -> Option<String> {
    if is_special_permission(perm) {
        Some(format!("{} requires user action in system settings", perm))
    } else if op == "grant" || op == "revoke" {
        None
    } else {
        Some("operation not supported".into())
    }
}

pub fn verify_granted(dumpsys_output: &str, permission: &str) -> bool {
    for line in dumpsys_output.lines() {
        let t = line.trim();
        if t.starts_with(permission) && t.contains("granted=true") {
            return true;
        }
    }
    false
}

pub fn verify_revoked(dumpsys_output: &str, permission: &str) -> bool {
    for line in dumpsys_output.lines() {
        let t = line.trim();
        if t.starts_with(permission) && t.contains("granted=false") {
            return true;
        }
    }
    false
}

pub fn settings_link_for(perm: &str) -> Option<String> {
    if perm.contains("SYSTEM_ALERT_WINDOW") {
        Some("android.settings.action.MANAGE_OVERLAY_PERMISSION".into())
    } else if perm.contains("WRITE_SETTINGS") {
        Some("android.settings.action.MANAGE_WRITE_SETTINGS".into())
    } else if perm.contains("MANAGE_EXTERNAL_STORAGE") {
        Some("android.settings.MANAGE_ALL_FILES_ACCESS_PERMISSION".into())
    } else {
        None
    }
}

pub fn ping() -> &'static str {
    "permission-engine"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_permissions() {
        let out = "Package [com.x] (abc)\n  requested permissions:\n  android.permission.CAMERA: granted=true\n  android.permission.RECORD_AUDIO: granted=false\n";
        let snap = parse_permissions_dumpsys(out);
        assert_eq!(snap.package_name, "com.x");
        assert!(snap.granted.contains(&"android.permission.CAMERA".to_string()));
        assert!(snap.denied.contains(&"android.permission.RECORD_AUDIO".to_string()));
    }

    #[test]
    fn special_detection() {
        assert!(is_special_permission("android.permission.SYSTEM_ALERT_WINDOW"));
        assert!(!is_special_permission("android.permission.CAMERA"));
    }

    #[test]
    fn commands() {
        let g = grant_command("dev", Some("0"), "com.x", "android.permission.CAMERA");
        assert!(g.contains(&"grant".to_string()));
        let r = revoke_command("dev", None, "com.x", "android.permission.CAMERA");
        assert!(r.contains(&"revoke".to_string()));
    }

    #[test]
    fn verify() {
        let out = "android.permission.CAMERA: granted=true";
        assert!(verify_granted(out, "android.permission.CAMERA"));
        let out2 = "android.permission.CAMERA: granted=false";
        assert!(verify_revoked(out2, "android.permission.CAMERA"));
    }

    #[test]
    fn ping_works() {
        assert_eq!(super::ping(), "permission-engine");
    }
}
