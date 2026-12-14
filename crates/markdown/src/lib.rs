mod double_line_breaks;
mod list_to_html;
mod markdown_to_html;
mod single_line_breaks;

pub use markdown_to_html::markdown_to_html;
pub use markdown_to_html::markdown_to_html as transform;

pub const INPUT_EXTENSION: &str = "md";
