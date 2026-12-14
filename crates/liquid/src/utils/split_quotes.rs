/// Splits a string on commas outside quoted values.
pub fn split_respecting_quotes(input: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut quote_char = '"';

    for ch in input.chars() {
        match ch {
            '"' | '\'' if !in_quotes => {
                in_quotes = true;
                quote_char = ch;
                current.push(ch);
            }
            ch if in_quotes && ch == quote_char => {
                in_quotes = false;
                current.push(ch);
            }
            ',' if !in_quotes => {
                let part = current.trim();
                if !part.is_empty() {
                    parts.push(part.to_string());
                }
                current.clear();
            }
            _ => {
                current.push(ch);
            }
        }
    }

    if !current.trim().is_empty() {
        parts.push(current.trim().to_string());
    }

    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_respecting_quotes() {
        let result = split_respecting_quotes("\"active\", \"true\"");
        assert_eq!(result, vec!["\"active\"", "\"true\""]);

        let result = split_respecting_quotes("active, true, \"quoted, value\"");
        assert_eq!(result, vec!["active", "true", "\"quoted, value\""]);

        let result = split_respecting_quotes("simple, values");
        assert_eq!(result, vec!["simple", "values"]);
    }

    #[test]
    fn test_split_respecting_quotes_edge_cases() {
        // Test empty string
        let result = split_respecting_quotes("");
        assert_eq!(result, Vec::<String>::new());

        // Test no commas
        let result = split_respecting_quotes("simple string");
        assert_eq!(result, vec!["simple string"]);

        // Test nested quotes
        let result = split_respecting_quotes("\"outer 'inner' outer\", next");
        assert_eq!(result, vec!["\"outer 'inner' outer\"", "next"]);

        // Test quoted commas
        let result = split_respecting_quotes("\"part1, still part1\", \"part2, still part2\"");
        assert_eq!(
            result,
            vec!["\"part1, still part1\"", "\"part2, still part2\""]
        );

        // Test single quotes
        let result = split_respecting_quotes("'single, quote', normal");
        assert_eq!(result, vec!["'single, quote'", "normal"]);

        assert_eq!(
            split_respecting_quotes(", café, , '東京, 日本', "),
            vec!["café", "'東京, 日本'"]
        );
    }
}
