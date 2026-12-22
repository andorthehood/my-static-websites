use crate::cache::BuildCache;
use crate::config::SiteConfig;
use crate::error::Result;
use crate::layout::{build_layout_path, insert_body_into_layout, load_layout};

use crate::template_processors::process_template_tags_cached;
use crate::types::{TemplateIncludes, Variables};
use crate::write::{write_html_to_file, write_json_to_file};
use pipeline::transform_page;
use std::path::Path;

fn pathname_from_output(file_name: &str, site_name: &str, config: &SiteConfig) -> String {
    let site_output_directory = Path::new(&config.output_dir).join(site_name);
    let file_path = Path::new(file_name);
    let relative_path = file_path
        .strip_prefix(&site_output_directory)
        .unwrap_or(file_path);
    let mut pathname = relative_path
        .components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");

    if let Some(without_extension) = pathname.strip_suffix(".html") {
        pathname = without_extension.to_string();
    }

    if pathname == "index" {
        String::new()
    } else if let Some(without_index) = pathname.strip_suffix("/index") {
        without_index.to_string()
    } else {
        pathname
    }
}

/// Processes a page through the template pipeline:
/// 1. Converts markdown to HTML (if content is markdown)
/// 2. Inserts into secondary layout (if specified)
/// 3. Inserts into main layout (can be overridden via `main_layout` in front matter)
/// 4. Processes all template tags (liquid renders + conditionals + variables)
/// 5. Writes to file
pub fn render_page(
    body: &str,
    directory: &str,
    slug: &str,
    layout: &str,
    includes: &TemplateIncludes,
    variables: &Variables,
    config: &SiteConfig,
) -> Result<()> {
    // Determine output extension from source file name:
    // - If original source file is like name.<ext>.liquid -> use <ext> for output
    // - If original source file is like name..liquid (double dot) -> no extension
    // - Otherwise, default to .html
    let name_without_template_suffix = variables.get("source_file_name").and_then(|name| {
        name.strip_suffix(".liquid")
            .or_else(|| name.strip_suffix(".html"))
    });

    let file_name = match name_without_template_suffix.and_then(|n| n.rsplit_once('.')) {
        Some((_, "")) => format!("{directory}{slug}"), // double-dot: no extension
        Some((_, ext)) => format!("{directory}{slug}.{ext}"), // explicit extension
        None => format!("{directory}{slug}.html"),     // default to html
    };

    let mut page_variables = variables.clone();
    if let Some(site_name) = page_variables.get("site_name") {
        let pathname = pathname_from_output(&file_name, site_name, config);
        page_variables.insert("pathname".to_string(), pathname);
    }
    let variables = &page_variables;
    let cache = variables
        .get("site_name")
        .map(|site_name| BuildCache::new(&config.output_dir, site_name));
    let render = |phase: &str, input: &str, includes: Option<&TemplateIncludes>| match &cache {
        Some(cache) => {
            process_template_tags_cached(cache, (&file_name, phase), input, variables, includes)
        }
        None => Ok(liquid::render(input, variables, includes)?),
    };

    // Check if the content is markdown or HTML or liquid template
    let is_markdown = variables.get("file_type").is_none_or(|ft| ft == "md");
    let is_liquid = variables.get("file_type").is_some_and(|ft| ft == "liquid");

    // Process the body content first
    let processed_body = if is_markdown {
        transform_page("md", body).into_owned()
    } else {
        // For liquid files, process the template variables first
        if is_liquid {
            render("body", body, None)?
        } else {
            body.to_string()
        }
    };

    // Apply secondary layout if specified in front matter
    let content_with_layout = if let Some(secondary_layout_name) = variables.get("layout") {
        let site_name = variables.get("site_name").map_or("", String::as_str);
        let layout_path = build_layout_path(site_name, secondary_layout_name, config);

        if let Ok(secondary_layout) = load_layout(&layout_path) {
            // Insert the content into the secondary layout
            let layout_with_content = insert_body_into_layout(&secondary_layout, &processed_body)?;
            // Process any template variables in the combined result
            render("secondary-layout", &layout_with_content, None)?
        } else {
            eprintln!(
                "⚠️  Warning: Layout '{secondary_layout_name}' specified in '{file_name}' was not found at '{layout_path}'"
            );
            processed_body
        }
    } else {
        processed_body
    };

    // Determine main layout: allow overriding via front matter `main_layout: <name>`
    let main_layout_content = if let Some(main_layout_name) = variables.get("main_layout") {
        let site_name = variables.get("site_name").map_or("", String::as_str);
        let main_layout_path = build_layout_path(site_name, main_layout_name, config);
        match load_layout(&main_layout_path) {
            Ok(custom_main_layout) => custom_main_layout,
            Err(err) => {
                eprintln!(
                    "⚠️  Warning: Main layout '{main_layout_name}' specified in '{file_name}' was not found at '{main_layout_path}' ({err}). Falling back to default main layout."
                );
                layout.to_string()
            }
        }
    } else {
        layout.to_string()
    };

    // Insert content into main layout (custom if provided, otherwise default)
    let combined_content = insert_body_into_layout(&main_layout_content, &content_with_layout)?;

    // Process all template tags (liquid includes + conditionals + variables) in one go
    let html = render("main-layout", &combined_content, Some(includes))?;

    write_html_to_file(&file_name, &html)?;

    // Generate corresponding JSON file
    let json_file_name = format!("{directory}{slug}.json");

    // Process template tags on content_with_layout for JSON (without main layout)
    let json_content = render("json", &content_with_layout, Some(includes))?;

    // Apply the same HTML transforms as the full page before escaping the fragment.
    let json_content = if Path::new(&file_name)
        .extension()
        .and_then(|ext| ext.to_str())
        == Some("html")
    {
        transform_page("html", &json_content).into_owned()
    } else {
        json_content
    };

    // Extract title from variables (use original_title which is preserved before site title combination)
    let page_title = variables.get("original_title");

    // Extract CSS reference (prefer versioned, fall back to original)
    let css_reference = variables
        .get("page_specific_css")
        .or_else(|| variables.get("css"));

    write_json_to_file(
        &json_file_name,
        &json_content,
        page_title.map(String::as_str),
        css_reference.map(String::as_str),
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SiteConfig;
    use std::collections::HashMap;
    use std::fs;
    use std::time::{Duration, UNIX_EPOCH};

    fn read_file(path: &str) -> String {
        fs::read_to_string(path).expect("failed to read output")
    }

    #[test]
    fn test_render_page_with_missing_secondary_layout_warns_and_falls_back() {
        let body = "Hello BODY";
        let directory = "out/render_tests/";
        let slug = "missing_secondary";
        let main_layout = "[MAIN] {{body}} [/MAIN]";

        let includes: TemplateIncludes = HashMap::new();
        let mut variables: Variables = HashMap::new();
        variables.insert("site_name".into(), "test".into());
        variables.insert("layout".into(), "nonexistent_secondary".into());
        variables.insert("file_type".into(), "html".into());

        let config = SiteConfig::default();

        render_page(
            body,
            directory,
            slug,
            main_layout,
            &includes,
            &variables,
            &config,
        )
        .expect("render_page failed");

        let out_path = format!("{directory}{slug}.html");
        let content = read_file(&out_path);
        assert_eq!(content, "[MAIN] Hello BODY [/MAIN]");
    }

    #[test]
    fn test_render_page_with_missing_main_layout_override_falls_back_to_param_layout() {
        let body = "X";
        let directory = "out/render_tests/";
        let slug = "missing_main_override";
        let main_layout = "<wrap>{{body}}</wrap>";

        let includes: TemplateIncludes = HashMap::new();
        let mut variables: Variables = HashMap::new();
        variables.insert("site_name".into(), "test".into());
        variables.insert("main_layout".into(), "no_such_layout".into());
        variables.insert("file_type".into(), "html".into());

        let config = SiteConfig::default();

        render_page(
            body,
            directory,
            slug,
            main_layout,
            &includes,
            &variables,
            &config,
        )
        .expect("render_page failed");

        let out_path = format!("{directory}{slug}.html");
        let content = read_file(&out_path);
        assert_eq!(content, "<wrap>X</wrap>");
    }

    #[test]
    fn test_render_page_with_malformed_render_propagates_error() {
        let body = "{% render bad.liquid name:\"World\" %}";
        let directory = "out/render_tests/";
        let slug = "malformed_render";
        let main_layout = "{{body}}";

        let mut includes: TemplateIncludes = HashMap::new();
        // malformed variable (missing second closing brace) inside render template
        includes.insert("bad".into(), "Hello, {{ name }!".into()); // Normalized key

        let mut variables: Variables = HashMap::new();
        variables.insert("file_type".into(), "html".into());

        let config = SiteConfig::default();

        let result = render_page(
            body,
            directory,
            slug,
            main_layout,
            &includes,
            &variables,
            &config,
        );

        assert!(result.is_err());
    }

    #[test]
    fn navigation_content_matches_rendered_html() {
        use json_parser::{parse_json, JsonValue};

        let output = tempfile::tempdir().unwrap();
        let directory = format!("{}/", output.path().display());
        let variables = Variables::from([
            ("file_type".into(), "html".into()),
            ("original_title".into(), "Reviews".into()),
            ("css".into(), "reviews.css".into()),
        ]);
        let body = concat!(
            "<span role=\"img\">\n",
            "    <img src=\"star.gif\" alt=\"\" />\n",
            "    <img src=\"star.gif\" alt=\"\" />\n",
            "</span>"
        );

        render_page(
            body,
            &directory,
            "reviews",
            "{{body}}",
            &TemplateIncludes::new(),
            &variables,
            &SiteConfig::default(),
        )
        .unwrap();

        let html = fs::read_to_string(output.path().join("reviews.html")).unwrap();
        let json = fs::read_to_string(output.path().join("reviews.json")).unwrap();
        let JsonValue::Object(json) = parse_json(&json).unwrap() else {
            panic!("expected a navigation payload object");
        };

        assert!(html.contains("/><img"));
        assert_eq!(json.get("content"), Some(&JsonValue::String(html)));
    }

    #[test]
    fn cached_page_keeps_unchanged_files_and_recreates_missing_output() {
        let output = tempfile::tempdir().unwrap();
        let config = SiteConfig {
            output_dir: output.path().to_str().unwrap().to_string(),
            ..SiteConfig::default()
        };
        let directory = format!("{}/test/", config.output_dir);
        let includes = TemplateIncludes::new();
        let mut variables = Variables::from([
            ("site_name".into(), "test".into()),
            ("file_type".into(), "html".into()),
            ("name".into(), "Alice".into()),
        ]);
        let render = |variables: &Variables| {
            render_page(
                "Hello {{ name }}",
                &directory,
                "cached",
                "<main>{{body}}</main>",
                &includes,
                variables,
                &config,
            )
            .unwrap();
        };
        let html = Path::new(&directory).join("cached.html");
        let json = Path::new(&directory).join("cached.json");
        let modified = UNIX_EPOCH + Duration::from_secs(60);

        render(&variables);
        for path in [&html, &json] {
            fs::File::open(path)
                .unwrap()
                .set_times(fs::FileTimes::new().set_modified(modified))
                .unwrap();
        }

        variables.insert("generated_date".into(), "1234".into());
        render(&variables);
        for path in [&html, &json] {
            assert_eq!(fs::metadata(path).unwrap().modified().unwrap(), modified);
        }

        fs::remove_file(&json).unwrap();
        render(&variables);
        assert!(fs::read_to_string(&json).unwrap().contains("Hello Alice"));

        variables.insert("name".into(), "Bob".into());
        render(&variables);
        assert!(fs::read_to_string(&html).unwrap().contains("Hello Bob"));
        assert!(fs::read_to_string(&json).unwrap().contains("Hello Bob"));
    }

    #[test]
    fn test_pathname_from_output_uses_extensionless_site_relative_paths() {
        let config = SiteConfig::default();

        assert_eq!(
            pathname_from_output("out/example.com/index.html", "example.com", &config),
            ""
        );
        assert_eq!(
            pathname_from_output("out/example.com/about.html", "example.com", &config),
            "about"
        );
        assert_eq!(
            pathname_from_output(
                "out/example.com/posts/example-post.html",
                "example.com",
                &config,
            ),
            "posts/example-post"
        );
        assert_eq!(
            pathname_from_output(
                "out/example.com/category/music/page1.html",
                "example.com",
                &config,
            ),
            "category/music/page1"
        );
    }
}
