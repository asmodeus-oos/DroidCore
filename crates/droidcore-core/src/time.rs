//! Timestamp and time-zone conventions.

/// Timestamps are stored as milliseconds since the Unix epoch in UTC.
pub type TimestampMs = i64;

/// IANA time-zone name (e.g. "America/New_York"), or "UTC" when unknown.
pub type TimeZoneName = String;

/// Helper to construct a UTC timestamp from milliseconds.
pub fn utc_now_ms() -> TimestampMs {
    // Use std only; callers may replace with a monotonic/precise source.
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamp_is_non_negative() {
        assert!(utc_now_ms() >= 0);
    }
}
