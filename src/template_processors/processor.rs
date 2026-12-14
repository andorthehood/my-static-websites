use crate::error::Result;
use crate::types::{ContentItem, TemplateIncludes, Variables};
use pipeline::transform_page;

/// Renders Liquid tags with optional content metadata and Markdown conversion.
pub fn process_template_tags(
    input: &str,
    variables: &Variables,
    includes: Option<&TemplateIncludes>,
    content_item: Option<&ContentItem>,
) -> Result<String> {
    let Some(content_item) = content_item else {
        return Ok(liquid::render(input, variables, includes)?);
    };

    let mut variables = variables.clone();
    variables.extend(content_item.clone());
    let is_markdown = content_item
        .get("file_type")
        .is_none_or(|file_type| file_type == "md");

    Ok(liquid::render_with_transform(
        input,
        variables,
        includes,
        |content| {
            if is_markdown {
                transform_page("md", &content).into_owned()
            } else {
                content
            }
        },
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_process_template_tags_simple() {
        let mut variables = HashMap::new();
        variables.insert("name".to_string(), "World".to_string());
        variables.insert("show_greeting".to_string(), "true".to_string());

        let input = "{% if show_greeting %}Hello {{name}}!{% endif %}";
        let result = process_template_tags(input, &variables, None, None)
            .expect("Processing template tags failed");
        assert_eq!(result, "Hello World!");
    }

    #[test]
    fn test_process_template_tags_with_renders() {
        let mut includes = HashMap::new();
        includes.insert("test".to_string(), "Hello {{ name }}!".to_string()); // Normalized key

        let mut variables = HashMap::new();
        variables.insert("name".to_string(), "World".to_string());

        let input = "{% render test.liquid name:\"World\" %}";
        let result = process_template_tags(input, &variables, Some(&includes), None).unwrap();
        assert_eq!(result, "Hello World!");
    }

    #[test]
    fn test_process_template_tags_with_markdown() {
        let includes = HashMap::new();
        let mut content_item = HashMap::new();
        content_item.insert("file_type".to_string(), "md".to_string());
        let variables = HashMap::new();

        let content = "# Test Heading\n\nThis is a paragraph.";
        let result =
            process_template_tags(content, &variables, Some(&includes), Some(&content_item))
                .unwrap();
        // The markdown processor strips line breaks between non-list lines
        assert_eq!(result, "# Test HeadingThis is a paragraph.");
    }

    #[test]
    fn test_process_template_tags_with_content_variables() {
        let mut variables = HashMap::new();
        variables.insert("name".to_string(), "World".to_string());

        let mut content_item = HashMap::new();
        content_item.insert("file_type".to_string(), "html".to_string());
        content_item.insert("greeting".to_string(), "Hello".to_string());

        let input = "{{greeting}} {{name}}!";
        let result = process_template_tags(input, &variables, None, Some(&content_item))
            .expect("Processing template tags failed");
        assert_eq!(result, "Hello World!");
    }

    #[test]
    fn test_process_template_tags_forloop_index_plus_filter() {
        let mut variables = HashMap::new();
        variables.insert("lines.0".to_string(), "alpha".to_string());
        variables.insert("lines.1".to_string(), "beta".to_string());

        let input =
            "{% for line in lines %}{{ forloop.index | plus: 20 }} {{ line }}\n{% endfor %}";
        let result = process_template_tags(input, &variables, None, None)
            .expect("Processing forloop plus filter failed");

        assert_eq!(result, "21 alpha\n22 beta\n");
    }

    #[test]
    fn test_process_template_tags_trims_loop_opening_newline() {
        let mut variables = HashMap::new();
        variables.insert("lines.0".to_string(), "alpha".to_string());
        variables.insert("lines.1".to_string(), "beta".to_string());

        let input =
            "{% for line in lines -%}\n{{ forloop.index | plus: 20 }} {{ line }}\n{% endfor %}";
        let result = process_template_tags(input, &variables, None, None)
            .expect("Processing trimmed loop failed");

        assert_eq!(result, "21 alpha\n22 beta\n");
    }

    #[test]
    fn test_process_template_tags_trims_variable_whitespace() {
        let mut variables = HashMap::new();
        variables.insert("name".to_string(), "World".to_string());

        let input = "Hello {{- name -}}\n!";
        let result = process_template_tags(input, &variables, None, None)
            .expect("Processing trimmed variable failed");

        assert_eq!(result, "HelloWorld!");
    }

    #[test]
    fn test_process_template_tags_assign_modulo_in_loop() {
        let mut variables = HashMap::new();
        variables.insert("items.0.name".to_string(), "A".to_string());
        variables.insert("items.1.name".to_string(), "B".to_string());
        variables.insert("items.2.name".to_string(), "C".to_string());

        let input = "{% for item in items %}{% assign row_mod = forloop.index | modulo: 2 %}<div class=\"row {% if row_mod == 0 %}row--reverse{% endif %}\">{{ item.name }}</div>{% endfor %}";
        let result = process_template_tags(input, &variables, None, None)
            .expect("Processing assign modulo in loop failed");

        assert_eq!(
            result,
            "<div class=\"row \">A</div><div class=\"row row--reverse\">B</div><div class=\"row \">C</div>"
        );
    }
}
