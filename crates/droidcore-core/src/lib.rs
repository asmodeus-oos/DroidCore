//! droidcore-core
pub fn ping() -> &'static str {
    "droidcore-core"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_returns_crate_name() {
        assert_eq!(ping(), "droidcore-core");
    }
}
