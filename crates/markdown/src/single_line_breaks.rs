/// Converts line breaks to HTML `<br />` tags.
pub fn single_line_breaks_to_html(input: &str) -> String {
    input.replace('\n', "<br />")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    #[test]
    fn test_single_line_breaks_to_html() {
        let markdown = r#"This is a line.
This is another line.

This is a new paragraph."#;
        let expected_html =
            "This is a line.<br />This is another line.<br /><br />This is a new paragraph.";

        assert_eq!(single_line_breaks_to_html(markdown), expected_html);
    }

    #[test]
    fn test_single_line_breaks_edge_cases() {
        // Test empty string
        assert_eq!(single_line_breaks_to_html(""), "");

        // Test single newline
        assert_eq!(single_line_breaks_to_html("\n"), "<br />");

        // Test multiple consecutive newlines
        assert_eq!(single_line_breaks_to_html("\n\n\n"), "<br /><br /><br />");

        // Test string without newlines
        assert_eq!(
            single_line_breaks_to_html("no newlines here"),
            "no newlines here"
        );

        // Test newline at start
        assert_eq!(
            single_line_breaks_to_html("\nstart with newline"),
            "<br />start with newline"
        );

        // Test newline at end
        assert_eq!(
            single_line_breaks_to_html("end with newline\n"),
            "end with newline<br />"
        );

        // Test mixed content
        assert_eq!(
            single_line_breaks_to_html("line1\nline2\nline3"),
            "line1<br />line2<br />line3"
        );
    }

    #[test]
    fn test_single_line_breaks_large_input() {
        let input = (0..1000).fold(String::new(), |mut acc, i| {
            writeln!(&mut acc, "Line {i}").unwrap();
            acc
        });
        let result = single_line_breaks_to_html(&input);

        // Verify the result contains the expected number of <br /> tags
        let br_count = result.matches("<br />").count();
        assert_eq!(br_count, 1000);

        // Verify some sample content
        assert!(result.contains("Line 0<br />"));
        assert!(result.contains("Line 999<br />"));
    }
}
