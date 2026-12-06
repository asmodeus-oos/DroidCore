//! Locate the managed ADB executable.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdbSource {
    Managed,
    SystemPath,
    Configured,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdbLocation {
    pub path: PathBuf,
    pub source: AdbSource,
}

/// Candidate locations to search for the ADB executable.
pub fn candidate_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    // Configured/managed location (example).
    if let Some(home) = std::env::var_os("DROIDCORE_ADB_HOME") {
        out.push(PathBuf::from(home).join("adb"));
    }
    // System PATH lookup.
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in path_var.split(':') {
            out.push(Path::new(dir).join("adb"));
        }
    }
    // Common macOS locations.
    out.push(PathBuf::from("/opt/homebrew/bin/adb"));
    out.push(PathBuf::from("/usr/local/bin/adb"));
    out.push(PathBuf::from("/Users/Shared/adb/adb"));
    out
}

/// Find the first existing ADB executable.
pub fn locate() -> Option<AdbLocation> {
    for (idx, path) in candidate_paths().into_iter().enumerate() {
        if path.is_file() && is_executable(&path) {
            let source = if idx == 0 && std::env::var_os("DROIDCORE_ADB_HOME").is_some() {
                AdbSource::Managed
            } else {
                AdbSource::SystemPath
            };
            return Some(AdbLocation { path, source });
        }
    }
    None
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_paths_non_empty() {
        assert!(!candidate_paths().is_empty());
    }
}
