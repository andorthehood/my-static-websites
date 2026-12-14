pub fn find_equal_index(haystack: &[u8]) -> Option<usize> {
    haystack.iter().position(|&b| b == b'=')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_equal_position() {
        let s = b"a=b";
        assert_eq!(find_equal_index(s), Some(1));
    }

    #[test]
    fn returns_none_when_not_found() {
        let s = b"abc";
        assert_eq!(find_equal_index(s), None);
    }

    #[test]
    fn handles_empty() {
        let s = b"";
        assert_eq!(find_equal_index(s), None);
    }

    #[test]
    fn finds_first_of_many() {
        let s = b"a==b";
        assert_eq!(find_equal_index(s), Some(1));
    }
}
