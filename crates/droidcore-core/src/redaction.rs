//! Redaction rules for identifiers and logs.

/// Redact all but the last `keep` characters of a secret-like value.
pub fn redact_secret(value: &str, keep: usize) -> String {
    if value.len() <= keep {
        return "*".repeat(value.len());
    }
    let prefix_len = value.len().saturating_sub(keep);
    format!("{}{}", "*".repeat(prefix_len), &value[prefix_len..])
}

/// Redact a device serial, keeping the last 4 characters.
pub fn redact_serial(serial: &str) -> String {
    redact_secret(serial, 4)
}

/// Redact an email, keeping the domain.
pub fn redact_email(email: &str) -> String {
    match email.split_once('@') {
        Some((_, domain)) => format!("***@{}", domain),
        None => redact_secret(email, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_secret_keeps_suffix() {
        assert_eq!(redact_secret("abcdef", 2), "****ef");
    }

    #[test]
    fn redact_email_keeps_domain() {
        assert_eq!(redact_email("user@example.com"), "***@example.com");
    }
}
