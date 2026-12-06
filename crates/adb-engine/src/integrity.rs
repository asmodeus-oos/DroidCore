//! Verify ADB executable integrity via SHA-256.

use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

/// Pinned ADB platform-tools version.
pub const PINNED_VERSION: &str = "35.0.2";

/// Expected SHA-256 for the pinned ADB binary. Populated per platform.
/// Placeholder until real checksums are recorded.
pub const EXPECTED_SHA256: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntegrityResult {
    Verified,
    Mismatch { expected: String, actual: String },
    Unpinned,
}

pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let bytes = fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(format!("{:x}", hasher.finalize()))
}

pub fn verify(path: &Path) -> IntegrityResult {
    if EXPECTED_SHA256.starts_with('0') && EXPECTED_SHA256.chars().all(|c| c == '0') {
        return IntegrityResult::Unpinned;
    }
    match sha256_file(path) {
        Ok(actual) => {
            if actual == EXPECTED_SHA256 {
                IntegrityResult::Verified
            } else {
                IntegrityResult::Mismatch {
                    expected: EXPECTED_SHA256.to_string(),
                    actual,
                }
            }
        }
        Err(_) => IntegrityResult::Mismatch {
            expected: EXPECTED_SHA256.to_string(),
            actual: String::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn sha256_computes() {
        let dir = std::env::temp_dir();
        let path = dir.join("adb-test-hash.bin");
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(b"hello").unwrap();
        let h = sha256_file(&path).unwrap();
        assert_eq!(
            h,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        let _ = std::fs::remove_file(&path);
    }
}
