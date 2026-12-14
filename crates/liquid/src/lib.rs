//! Liquid-style template rendering for the generator.

mod _if;
mod assign;
mod dependencies;
mod error;
mod for_loop;
mod nested_access;
mod parse_render_tag;
mod process_renders;
mod processor;
mod remove;
mod replace_variables;
#[cfg(test)]
mod tests;
mod unless;
mod utils;
mod validation;
mod whitespace;

use std::collections::HashMap;

pub use dependencies::Dependency;
pub use error::{Error, Result};
pub use replace_variables::replace_template_variables;

/// Renders a template with the given variables and optional includes.
pub fn render(
    input: &str,
    variables: &HashMap<String, String>,
    includes: Option<&HashMap<String, String>>,
) -> Result<String> {
    let mut variables = variables.clone();
    let input = whitespace::process_liquid_whitespace_trim(input);
    let expanded = if let Some(includes) = includes {
        processor::process_liquid_tags_with_assigns(&input, includes, &mut variables)?
    } else {
        let assigned = assign::process_liquid_assign_tags(&input, &mut variables)?;
        let expanded = for_loop::process_liquid_for_loops(&assigned, &variables)?;
        let conditioned = unless::process_liquid_unless_tags(&expanded, &variables)?;
        _if::process_liquid_conditional_tags(&conditioned, &variables)?
    };

    let substituted = replace_template_variables(&expanded, &variables)?;
    remove::remove_liquid_variables(&substituted)
}

/// Renders a template and records the variable and collection lookups needed to reproduce it.
pub fn render_with_dependencies(
    input: &str,
    variables: &HashMap<String, String>,
    includes: Option<&HashMap<String, String>>,
) -> Result<(String, Vec<Dependency>)> {
    let (rendered, dependencies) = dependencies::track_reads(|| render(input, variables, includes));
    Ok((rendered?, dependencies))
}
