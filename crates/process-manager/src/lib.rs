//! process-manager: process inspection and telemetry.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: i32,
    pub uid: Option<i32>,
    pub package_name: Option<String>,
    pub memory_kb: Option<u64>,
    pub state: Option<String>,
    pub command: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Telemetry {
    pub battery_level: Option<u8>,
    pub charging: Option<bool>,
    pub battery_temp_c: Option<f32>,
    pub battery_health: Option<String>,
    pub memory_total_kb: Option<u64>,
    pub memory_available_kb: Option<u64>,
    pub storage_total_bytes: Option<u64>,
    pub storage_used_bytes: Option<u64>,
    pub cpu_info: Option<String>,
    pub network_state: Option<String>,
    pub collected_at_ms: i64,
}

pub fn parse_ps_output(output: &str) -> Vec<ProcessInfo> {
    let mut out = Vec::new();
    for line in output.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("USER") || t.starts_with("PID") {
            continue;
        }
        // ps output varies; try split by whitespace
        let parts: Vec<&str> = t.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }
        // Heuristic: first numeric token is PID
        let mut pid_idx = None;
        for (i, p) in parts.iter().enumerate() {
            if p.parse::<i32>().is_ok() {
                pid_idx = Some(i);
                break;
            }
        }
        let pid_idx = match pid_idx {
            Some(i) => i,
            None => continue,
        };
        let pid: i32 = parts[pid_idx].parse().unwrap();
        // uid may precede pid
        let uid = if pid_idx > 0 {
            parts[pid_idx - 1].parse::<i32>().ok()
        } else {
            None
        };
        // memory: look for number followed by 'K' or just a number token containing 'm'? Use last numeric before command? 
        let command = parts[parts.len() - 1].to_string();
        // package association: if command contains a dot, treat as package-like
        let package_name = if command.contains('.') && !command.starts_with('/') {
            Some(command.clone())
        } else {
            None
        };
        out.push(ProcessInfo {
            pid,
            uid,
            package_name,
            memory_kb: None,
            state: None,
            command,
        });
    }
    out
}

pub fn parse_meminfo(output: &str) -> (Option<u64>, Option<u64>) {
    let mut total = None;
    let mut avail = None;
    for line in output.lines() {
        let t = line.trim();
        if t.starts_with("MemTotal:") {
            total = parse_kb(t);
        } else if t.starts_with("MemAvailable:") {
            avail = parse_kb(t);
        }
    }
    (total, avail)
}

fn parse_kb(line: &str) -> Option<u64> {
    line.split_whitespace().nth(1)?.parse().ok()
}

pub fn parse_df(output: &str) -> (Option<u64>, Option<u64>) {
    // "Filesystem Size Used Avail Use% Mounted"
    for line in output.lines().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            // assume /data line; take first
            let size = parts[1].parse::<u64>().ok();
            let used = parts[2].parse::<u64>().ok();
            return (size, used);
        }
    }
    (None, None)
}

pub fn parse_battery(output: &str) -> (Option<u8>, Option<bool>, Option<f32>, Option<String>) {
    let mut level = None;
    let mut charging = None;
    let mut temp = None;
    let mut health = None;
    for line in output.lines() {
        let t = line.trim();
        if t.starts_with("level:") {
            level = t.split(':').nth(1).and_then(|v| v.trim().parse().ok());
        } else if t.starts_with("status:") {
            let v = t.split(':').nth(1).unwrap_or("").trim().to_lowercase();
            charging = Some(v.contains("charging"));
        } else if t.starts_with("temperature:") {
            if let Some(v) = t.split(':').nth(1) {
                if let Ok(n) = v.trim().parse::<i32>() {
                    temp = Some(n as f32 / 10.0);
                }
            }
        } else if t.starts_with("health:") {
            health = t.split(':').nth(1).map(|v| v.trim().to_string());
        }
    }
    (level, charging, temp, health)
}

pub fn is_system_process(proc: &ProcessInfo) -> bool {
    proc.uid.map(|u| u < 1000).unwrap_or(false)
}

pub fn filter_by_package(procs: &[ProcessInfo], package: &str) -> Vec<ProcessInfo> {
    procs.iter().filter(|p| p.package_name.as_deref() == Some(package) || p.command.contains(package)).cloned().collect()
}

pub fn sort_by_memory(procs: &mut [ProcessInfo]) {
    procs.sort_by_key(|p| std::cmp::Reverse(p.memory_kb.unwrap_or(0)));
}

pub fn force_stop_allowed(proc: &ProcessInfo) -> bool {
    // only app processes (uid >= 10000) allowed
    proc.uid.map(|u| u >= 10000).unwrap_or(false)
}

pub fn ping() -> &'static str {
    "process-manager"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ps_works() {
        let out = "USER PID PPID VSIZE RSS WCHAN PC NAME\nroot 1 0 123 45 0 0 init\nu0_a123 1234 1 100 50 0 0 com.example.app\n";
        let procs = parse_ps_output(out);
        assert_eq!(procs.len(), 2);
        assert!(procs.iter().any(|p| p.pid == 1234));
    }

    #[test]
    fn parse_meminfo_works() {
        let out = "MemTotal: 8000000 kB\nMemAvailable: 4000000 kB\n";
        let (t, a) = parse_meminfo(out);
        assert_eq!(t, Some(8000000));
        assert_eq!(a, Some(4000000));
    }

    #[test]
    fn parse_battery_works() {
        let out = "level: 80\nstatus: Charging\nhealth: Good\ntemperature: 300\n";
        let (l, c, t, h) = parse_battery(out);
        assert_eq!(l, Some(80));
        assert_eq!(c, Some(true));
        assert_eq!(t, Some(30.0));
        assert_eq!(h.as_deref(), Some("Good"));
    }

    #[test]
    fn force_stop_guard() {
        let p = ProcessInfo { pid: 1, uid: Some(0), package_name: None, memory_kb: None, state: None, command: "init".into() };
        assert!(!force_stop_allowed(&p));
        let p2 = ProcessInfo { pid: 2, uid: Some(10001), package_name: Some("com.x".into()), memory_kb: None, state: None, command: "com.x".into() };
        assert!(force_stop_allowed(&p2));
    }

    #[test]
    fn ping_works() {
        assert_eq!(super::ping(), "process-manager");
    }
}
