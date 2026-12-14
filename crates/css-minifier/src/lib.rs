//! CSS minification module
//!
//! This module provides CSS minification capabilities by removing unnecessary whitespace,
//! comments, and optimizing hex colors while preserving CSS functionality.
//!
//! The module is organized into separate components:
//! - `comments`: CSS comment detection and removal
//! - `hex_colors`: Hex color optimization (with `x86_64` assembly optimization)
//! - `minifier`: Main minification orchestration
//! - `strings`: String literal handling
//! - `whitespace`: Complex whitespace preservation rules

mod comments;
mod hex_colors;
mod minifier;
mod should_preserve_space;
mod strings;
mod whitespace;

use std::{io, path::Path};

pub const INPUT_EXTENSION: &str = "css";
pub const OUTPUT_EXTENSION: &str = "css";

type ReportDependency<'a> = dyn FnMut(&Path, Option<(&Path, &[u8])>) + 'a;

pub fn transform(
    _path: &Path,
    contents: &[u8],
    _report: &mut ReportDependency<'_>,
) -> io::Result<Vec<u8>> {
    Ok(minifier::minify_css(&String::from_utf8_lossy(contents)).into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_minifies_css() {
        let contents = b"body   {   margin:   0;   padding:   0;   }";
        assert_eq!(
            transform(Path::new("style.css"), contents, &mut |_, _| {}).unwrap(),
            b"body{margin:0;padding:0;}"
        );
    }
}
