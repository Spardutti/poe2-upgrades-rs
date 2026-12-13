use std::fmt;

/// The pathofexile.com POESESSID cookie; Debug never prints it.
#[derive(Clone)]
pub struct Session(String);

impl Session {
    pub fn new(value: &str) -> Option<Self> {
        let is_hex = value.len() == 32 && value.bytes().all(|b| b.is_ascii_hexdigit());
        is_hex.then(|| Self(value.to_owned()))
    }

    pub(crate) fn cookie_header(&self) -> String {
        format!("POESESSID={}", self.0)
    }
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Session(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALUE: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn new_accepts_32_hex_chars_0123456789abcdef0123456789abcdef() {
        assert!(Session::new(VALUE).is_some());
    }

    #[test]
    fn new_rejects_abc_as_none() {
        assert!(Session::new("abc").is_none());
    }

    #[test]
    fn new_rejects_32_chars_with_a_non_hex_z() {
        assert!(Session::new("z7ee86df7ce3ae5db9ab4520f1a20fef").is_none());
    }

    #[test]
    fn debug_of_a_session_prints_session_dots_only() {
        let session = Session::new(VALUE).unwrap();

        assert_eq!(format!("{session:?}"), "Session(..)");
    }

    #[test]
    fn cookie_header_is_poesessid_equals_value() {
        let session = Session::new(VALUE).unwrap();

        assert_eq!(
            session.cookie_header(),
            "POESESSID=0123456789abcdef0123456789abcdef"
        );
    }
}
