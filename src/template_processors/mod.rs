//! Generator integration for Liquid rendering and caching.

mod cached;
mod processor;

pub(crate) use cached::process_template_tags_cached;
pub use processor::process_template_tags;
