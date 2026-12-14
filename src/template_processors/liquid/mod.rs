/// Liquid template processing module
///
/// This module provides functionality for processing Liquid-style templates,
/// including conditional tags, renders, for loops, assign tags, unless tags, and variable substitution.
mod _if;
mod assign;
mod dependencies;
mod for_loop;
mod nested_access;
mod parse_render_tag;
mod process_renders;
mod processor;
mod remove;
mod replace_variables;
mod unless;
mod utils;
mod validation;
mod whitespace;

pub use _if::process_liquid_conditional_tags;
pub use assign::process_liquid_assign_tags;
pub(super) use dependencies::track_reads;
pub use for_loop::process_liquid_for_loops;
pub use processor::process_liquid_tags_with_assigns;
pub use remove::remove_liquid_variables;
pub use replace_variables::replace_template_variables;
pub use unless::process_liquid_unless_tags;
pub use whitespace::process_liquid_whitespace_trim;
