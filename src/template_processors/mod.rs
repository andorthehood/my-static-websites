// Template processors module
// This module contains different template processing implementations

mod cached;
pub mod liquid;
pub mod markdown;
mod processor;

pub(crate) use cached::process_template_tags_cached;
pub use processor::process_template_tags;
