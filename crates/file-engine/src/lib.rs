//! file-engine: file operations and transfers over ADB.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransferStatus {
    Queued,
    Running,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: Option<u64>,
    pub modified_ms: Option<i64>,
    pub restricted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferJob {
    pub id: String,
    pub source: String,
    pub destination: String,
    pub direction: String, // push/pull
    pub status: TransferStatus,
    pub bytes_total: Option<u64>,
    pub bytes_done: u64,
    pub checksum: Option<String>,
    pub error: Option<String>,
    pub retries: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageRoot {
    pub name: String,
    pub path: String,
    pub accessible: bool,
    pub restricted: bool,
}

pub fn accessible_roots() -> Vec<StorageRoot> {
    vec![
        StorageRoot { name: "Internal storage".into(), path: "/sdcard".into(), accessible: true, restricted: false },
        StorageRoot { name: "Android data".into(), path: "/sdcard/Android/data".into(), accessible: true, restricted: true },
        StorageRoot { name: "System".into(), path: "/system".into(), accessible: false, restricted: true },
    ]
}

pub fn parse_ls_output(output: &str) -> Vec<FileEntry> {
    let mut out = Vec::new();
    for line in output.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        // ls -l style: "drwxr-xr-x ... name" or simple names
        let is_dir = t.starts_with('d');
        let parts: Vec<&str> = t.split_whitespace().collect();
        let name = parts.last().map_or("", |v| *v).to_string();
        if name.is_empty() || name == "." || name == ".." {
            continue;
        }
        let size = parts.iter().find_map(|p| p.parse::<u64>().ok());
        out.push(FileEntry {
            name,
            path: String::new(),
            is_dir,
            size,
            modified_ms: None,
            restricted: false,
        });
    }
    out
}

pub fn sha256_bytes(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(data);
    format!("{:x}", h.finalize())
}

pub fn conflict_resolution(source: &str, dest_exists: bool) -> &'static str {
    if dest_exists {
        "prompt"
    } else {
        "overwrite"
    }
}

pub fn push_command(device_id: &str, local: &str, remote: &str) -> Vec<String> {
    vec!["-s".into(), device_id.into(), "push".into(), local.into(), remote.into()]
}

pub fn pull_command(device_id: &str, remote: &str, local: &str) -> Vec<String> {
    vec!["-s".into(), device_id.into(), "pull".into(), remote.into(), local.into()]
}

pub fn mkdir_command(device_id: &str, path: &str) -> Vec<String> {
    vec!["-s".into(), device_id.into(), "shell".into(), "mkdir".into(), "-p".into(), path.into()]
}

pub fn rm_command(device_id: &str, path: &str, recursive: bool) -> Vec<String> {
    let mut args = vec!["-s".into(), device_id.into(), "shell".into(), "rm".into()];
    if recursive {
        args.push("-r".into());
    }
    args.push(path.into());
    args
}

pub fn mv_command(device_id: &str, src: &str, dst: &str) -> Vec<String> {
    vec!["-s".into(), device_id.into(), "shell".into(), "mv".into(), src.into(), dst.into()]
}

pub fn cp_command(device_id: &str, src: &str, dst: &str) -> Vec<String> {
    vec!["-s".into(), device_id.into(), "shell".into(), "cp".into(), src.into(), dst.into()]
}

pub fn stat_command(device_id: &str, path: &str) -> Vec<String> {
    vec!["-s".into(), device_id.into(), "shell".into(), "stat".into(), path.into()]
}

pub fn cancel_transfer(job: &mut TransferJob) {
    if matches!(job.status, TransferStatus::Queued | TransferStatus::Running | TransferStatus::Paused) {
        job.status = TransferStatus::Cancelled;
    }
}

pub fn retry_transfer(job: &mut TransferJob) {
    if matches!(job.status, TransferStatus::Failed | TransferStatus::Cancelled) {
        job.status = TransferStatus::Queued;
        job.error = None;
    }
}

pub fn verify_checksum(actual: &str, expected: &str) -> bool {
    actual.eq_ignore_ascii_case(expected)
}

pub fn ping() -> &'static str {
    "file-engine"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ls() {
        let out = "drwxr-xr-x 3 root root 4096 Jan 1 00:00 Documents\n-rw-r--r-- 1 root root 123 Jan 1 00:00 file.txt\n";
        let entries = parse_ls_output(out);
        assert_eq!(entries.len(), 2);
        assert!(entries[0].is_dir);
    }

    #[test]
    fn checksum() {
        let data = b"hello";
        let h = sha256_bytes(data);
        assert!(verify_checksum(&h, &h));
    }

    #[test]
    fn transfer_cancel_retry() {
        let mut job = TransferJob {
            id: "1".into(),
            source: "a".into(),
            destination: "b".into(),
            direction: "push".into(),
            status: TransferStatus::Running,
            bytes_total: None,
            bytes_done: 0,
            checksum: None,
            error: None,
            retries: 0,
        };
        cancel_transfer(&mut job);
        assert_eq!(job.status, TransferStatus::Cancelled);
        retry_transfer(&mut job);
        assert_eq!(job.status, TransferStatus::Queued);
    }

    #[test]
    fn roots() {
        let r = accessible_roots();
        assert!(!r.is_empty());
    }

    #[test]
    fn ping_works() {
        assert_eq!(super::ping(), "file-engine");
    }
}
