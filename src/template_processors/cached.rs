use crate::{
    cache::{fingerprint, BuildCache},
    error::Result,
    types::{TemplateIncludes, Variables},
};
use liquid::Dependency;

const NAMESPACE: &str = "liquid";

pub(crate) fn process_template_tags_cached(
    cache: &BuildCache,
    slot: (&str, &str),
    input: &str,
    variables: &Variables,
    includes: Option<&TemplateIncludes>,
) -> Result<String> {
    let templates = includes.map(|includes| {
        let mut templates: Vec<_> = includes.iter().collect();
        templates.sort_unstable_by_key(|(name, _)| *name);
        templates
    });
    let input_fingerprint = fingerprint((input, templates));
    if let Some(output) = read_output(cache, slot, input_fingerprint, variables) {
        return Ok(output);
    }

    let (output, dependencies) = liquid::render_with_dependencies(input, variables, includes)?;
    let selectors: Vec<_> = dependencies
        .into_iter()
        .map(|dependency| match dependency {
            Dependency::CollectionPrefix(prefix) => format!("+{prefix}"),
            Dependency::Variable(name) => format!("={name}"),
        })
        .collect();
    if let Some(variables_fingerprint) = selected_variables_fingerprint(variables, &selectors) {
        let mut fields = vec![
            input_fingerprint.to_string(),
            variables_fingerprint.to_string(),
            output.clone(),
        ];
        fields.extend(selectors);
        cache.write(NAMESPACE, slot, &fields);
    }
    Ok(output)
}

fn read_output(
    cache: &BuildCache,
    slot: (&str, &str),
    input_fingerprint: u64,
    variables: &Variables,
) -> Option<String> {
    let fields = cache.read(NAMESPACE, slot)?;
    let [input, dependencies, output, selectors @ ..] = fields.as_slice() else {
        return None;
    };
    if input.parse::<u64>().ok()? != input_fingerprint
        || dependencies.parse::<u64>().ok()?
            != selected_variables_fingerprint(variables, selectors)?
    {
        return None;
    }
    Some(output.clone())
}

fn selected_variables_fingerprint(variables: &Variables, selectors: &[String]) -> Option<u64> {
    let mut selected = Vec::with_capacity(selectors.len());
    for selector in selectors {
        let value_fingerprint = if let Some(name) = selector.strip_prefix('=') {
            fingerprint(variables.get(name))
        } else if let Some(prefix) = selector.strip_prefix('+') {
            let mut matching: Vec<_> = variables
                .iter()
                .filter(|(name, _)| name.starts_with(prefix))
                .collect();
            matching.sort_unstable_by_key(|(name, _)| *name);
            fingerprint(matching)
        } else {
            return None;
        };
        selected.push((selector, value_fingerprint));
    }
    Some(fingerprint(selected))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLOT: (&str, &str) = ("index.html", "body");

    fn replace_cached_output(cache: &BuildCache) {
        let mut fields = cache.read(NAMESPACE, SLOT).expect("persisted cache entry");
        fields[2] = "cached output".into();
        cache.write(NAMESPACE, SLOT, &fields);
    }

    #[test]
    fn reuses_output_when_an_unread_date_changes() {
        let directory = tempfile::tempdir().unwrap();
        let cache = BuildCache::new(directory.path().to_str().unwrap(), "example.test");
        let mut variables = Variables::from([
            ("name".into(), "Ada".into()),
            ("generated_date".into(), "42".into()),
        ]);
        let input = "Hello, {{ name }}";
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, None).unwrap(),
            "Hello, Ada"
        );
        replace_cached_output(&cache);

        variables.insert("generated_date".into(), "43".into());
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, None).unwrap(),
            "cached output"
        );

        variables.insert("name".into(), "Grace".into());
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, None).unwrap(),
            "Hello, Grace"
        );
    }

    #[test]
    fn refreshes_output_when_a_missing_condition_appears() {
        let directory = tempfile::tempdir().unwrap();
        let cache = BuildCache::new(directory.path().to_str().unwrap(), "example.test");
        let mut variables = Variables::new();
        let input = "{% if generated_date %}{{ generated_date }}{% else %}unknown{% endif %}";
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, None).unwrap(),
            "unknown"
        );

        variables.insert("generated_date".into(), "42".into());
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, None).unwrap(),
            "42"
        );

        variables.insert("generated_date".into(), "43".into());
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, None).unwrap(),
            "43"
        );
    }

    #[test]
    fn invalidates_when_a_filtered_collection_changes() {
        let directory = tempfile::tempdir().unwrap();
        let cache = BuildCache::new(directory.path().to_str().unwrap(), "example.test");
        let mut variables = Variables::new();
        let input = "{% assign visible = posts | where: 'listed', 'yes' %}{% for post in visible %}{{ post.title }}{% endfor %}";
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, None).unwrap(),
            ""
        );

        variables.insert("posts.0.listed".into(), "yes".into());
        variables.insert("posts.0.title".into(), "First post".into());
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, None).unwrap(),
            "First post"
        );

        variables.remove("posts.0.listed");
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, None).unwrap(),
            ""
        );
    }

    #[test]
    fn invalidates_when_an_assignment_source_disappears() {
        let directory = tempfile::tempdir().unwrap();
        let cache = BuildCache::new(directory.path().to_str().unwrap(), "example.test");
        let mut variables = Variables::from([
            ("source".into(), "assigned".into()),
            ("label".into(), "default".into()),
        ]);
        let input = "{% assign label = source %}{{ label }}";
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, None).unwrap(),
            "assigned"
        );

        variables.remove("source");
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, None).unwrap(),
            "default"
        );
    }

    #[test]
    fn tracks_include_contents_and_ignores_local_render_parameters() {
        let directory = tempfile::tempdir().unwrap();
        let cache = BuildCache::new(directory.path().to_str().unwrap(), "example.test");
        let input = r#"{% render date.liquid generated_date:"fixed" %}"#;
        let mut variables = Variables::from([("generated_date".into(), "42".into())]);
        let mut includes =
            TemplateIncludes::from([("date".into(), "Date is {{ generated_date }}.".into())]);
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, Some(&includes)).unwrap(),
            "Date is fixed."
        );
        replace_cached_output(&cache);

        variables.insert("generated_date".into(), "43".into());
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, Some(&includes)).unwrap(),
            "cached output"
        );

        includes.insert("date".into(), "Written on {{ generated_date }}.".into());
        assert_eq!(
            process_template_tags_cached(&cache, SLOT, input, &variables, Some(&includes)).unwrap(),
            "Written on fixed."
        );
    }
}
