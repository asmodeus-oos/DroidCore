//! Detect ADB version.

use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdbVersion {
    pub raw: String,
    pub major: Option<u32>,
    pub minor: Option<u32>,
}

pub fn detect(path: &str) -> Option<AdbVersion> {
    let output = Command::new(path).arg("version").output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let raw = if stdout.trim().is_empty() {
        stderr.to_string()
    } else {
        stdout.to_string()
    };
    // Parse "Android Debug Bridge version 1.0.41" style.
    let (major, minor) = parse_version(&raw);
    Some(AdbVersion { raw, major, minor })
}

fn parse_version(raw: &str) -> (Option<u32>, Option<u32>) {
    // Look for "version X.Y" pattern.
    for token in raw.split_whitespace() {
        if let Some(rest) = token.strip_prefix("version") {
            let _ = rest;
        }
    }
    // Simple: find a token containing a dot with digits.
    for token in raw.split_whitespace() {
        if token.contains('.') {
            let parts: Vec<&str> = token.split('.').collect();
            if parts.len() >= 2 {
                let maj = parts[0]
                    .trim_matches(|c: char| !c.is_ascii_digit())
                    .parse()
                    .ok();
                let min = parts[1]
                    .trim_matches(|c: char| !c.is_ascii_digit())
                    .parse()
                    .ok();
                return (maj, min);
            }
        }
    }
    (None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_version_extracts() {
        let (maj, min) = parse_version("Android Debug Bridge version 1.0.41");
        assert_eq!(maj, Some(1));
        assert_eq!(min, Some(0));
    }
}
