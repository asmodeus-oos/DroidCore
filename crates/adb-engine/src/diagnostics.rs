//! ADB diagnostics report.

use crate::integrity::IntegrityResult;
use crate::locator::{locate, AdbLocation};
use crate::version::detect;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct AdbDiagnostics {
    pub adb_path: Option<String>,
    pub adb_source: Option<String>,
    pub version: Option<String>,
    pub integrity: String,
    pub server_state: String,
}

pub fn collect() -> AdbDiagnostics {
    let loc: Option<AdbLocation> = locate();
    let (path, source) = match &loc {
        Some(l) => (
            Some(l.path.display().to_string()),
            Some(format!("{:?}", l.source)),
        ),
        None => (None, None),
    };
    let version = path
        .as_ref()
        .and_then(|p| detect(p))
        .map(|v| v.raw.trim().to_string());
    let integrity = match &loc {
        Some(l) => format!("{:?}", verify_safe(&l.path)),
        None => "no executable".to_string(),
    };
    AdbDiagnostics {
        adb_path: path,
        adb_source: source,
        version,
        integrity,
        server_state: "unknown".to_string(),
    }
}

fn verify_safe(path: &std::path::Path) -> IntegrityResult {
    crate::integrity::verify(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_does_not_panic() {
        let _ = collect();
    }
}
