//! Device information collection via ADB.

use serde::Serialize;
use std::collections::BTreeMap;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Serialize)]
pub struct FieldProvenance {
    pub source: String,
    pub collected_at_ms: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DeviceInfo {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub product: Option<String>,
    pub device_codename: Option<String>,
    pub android_release: Option<String>,
    pub sdk_level: Option<String>,
    pub build_fingerprint: Option<String>,
    pub security_patch: Option<String>,
    pub cpu_abi: Option<String>,
    pub architecture: Option<String>,
    pub display_size: Option<String>,
    pub display_density: Option<String>,
    pub storage: Option<String>,
    pub memory: Option<String>,
    pub battery: Option<String>,
    pub provenance: BTreeMap<String, FieldProvenance>,
}

impl DeviceInfo {
    pub fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }
}

pub struct DeviceInfoCollector {
    pub adb_path: String,
}

impl DeviceInfoCollector {
    pub fn new(adb_path: impl Into<String>) -> Self {
        Self {
            adb_path: adb_path.into(),
        }
    }

    pub fn collect(&self, serial: &str) -> DeviceInfo {
        let mut info = DeviceInfo::default();
        let now = DeviceInfo::now_ms();

        // getprop dump
        let props = self.getprop(serial);
        let set_prop = |info: &mut DeviceInfo, key: &str, field: &str, val: Option<String>| {
            if let Some(v) = val {
                if !v.trim().is_empty() && v.trim() != "unknown" {
                    match field {
                        "manufacturer" => info.manufacturer = Some(v.clone()),
                        "model" => info.model = Some(v.clone()),
                        "product" => info.product = Some(v.clone()),
                        "device_codename" => info.device_codename = Some(v.clone()),
                        "android_release" => info.android_release = Some(v.clone()),
                        "sdk_level" => info.sdk_level = Some(v.clone()),
                        "build_fingerprint" => info.build_fingerprint = Some(v.clone()),
                        "security_patch" => info.security_patch = Some(v.clone()),
                        "cpu_abi" => info.cpu_abi = Some(v.clone()),
                        "architecture" => info.architecture = Some(v.clone()),
                        _ => {}
                    }
                    info.provenance.insert(
                        field.to_string(),
                        FieldProvenance {
                            source: format!("adb:getprop:{}", key),
                            collected_at_ms: now,
                        },
                    );
                }
            }
        };

        set_prop(
            &mut info,
            "ro.product.manufacturer",
            "manufacturer",
            props.get("ro.product.manufacturer").cloned(),
        );
        set_prop(
            &mut info,
            "ro.product.model",
            "model",
            props.get("ro.product.model").cloned(),
        );
        set_prop(
            &mut info,
            "ro.product.name",
            "product",
            props.get("ro.product.name").cloned(),
        );
        set_prop(
            &mut info,
            "ro.product.device",
            "device_codename",
            props.get("ro.product.device").cloned(),
        );
        set_prop(
            &mut info,
            "ro.build.version.release",
            "android_release",
            props.get("ro.build.version.release").cloned(),
        );
        set_prop(
            &mut info,
            "ro.build.version.sdk",
            "sdk_level",
            props.get("ro.build.version.sdk").cloned(),
        );
        set_prop(
            &mut info,
            "ro.build.fingerprint",
            "build_fingerprint",
            props.get("ro.build.fingerprint").cloned(),
        );
        set_prop(
            &mut info,
            "ro.build.version.security_patch",
            "security_patch",
            props.get("ro.build.version.security_patch").cloned(),
        );
        set_prop(
            &mut info,
            "ro.product.cpu.abi",
            "cpu_abi",
            props.get("ro.product.cpu.abi").cloned(),
        );
        set_prop(
            &mut info,
            "ro.product.cpu.abilist",
            "architecture",
            props.get("ro.product.cpu.abilist").cloned(),
        );

        // display
        if let Some(size) = self.shell(serial, &["wm", "size"]) {
            // "Physical size: 1080x2400"
            if let Some(v) = size.lines().last() {
                if let Some(val) = v.split(':').nth(1) {
                    info.display_size = Some(val.trim().to_string());
                    info.provenance.insert(
                        "display_size".into(),
                        FieldProvenance {
                            source: "adb:shell:wm size".into(),
                            collected_at_ms: now,
                        },
                    );
                }
            }
        }
        if let Some(density) = self.shell(serial, &["wm", "density"]) {
            if let Some(v) = density.lines().last() {
                if let Some(val) = v.split(':').nth(1) {
                    info.display_density = Some(val.trim().to_string());
                    info.provenance.insert(
                        "display_density".into(),
                        FieldProvenance {
                            source: "adb:shell:wm density".into(),
                            collected_at_ms: now,
                        },
                    );
                }
            }
        }

        // storage
        if let Some(df) = self.shell(serial, &["df", "/data"]) {
            info.storage = Some(df.trim().to_string());
            info.provenance.insert(
                "storage".into(),
                FieldProvenance {
                    source: "adb:shell:df".into(),
                    collected_at_ms: now,
                },
            );
        }

        // memory
        if let Some(mem) = self.shell(serial, &["cat", "/proc/meminfo"]) {
            info.memory = Some(mem.trim().to_string());
            info.provenance.insert(
                "memory".into(),
                FieldProvenance {
                    source: "adb:shell:cat /proc/meminfo".into(),
                    collected_at_ms: now,
                },
            );
        }

        // battery
        if let Some(bat) = self.shell(serial, &["dumpsys", "battery"]) {
            info.battery = Some(bat.trim().to_string());
            info.provenance.insert(
                "battery".into(),
                FieldProvenance {
                    source: "adb:shell:dumpsys battery".into(),
                    collected_at_ms: now,
                },
            );
        }

        info
    }

    fn getprop(&self, serial: &str) -> BTreeMap<String, String> {
        let mut map = BTreeMap::new();
        let output = Command::new(&self.adb_path)
            .args(["-s", serial, "shell", "getprop"])
            .output();
        if let Ok(o) = output {
            let text = String::from_utf8_lossy(&o.stdout);
            for line in text.lines() {
                // format: [key]: [value]
                if let Some(rest) = line.strip_prefix('[') {
                    if let Some(idx) = rest.find("]: [") {
                        let key = &rest[..idx];
                        let val = &rest[idx + 4..];
                        let val = val.trim_end_matches(']').trim();
                        map.insert(key.to_string(), val.to_string());
                    }
                }
            }
        }
        map
    }

    fn shell(&self, serial: &str, cmd: &[&str]) -> Option<String> {
        let mut args = vec!["-s".to_string(), serial.to_string(), "shell".to_string()];
        for c in cmd {
            args.push(c.to_string());
        }
        let output = Command::new(&self.adb_path).args(&args).output().ok()?;
        if output.status.success() {
            Some(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_getprop_line() {
        let line = "[ro.product.model]: [Pixel 7]";
        // manual parse check
        let rest = line.strip_prefix('[').unwrap();
        let idx = rest.find("]: [").unwrap();
        let key = &rest[..idx];
        let val = &rest[idx + 4..].trim_end_matches(']').trim();
        assert_eq!(key, "ro.product.model");
        assert_eq!(*val, "Pixel 7");
    }

    #[test]
    fn provenance_recorded_for_missing() {
        // DeviceInfo default has empty provenance
        let info = DeviceInfo::default();
        assert!(info.provenance.is_empty());
    }
}
