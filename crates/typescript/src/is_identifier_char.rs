pub fn is_identifier_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'$')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_ascii_identifier_bytes() {
        for b in u8::MIN..=u8::MAX {
            let expected = matches!(b, b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z' | b'_' | b'$');
            assert_eq!(is_identifier_byte(b), expected, "mismatch for byte {b}");
        }
    }
}
