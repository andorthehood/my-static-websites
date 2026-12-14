pub fn find_byte_index(haystack: &[u8], needle: u8) -> Option<usize> {
    haystack.iter().position(|&b| b == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_colon_position() {
        let s = b"abc:def";
        assert_eq!(find_byte_index(s, b':'), Some(3));
    }

    #[test]
    fn returns_none_when_not_found() {
        let s = b"abcdef";
        assert_eq!(find_byte_index(s, b':'), None);
    }

    #[test]
    fn handles_empty() {
        let s = b"";
        assert_eq!(find_byte_index(s, b':'), None);
    }

    #[test]
    fn finds_first_of_many() {
        let s = b"a:b:c";
        assert_eq!(find_byte_index(s, b':'), Some(1));
    }
}
