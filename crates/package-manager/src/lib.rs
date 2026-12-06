//! package-manager: APK/package inventory and metadata.

use droidcore_core::time::TimestampMs;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PackageInfo {
    pub package_name: String,
    pub label: Option<String>,
    pub version_name: Option<String>,
    pub version_code: Option<i64>,
    pub system: bool,
    pub user_installed: bool,
    pub enabled: bool,
    pub installed_for_user: bool,
    pub install_state: Option<String>,
    pub installer: Option<String>,
    pub target_sdk: Option<i32>,
    pub uid: Option<i32>,
    pub apk_paths: Vec<String>,
    pub size_bytes: Option<u64>,
    pub data_size_bytes: Option<u64>,
    pub cache_size_bytes: Option<u64>,
    pub permissions: Vec<String>,
    pub activities: Vec<String>,
    pub services: Vec<String>,
    pub receivers: Vec<String>,
    pub providers: Vec<String>,
}

impl PackageInfo {
    pub fn new(package_name: impl Into<String>) -> Self {
        Self {
            package_name: package_name.into(),
            enabled: true,
            installed_for_user: true,
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PackageInventory {
    pub device_id: String,
    pub user_id: Option<String>,
    pub collected_at_ms: TimestampMs,
    pub source: String,
    pub packages: Vec<PackageInfo>,
}

impl PackageInventory {
    pub fn new(device_id: impl Into<String>, user_id: Option<String>) -> Self {
        Self {
            device_id: device_id.into(),
            user_id,
            collected_at_ms: droidcore_core::time::utc_now_ms(),
            source: "pm".into(),
            packages: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct InventoryDiff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub changed: Vec<String>,
}

pub fn diff_inventory(old: &PackageInventory, new: &PackageInventory) -> InventoryDiff {
    let old_names: BTreeSet<&str> = old.packages.iter().map(|p| p.package_name.as_str()).collect();
    let new_names: BTreeSet<&str> = new.packages.iter().map(|p| p.package_name.as_str()).collect();
    let added = new_names.difference(&old_names).map(|s| s.to_string()).collect();
    let removed = old_names.difference(&new_names).map(|s| s.to_string()).collect();
    let changed = new
        .packages
        .iter()
        .filter_map(|np| {
            if let Some(op) = old.packages.iter().find(|p| p.package_name == np.package_name) {
                if op != np {
                    Some(np.package_name.clone())
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect();
    InventoryDiff {
        added,
        removed,
        changed,
    }
}

// --- parsing helpers ---

/// Parse `pm list packages` output into package names.
pub fn parse_pm_list_packages(output: &str) -> Vec<String> {
    parse_package_list(output)
}

pub fn parse_package_list(output: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in output.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("package:") {
            // handle "package:/path=com.example" (pm list packages -f)
            let name = if let Some(idx) = rest.rfind('=') {
                rest[idx + 1..].trim()
            } else {
                rest.trim()
            };
            if !name.is_empty() {
                out.push(name.to_string());
            }
        }
    }
    out
}

/// Parse `pm list packages -f` into (path, package) pairs.
pub fn parse_pm_list_packages_with_paths(output: &str) -> Vec<(Option<String>, String)> {
    let mut out = Vec::new();
    for line in output.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("package:") {
            if let Some(idx) = rest.rfind('=') {
                let path = rest[..idx].trim();
                let name = rest[idx + 1..].trim();
                if !name.is_empty() {
                    out.push((Some(path.to_string()), name.to_string()));
                }
            } else {
                out.push((None, rest.trim().to_string()));
            }
        }
    }
    out
}

/// Parse a single `dumpsys package <pkg>` output (best effort, partial-safe).
pub fn parse_dumpsys_package(output: &str) -> Option<PackageInfo> {
    let mut info = PackageInfo::default();
    let mut found = false;
    for line in output.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("Package [") {
            // Package [com.example] (...)
            if let Some(end) = rest.find(']') {
                info.package_name = rest[..end].to_string();
                found = true;
            }
            continue;
        }
        if info.package_name.is_empty() {
            // try "packageName=com.example"
            if let Some(v) = value_after(t, "packageName=") {
                info.package_name = v;
                found = true;
                continue;
            }
        }
        if let Some(v) = value_after(t, "versionName=") {
            info.version_name = Some(v);
            continue;
        }
        if let Some(v) = value_after(t, "versionCode=") {
            if let Ok(n) = v.split_whitespace().next().unwrap_or("").parse::<i64>() {
                info.version_code = Some(n);
            }
            if let Some(ts) = value_after(t, "targetSdk=") {
                if let Ok(n) = ts.split_whitespace().next().unwrap_or("").parse::<i32>() {
                    info.target_sdk = Some(n);
                }
            }
            continue;
        }
        if let Some(v) = value_after(t, "targetSdk=") {
            if let Ok(n) = v.split_whitespace().next().unwrap_or("").parse::<i32>() {
                info.target_sdk = Some(n);
            }
            continue;
        }
        if let Some(v) = value_after(t, "targetSdk=") {
            if let Ok(n) = v.parse::<i32>() {
                info.target_sdk = Some(n);
            }
            continue;
        }
        if t.starts_with("userId=") || t.contains("uid=") {
            // uid=1000
            if let Some(v) = value_after(t, "uid=") {
                if let Ok(n) = v.split_whitespace().next().unwrap_or("").parse::<i32>() {
                    info.uid = Some(n);
                }
            }
            continue;
        }
        if t.contains("enabled=") {
            if let Some(v) = value_after(t, "enabled=") {
                info.enabled = v == "true" || v == "1";
            }
            continue;
        }
        if t.starts_with("codePath=") {
            if let Some(v) = value_after(t, "codePath=") {
                info.apk_paths.push(v);
            }
            continue;
        }
        if t.starts_with("resourcePath=") || t.starts_with("legacyNativeLibraryDir=") {
            continue;
        }
        if t.starts_with("permission ") {
            // permission com.example.PERM: granted=true
            if let Some(name) = t.split_whitespace().nth(1) {
                info.permissions.push(name.trim_end_matches(':').to_string());
            }
            continue;
        }
        if t.starts_with("Activity ") || t.starts_with("android.app.") {
            // best-effort: collect component names after "Activity "
        }
    }
    // collect component lists by scanning for known section headers would be complex;
    // attempt simple extraction of lines under "activities:" etc.
    parse_components(output, &mut info);
    if !found && info.package_name.is_empty() {
        return None;
    }
    if info.package_name.is_empty() {
        return None;
    }
    Some(info)
}

fn parse_components(output: &str, info: &mut PackageInfo) {
    let mut section: Option<&str> = None;
    for line in output.lines() {
        let t = line.trim();
        let lower = t.to_lowercase();
        if lower.starts_with("activities:") {
            section = Some("act");
            continue;
        }
        if lower.starts_with("services:") {
            section = Some("svc");
            continue;
        }
        if lower.starts_with("receivers:") {
            section = Some("rcv");
            continue;
        }
        if lower.starts_with("providers:") {
            section = Some("prv");
            continue;
        }
        if t.is_empty() {
            section = None;
            continue;
        }
        if let Some(sec) = section {
            // component lines like "com.example.FooActivity"
            let name = t.split_whitespace().next().unwrap_or("");
            if name.contains('.') {
                match sec {
                    "act" => info.activities.push(name.to_string()),
                    "svc" => info.services.push(name.to_string()),
                    "rcv" => info.receivers.push(name.to_string()),
                    "prv" => info.providers.push(name.to_string()),
                    _ => {}
                }
            }
        }
    }
}

fn value_after<'a>(line: &'a str, key: &str) -> Option<String> {
    let idx = line.find(key)?;
    let rest = &line[idx + key.len()..];
    let end = rest.find(|c: char| c == ',' || c == ';' || c == ' ' && false).unwrap_or(rest.len());
    // cut at comma or newline; spaces allowed in paths? take until comma
    let val = rest.split(',').next().unwrap_or(rest).trim();
    if val.is_empty() {
        None
    } else {
        Some(val.to_string())
    }
}

// --- command builders ---

pub fn pm_list_command(device_id: &str, user_id: Option<&str>) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string()];
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push("shell".to_string());
    args.push("pm".to_string());
    args.push("list".to_string());
    args.push("packages".to_string());
    // include paths for size/location
    args.push("-f".to_string());
    if let Some(u) = user_id {
        // pm supports --user before list? ensure
        let _ = u;
    }
    args
}

pub fn pm_dumpsys_command(device_id: &str, package: &str, user_id: Option<&str>) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string()];
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push("shell".to_string());
    args.push("dumpsys".to_string());
    args.push("package".to_string());
    args.push(package.to_string());
    args
}

pub fn pm_path_command(device_id: &str, package: &str) -> Vec<String> {
    vec![
        "-s".to_string(),
        device_id.to_string(),
        "shell".to_string(),
        "pm".to_string(),
        "path".to_string(),
        package.to_string(),
    ]
}

// --- storage size helpers (best effort) ---

pub fn parse_du_output(output: &str) -> Option<u64> {
    // "1234 /data/..."
    let first = output.split_whitespace().next()?;
    first.parse::<u64>().ok()
}

// --- inventory collection abstraction ---

pub trait PackageInventorySource {
    fn list_packages(&self, device_id: &str, user_id: Option<&str>) -> Result<Vec<String>, String>;
}

pub fn build_inventory(
    device_id: &str,
    user_id: Option<String>,
    package_names: Vec<String>,
) -> PackageInventory {
    let mut inv = PackageInventory::new(device_id, user_id);
    for name in package_names {
        inv.packages.push(PackageInfo::new(name));
    }
    inv
}

// --- aliases for compatibility ---
pub use parse_pm_list_packages as parse_packages;
pub use parse_package_list as parse_installed_packages;
pub fn ping() -> &'static str {
    "package-manager"
}

// --- 7. APK library helpers ---

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ApkMetadata {
    pub package_name: Option<String>,
    pub label: Option<String>,
    pub version_name: Option<String>,
    pub version_code: Option<i64>,
    pub min_sdk: Option<i32>,
    pub target_sdk: Option<i32>,
    pub abi: Vec<String>,
    pub permissions: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApkLibraryItem {
    pub id: String,
    pub path: String,
    pub file_name: String,
    pub package_name: Option<String>,
    pub label: Option<String>,
    pub version_name: Option<String>,
    pub version_code: Option<i64>,
    pub sha256: String,
    pub size_bytes: u64,
    pub source: String,
    pub imported_at_ms: i64,
    pub signing_cert: Option<String>,
}

pub fn sha256_file(path: &std::path::Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    use std::fs::File;
    use std::io::Read;
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub fn detect_duplicate(items: &[ApkLibraryItem], hash: &str) -> bool {
    items.iter().any(|i| i.sha256 == hash)
}

pub fn detect_same_package_different_version(items: &[ApkLibraryItem], package: &str, version_code: Option<i64>) -> bool {
    items.iter().any(|i| i.package_name.as_deref() == Some(package) && i.version_code != version_code)
}

pub fn detect_downgrade(existing_version_code: Option<i64>, new_version_code: Option<i64>) -> bool {
    match (existing_version_code, new_version_code) {
        (Some(e), Some(n)) => n < e,
        _ => false,
    }
}

pub fn detect_signature_mismatch(sig1: Option<&str>, sig2: Option<&str>) -> bool {
    match (sig1, sig2) {
        (Some(a), Some(b)) => a != b,
        _ => false,
    }
}

pub fn parse_aapt_badging(output: &str) -> ApkMetadata {
    let mut meta = ApkMetadata::default();
    for line in output.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("package:") {
            // name='com.x' versionCode='1' versionName='1.0'
            meta.package_name = extract_attr(rest, "name");
            if let Some(vc) = extract_attr(rest, "versionCode") {
                meta.version_code = vc.parse().ok();
            }
            meta.version_name = extract_attr(rest, "versionName");
        } else if let Some(rest) = t.strip_prefix("sdkVersion:") {
            meta.min_sdk = rest.trim().trim_matches('\'').parse().ok();
        } else if let Some(rest) = t.strip_prefix("targetSdkVersion:") {
            meta.target_sdk = rest.trim().trim_matches('\'').parse().ok();
        } else if t.starts_with("application-label:") {
            meta.label = Some(t.trim_start_matches("application-label:").trim().trim_matches('\'').to_string());
        } else if t.starts_with("native-code:") {
            // native-code: 'arm64-v8a' 'armeabi-v7a'
            for part in t.split_whitespace() {
                let p = part.trim().trim_matches('\'');
                if !p.is_empty() && !p.starts_with("native-code") {
                    meta.abi.push(p.to_string());
                }
            }
        } else if t.starts_with("uses-permission:") {
            if let Some(p) = extract_attr(t, "name") {
                meta.permissions.push(p);
            }
        }
    }
    meta
}

fn extract_attr(s: &str, key: &str) -> Option<String> {
    let needle = format!("{}=", key);
    let idx = s.find(&needle)?;
    let rest = &s[idx + needle.len()..];
    let quote = rest.chars().next()?;
    if quote == '\'' {
        let end = rest[1..].find('\'')? + 1;
        Some(rest[1..end].to_string())
    } else {
        // unquoted until space
        Some(rest.split_whitespace().next()?.to_string())
    }
}

// --- 6.3/6.4/6.5 application operations ---

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageOperation {
    InstallApk { apk_path: String },
    InstallSplit { apk_paths: Vec<String> },
    InstallApks { archive_path: String },
    InstallBatch { apk_paths: Vec<String> },
    Disable,
    Enable,
    Uninstall,
    UninstallUser,
    ClearData,
    ClearCache,
    ForceStop,
    Launch { activity: Option<String> },
    ExtractApk { destination: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationTarget {
    pub device_id: String,
    pub user_id: Option<String>,
    pub package_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationRequest {
    pub id: String,
    pub target: OperationTarget,
    pub operation: PackageOperation,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationResult {
    pub request_id: String,
    pub success: bool,
    pub output: String,
    pub verified: bool,
    pub final_state: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchOperationReport {
    pub total: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub per_package: Vec<(String, bool, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationDetail {
    pub package_name: String,
    pub label: Option<String>,
    pub version_name: Option<String>,
    pub version_code: Option<i64>,
    pub system: bool,
    pub enabled: bool,
    pub installer: Option<String>,
    pub target_sdk: Option<i32>,
    pub uid: Option<i32>,
    pub apk_paths: Vec<String>,
    pub permissions: Vec<String>,
    pub activities: Vec<String>,
    pub services: Vec<String>,
    pub receivers: Vec<String>,
    pub providers: Vec<String>,
    pub signing: Option<String>,
    pub catalog_assessment: Option<String>,
    pub dependencies: Vec<String>,
    pub warnings: Vec<String>,
    pub install_state_per_user: Vec<(String, bool)>,
}

impl ApplicationDetail {
    pub fn from_package_info(p: &PackageInfo) -> Self {
        Self {
            package_name: p.package_name.clone(),
            label: p.label.clone(),
            version_name: p.version_name.clone(),
            version_code: p.version_code,
            system: p.system,
            enabled: p.enabled,
            installer: p.installer.clone(),
            target_sdk: p.target_sdk,
            uid: p.uid,
            apk_paths: p.apk_paths.clone(),
            permissions: p.permissions.clone(),
            activities: p.activities.clone(),
            services: p.services.clone(),
            receivers: p.receivers.clone(),
            providers: p.providers.clone(),
            signing: None,
            catalog_assessment: None,
            dependencies: Vec::new(),
            warnings: Vec::new(),
            install_state_per_user: vec![("0".to_string(), p.installed_for_user)],
        }
    }
}

pub fn is_destructive(op: &PackageOperation) -> bool {
    matches!(
        op,
        PackageOperation::Disable
            | PackageOperation::Uninstall
            | PackageOperation::UninstallUser
            | PackageOperation::ClearData
            | PackageOperation::ClearCache
            | PackageOperation::ForceStop
            | PackageOperation::InstallBatch { .. }
    )
}

pub fn is_irreversible(op: &PackageOperation) -> bool {
    matches!(
        op,
        PackageOperation::Uninstall | PackageOperation::UninstallUser | PackageOperation::ClearData
    )
}

pub fn requires_confirmation(op: &PackageOperation) -> bool {
    is_destructive(op)
}

pub fn requires_strong_confirmation(op: &PackageOperation, batch_size: usize) -> bool {
    is_destructive(op) && batch_size > 1
}

pub fn operation_safety_summary(req: &OperationRequest, batch_size: usize) -> String {
    let destructive = is_destructive(&req.operation);
    let irreversible = is_irreversible(&req.operation);
    format!(
        "Device: {} | User: {} | Package: {} | Action: {:?} | Destructive: {} | Irreversible: {} | Batch: {}",
        req.target.device_id,
        req.target.user_id.as_deref().unwrap_or("default"),
        req.target.package_name.as_deref().unwrap_or("-"),
        req.operation,
        destructive,
        irreversible,
        batch_size
    )
}

// Command builders returning adb argument arrays.
pub fn install_apk_command(device_id: &str, user_id: Option<&str>, apk_path: &str) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string()];
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push("install".to_string());
    args.push("-r".to_string());
    args.push(apk_path.to_string());
    args
}

pub fn install_split_command(device_id: &str, user_id: Option<&str>, apk_paths: &[String]) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string()];
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push("install-multiple".to_string());
    args.push("-r".to_string());
    for p in apk_paths {
        args.push(p.clone());
    }
    args
}

pub fn disable_command(device_id: &str, user_id: Option<&str>, package: &str) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string(), "shell".to_string()];
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push("pm".to_string());
    args.push("disable-user".to_string());
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push(package.to_string());
    args
}

pub fn enable_command(device_id: &str, user_id: Option<&str>, package: &str) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string(), "shell".to_string()];
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push("pm".to_string());
    args.push("enable".to_string());
    args.push(package.to_string());
    args
}

pub fn uninstall_command(device_id: &str, user_id: Option<&str>, package: &str) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string()];
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push("uninstall".to_string());
    args.push(package.to_string());
    args
}

pub fn clear_data_command(device_id: &str, user_id: Option<&str>, package: &str) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string(), "shell".to_string()];
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push("pm".to_string());
    args.push("clear".to_string());
    args.push(package.to_string());
    args
}

pub fn force_stop_command(device_id: &str, user_id: Option<&str>, package: &str) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string(), "shell".to_string()];
    if let Some(u) = user_id {
        args.push("--user".to_string());
        args.push(u.to_string());
    }
    args.push("am".to_string());
    args.push("force-stop".to_string());
    args.push(package.to_string());
    args
}

pub fn launch_command(device_id: &str, package: &str, activity: Option<&str>) -> Vec<String> {
    let mut args = vec!["-s".to_string(), device_id.to_string(), "shell".to_string()];
    if let Some(act) = activity {
        args.push("am".to_string());
        args.push("start".to_string());
        args.push("-n".to_string());
        args.push(format!("{}/{}", package, act));
    } else {
        args.push("monkey".to_string());
        args.push("-p".to_string());
        args.push(package.to_string());
        args.push("1".to_string());
    }
    args
}

pub fn extract_apk_command(device_id: &str, package: &str) -> Vec<String> {
    vec![
        "-s".to_string(),
        device_id.to_string(),
        "shell".to_string(),
        "pm".to_string(),
        "path".to_string(),
        package.to_string(),
    ]
}

// Verification helpers.
pub fn verify_installed(pm_list_output: &str, package: &str) -> bool {
    parse_package_list(pm_list_output).iter().any(|p| p == package)
}

pub fn verify_uninstalled(pm_list_output: &str, package: &str) -> bool {
    !verify_installed(pm_list_output, package)
}

pub fn verify_enabled(dumpsys_output: &str) -> Option<bool> {
    for line in dumpsys_output.lines() {
        let t = line.trim();
        if let Some(v) = value_after(t, "enabled=") {
            return Some(v == "true" || v == "1");
        }
    }
    None
}

pub fn batch_operation_report(results: &[(String, bool, String)]) -> BatchOperationReport {
    let total = results.len();
    let succeeded = results.iter().filter(|r| r.1).count();
    let failed = total - succeeded;
    BatchOperationReport {
        total,
        succeeded,
        failed,
        per_package: results.to_vec(),
    }
}

// duplicate submission guard
pub struct OperationGuard {
    in_flight: std::collections::HashSet<String>,
}

impl OperationGuard {
    pub fn new() -> Self {
        Self {
            in_flight: std::collections::HashSet::new(),
        }
    }
    pub fn try_start(&mut self, key: &str) -> bool {
        if self.in_flight.contains(key) {
            false
        } else {
            self.in_flight.insert(key.to_string());
            true
        }
    }
    pub fn finish(&mut self, key: &str) {
        self.in_flight.remove(key);
    }
}

impl Default for OperationGuard {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_pm_list() {
        let out = "package:com.foo\npackage:com.bar\n";
        let pkgs = parse_package_list(out);
        assert_eq!(pkgs, vec!["com.foo", "com.bar"]);
    }

    #[test]
    fn parse_pm_list_with_paths() {
        let out = "package:/data/app/com.foo-1/base.apk=com.foo\n";
        let res = parse_pm_list_packages_with_paths(out);
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].1, "com.foo");
    }

    #[test]
    fn parse_dumpsys_basic() {
        let out = "Package [com.example] (abc)\n  versionName=1.2.3\n  versionCode=42 targetSdk=33\n  uid=10123\n  enabled=true\n  codePath=/data/app/com.example\n  permission com.example.P: granted=true\n  activities:\n  com.example.MainActivity\n  services:\n  com.example.Svc\n";
        let info = parse_dumpsys_package(out).unwrap();
        assert_eq!(info.package_name, "com.example");
        assert_eq!(info.version_name.as_deref(), Some("1.2.3"));
        assert_eq!(info.version_code, Some(42));
        assert_eq!(info.target_sdk, Some(33));
        assert_eq!(info.uid, Some(10123));
        assert!(info.enabled);
        assert!(info.apk_paths.contains(&"/data/app/com.example".to_string()));
        assert!(info.permissions.contains(&"com.example.P".to_string()));
        assert!(info.activities.contains(&"com.example.MainActivity".to_string()));
        assert!(info.services.contains(&"com.example.Svc".to_string()));
    }

    #[test]
    fn partial_parse_safe() {
        let out = "garbage line\nversionName=1.0\n";
        // no package name -> None
        assert!(parse_dumpsys_package(out).is_none());
    }

    #[test]
    fn diff_inventory_works() {
        let mut a = PackageInventory::new("d", None);
        a.packages.push(PackageInfo::new("com.a"));
        let mut b = PackageInventory::new("d", None);
        b.packages.push(PackageInfo::new("com.b"));
        let diff = diff_inventory(&a, &b);
        assert_eq!(diff.added, vec!["com.b"]);
        assert_eq!(diff.removed, vec!["com.a"]);
    }

    #[test]
    fn build_inventory_works() {
        let inv = build_inventory("d", Some("0".into()), vec!["com.x".into()]);
        assert_eq!(inv.packages.len(), 1);
        assert_eq!(inv.packages[0].package_name, "com.x");
    }

    #[test]
    fn ping_works() {
        assert_eq!(super::ping(), "package-manager");
    }

    #[test]
    fn operation_commands() {
        let c = super::install_apk_command("dev", Some("0"), "/tmp/a.apk");
        assert!(c.contains(&"install".to_string()));
        let u = super::uninstall_command("dev", Some("0"), "com.x");
        assert!(u.contains(&"uninstall".to_string()));
        assert!(super::verify_installed("package:com.x\n", "com.x"));
        assert!(super::verify_uninstalled("package:com.y\n", "com.x"));
    }

    #[test]
    fn operation_guard() {
        let mut g = super::OperationGuard::new();
        assert!(g.try_start("op1"));
        assert!(!g.try_start("op1"));
        g.finish("op1");
        assert!(g.try_start("op1"));
    }

    #[test]
    fn batch_report() {
        let r = super::batch_operation_report(&[
            ("a".to_string(), true, "ok".to_string()),
            ("b".to_string(), false, "fail".to_string()),
        ]);
        assert_eq!(r.succeeded, 1);
        assert_eq!(r.failed, 1);
    }
}
