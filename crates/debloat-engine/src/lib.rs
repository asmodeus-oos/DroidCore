//! debloat-engine: package intelligence and debloat planning.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageRisk {
    Essential,
    RecommendedKeep,
    Optional,
    Bloatware,
    Unknown,
    Advanced,
}

impl PackageRisk {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Essential => "essential",
            Self::RecommendedKeep => "recommended_keep",
            Self::Optional => "optional",
            Self::Bloatware => "bloatware",
            Self::Unknown => "unknown",
            Self::Advanced => "advanced",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Recommendation {
    Keep,
    Review,
    Remove,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub source: String,
    pub detail: String,
    pub collected_at_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub package_name: String,
    pub manufacturer: Option<String>,
    pub firmware: Option<String>,
    pub min_api: Option<i32>,
    pub max_api: Option<i32>,
    pub category: String,
    pub risk: PackageRisk,
    pub recommendation: Recommendation,
    pub evidence: Vec<Evidence>,
    pub catalog_version: String,
    pub reviewer: Option<String>,
    pub verified_at_ms: Option<i64>,
    pub provenance: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceProfile {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub firmware: Option<String>,
    pub api_level: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogMatch {
    pub entry: Option<CatalogEntry>,
    pub confidence: u8, // 0-100
    pub reasons: Vec<String>,
    pub matched: bool,
}

/// Package identity key combining package name and optional signer.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PackageKey {
    pub package_name: String,
    pub signer: Option<String>,
}

impl PackageKey {
    pub fn new(package_name: impl Into<String>, signer: Option<String>) -> Self {
        Self {
            package_name: package_name.into(),
            signer,
        }
    }
}

pub fn package_identity(package_name: &str, signer: Option<&str>) -> PackageKey {
    PackageKey::new(package_name, signer.map(|s| s.to_string()))
}

/// Match a package against catalog entries for a device profile.
pub fn match_catalog(entries: &[CatalogEntry], profile: &DeviceProfile, package_name: &str) -> CatalogMatch {
    // Find entries for this package.
    let candidates: Vec<&CatalogEntry> = entries.iter().filter(|e| e.package_name == package_name).collect();
    if candidates.is_empty() {
        return CatalogMatch {
            entry: None,
            confidence: 0,
            reasons: vec!["No catalog entry; classified as unknown. Not inferred safe.".into()],
            matched: false,
        };
    }
    // Prefer exact manufacturer/firmware/api match.
    let mut best: Option<(&CatalogEntry, u8, Vec<String>)> = None;
    for e in candidates {
        let mut confidence: u8 = 50;
        let mut reasons = Vec::new();
        // manufacturer
        if let (Some(m), Some(pm)) = (&profile.manufacturer, &e.manufacturer) {
            if m.eq_ignore_ascii_case(pm) {
                confidence = confidence.saturating_add(20);
                reasons.push("manufacturer matched".into());
            } else {
                confidence = confidence.saturating_sub(20);
                reasons.push("manufacturer mismatch".into());
            }
        } else {
            confidence = confidence.saturating_sub(10);
            reasons.push("manufacturer unknown".into());
        }
        // firmware
        if let (Some(f), Some(pf)) = (&profile.firmware, &e.firmware) {
            if f.eq_ignore_ascii_case(pf) {
                confidence = confidence.saturating_add(15);
                reasons.push("firmware matched".into());
            } else {
                confidence = confidence.saturating_sub(15);
                reasons.push("firmware mismatch".into());
            }
        } else {
            confidence = confidence.saturating_sub(5);
            reasons.push("firmware unknown".into());
        }
        // api
        if let Some(api) = profile.api_level {
            if let Some(min) = e.min_api {
                if api < min {
                    confidence = confidence.saturating_sub(25);
                    reasons.push("api below minimum".into());
                } else {
                    confidence = confidence.saturating_add(5);
                }
            }
            if let Some(max) = e.max_api {
                if api > max {
                    confidence = confidence.saturating_sub(25);
                    reasons.push("api above maximum".into());
                } else {
                    confidence = confidence.saturating_add(5);
                }
            }
        } else {
            confidence = confidence.saturating_sub(10);
            reasons.push("api level unknown".into());
        }
        if best.as_ref().map(|b| confidence > b.1).unwrap_or(true) {
            best = Some((e, confidence, reasons));
        }
    }
    let (entry, conf, reasons) = best.unwrap();
    // Lower confidence when profile matching incomplete.
    let mut confidence = conf;
    if profile.manufacturer.is_none() || profile.firmware.is_none() || profile.api_level.is_none() {
        confidence = confidence.saturating_sub(15);
    }
    CatalogMatch {
        entry: Some(entry.clone()),
        confidence,
        reasons,
        matched: true,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DebloatAction {
    pub package_name: String,
    pub risk: PackageRisk,
    pub recommendation: Recommendation,
    pub confidence: u8,
    pub reasons: Vec<String>,
    pub action: String, // keep/remove/review
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CleaningLevel {
    Conservative,
    Moderate,
    Aggressive,
}

pub fn generate_plan(
    matches: &[CatalogMatch],
    packages: &[String],
    level: CleaningLevel,
) -> Vec<DebloatAction> {
    let mut actions = Vec::new();
    for pkg in packages {
        let m = matches.iter().find(|m| m.entry.as_ref().map(|e| e.package_name == *pkg).unwrap_or(false));
        let (risk, recommendation, confidence, reasons) = if let Some(m) = m {
            let e = m.entry.as_ref().unwrap();
            (e.risk, e.recommendation, m.confidence, m.reasons.clone())
        } else {
            (PackageRisk::Unknown, Recommendation::Review, 0u8, vec!["unknown package".into()])
        };
        // Determine action based on level and risk.
        let action = match level {
            CleaningLevel::Conservative => {
                if risk == PackageRisk::Bloatware && recommendation == Recommendation::Remove {
                    "remove"
                } else {
                    "keep"
                }
            }
            CleaningLevel::Moderate => {
                if matches!(risk, PackageRisk::Bloatware | PackageRisk::Optional) && recommendation == Recommendation::Remove {
                    "remove"
                } else {
                    "keep"
                }
            }
            CleaningLevel::Aggressive => {
                if recommendation == Recommendation::Remove {
                    "remove"
                } else {
                    "keep"
                }
            }
        };
        // Unknown never auto-removed.
        let action = if risk == PackageRisk::Unknown { "review" } else { action };
        actions.push(DebloatAction {
            package_name: pkg.clone(),
            risk,
            recommendation,
            confidence,
            reasons,
            action: action.to_string(),
        });
    }
    actions
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub device_scope: Option<String>,
    pub firmware_scope: Option<String>,
    pub package_actions: Vec<(String, String)>, // package, action
}

pub fn validate_preset(preset: &Preset, profile: &DeviceProfile, installed: &[String]) -> Vec<String> {
    let mut issues = Vec::new();
    // device scope
    if let Some(scope) = &preset.device_scope {
        if let Some(m) = &profile.manufacturer {
            if !scope.eq_ignore_ascii_case(m) {
                issues.push(format!("preset scoped to {} but device is {}", scope, m));
            }
        } else {
            issues.push("device manufacturer unknown; cannot validate scope".into());
        }
    }
    // firmware scope
    if let Some(scope) = &preset.firmware_scope {
        if let Some(f) = &profile.firmware {
            if !scope.eq_ignore_ascii_case(f) {
                issues.push(format!("preset scoped to firmware {} but device is {}", scope, f));
            }
        } else {
            issues.push("firmware unknown; cannot validate scope".into());
        }
    }
    // missing/changed packages
    for (pkg, _) in &preset.package_actions {
        if !installed.iter().any(|p| p == pkg) {
            issues.push(format!("package {} not installed on current device", pkg));
        }
    }
    issues
}

pub fn rollback_instructions(actions: &[DebloatAction]) -> Vec<String> {
    actions
        .iter()
        .filter(|a| a.action == "remove")
        .map(|a| format!("Reinstall {} from APK library or system image", a.package_name))
        .collect()
}

pub fn ping() -> &'static str {
    "debloat-engine"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_not_safe() {
        let m = match_catalog(&[], &DeviceProfile { manufacturer: None, model: None, firmware: None, api_level: None }, "com.foo");
        assert!(!m.matched);
        assert_eq!(m.entry, None);
    }

    #[test]
    fn match_lowers_confidence_unknown_profile() {
        let entry = CatalogEntry {
            package_name: "com.bloat".into(),
            manufacturer: Some("Samsung".into()),
            firmware: Some("X".into()),
            min_api: Some(24),
            max_api: None,
            category: "bloat".into(),
            risk: PackageRisk::Bloatware,
            recommendation: Recommendation::Remove,
            evidence: vec![],
            catalog_version: "1".into(),
            reviewer: None,
            verified_at_ms: None,
            provenance: None,
        };
        let m = match_catalog(&[entry], &DeviceProfile { manufacturer: None, model: None, firmware: None, api_level: None }, "com.bloat");
        assert!(m.confidence < 50);
    }

    #[test]
    fn generate_plan_unknown_review() {
        let actions = generate_plan(&[], &["com.unknown".into()], CleaningLevel::Aggressive);
        assert_eq!(actions[0].action, "review");
    }

    #[test]
    fn validate_preset_missing_package() {
        let p = Preset {
            id: "1".into(),
            name: "p".into(),
            description: None,
            device_scope: None,
            firmware_scope: None,
            package_actions: vec![("com.missing".into(), "remove".into())],
        };
        let issues = validate_preset(&p, &DeviceProfile { manufacturer: None, model: None, firmware: None, api_level: None }, &[]);
        assert!(!issues.is_empty());
    }

    #[test]
    fn ping_works() {
        assert_eq!(super::ping(), "debloat-engine");
    }
}
