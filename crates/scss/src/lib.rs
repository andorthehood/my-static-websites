use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

mod imports;
mod nesting;

pub const INPUT_EXTENSION: &str = "scss";
pub const OUTPUT_EXTENSION: &str = "css";

type ReportDependency<'a> = dyn FnMut(&Path, Option<(&Path, &[u8])>) + 'a;

pub fn transform(
    path: &Path,
    _contents: &[u8],
    report: &mut ReportDependency<'_>,
) -> io::Result<Vec<u8>> {
    scss_to_css_with_inline_imports(path, report).map(String::into_bytes)
}

/// Very primitive SCSS to CSS converter that only supports inlining of `@use` and `@import`.
/// - Only local relative imports ("./" or "../") are supported.
/// - Supports optional quotes and optional trailing semicolon.
/// - Ignores media queries or import options; just inlines raw content.
/// - Prevents infinite recursion by tracking visited absolute paths.
/// - Does NOT process variables, mixins, etc.
/// - Adds minimal support for flattening simple nested selectors like `.foo { .bar { ... } }` → `.foo .bar { ... }`.
fn scss_to_css_with_inline_imports(
    entry_path: &Path,
    report: &mut ReportDependency<'_>,
) -> io::Result<String> {
    let mut visited: HashSet<PathBuf> = HashSet::new();
    let mut inlined = String::new();
    imports::inline_scss_file(entry_path, &mut visited, &mut inlined, report)?;
    let flattened = nesting::flatten_basic_nesting(&inlined);
    Ok(flattened)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_real_style_scss_contains_expected_rules() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../sites/polgarand.org/assets/style.scss");
        let css = scss_to_css_with_inline_imports(&path, &mut |_, _| {}).expect("convert scss");
        assert!(css.contains("article img{display: block;width: 100%;}"));
        assert!(css.contains("p{margin: 0;"));
    }

    #[test]
    fn transform_inlines_scss_imports() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("style.scss");
        let input = b"@use './partials/button';\n@import './typography.scss';\nbody { margin: 0; }";
        std::fs::create_dir(dir.path().join("partials")).unwrap();
        std::fs::write(
            dir.path().join("partials/_button.scss"),
            ".btn { color: red; }",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("typography.scss"),
            "h1 { font-weight: 700; }",
        )
        .unwrap();
        std::fs::write(&path, input).unwrap();

        let mut observed = Vec::new();
        let css = String::from_utf8(
            transform(&path, input, &mut |requested, file| {
                observed.push((
                    requested.to_path_buf(),
                    file.map(|(resolved, bytes)| (resolved.to_path_buf(), bytes.to_vec())),
                ));
            })
            .unwrap(),
        )
        .unwrap();

        assert!(css.contains(".btn{color: red;}"));
        assert!(css.contains("h1{font-weight: 700;}"));
        assert!(css.contains("body{margin: 0;}"));
        assert!(!css.contains("@use"));
        assert!(!css.contains("@import"));
        assert!(observed.iter().any(|(requested, file)| {
            requested.ends_with("partials/button.scss") && file.is_none()
        }));
        let partial = dir
            .path()
            .join("partials/_button.scss")
            .canonicalize()
            .unwrap();
        assert!(observed.iter().any(|(_, file)| {
            file.as_ref().is_some_and(|(resolved, bytes)| {
                resolved == &partial && bytes == b".btn { color: red; }"
            })
        }));
    }
}
