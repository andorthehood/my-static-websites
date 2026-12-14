/// Removes single and double quote characters at the ends of the string.
pub fn trim_quotes(s: &str) -> &str {
    s.trim_matches(['"', '\''])
}
