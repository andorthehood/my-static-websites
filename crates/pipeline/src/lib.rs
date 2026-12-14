use std::{borrow::Cow, io, path::Path};

/// Reports an input read, or a candidate path that was absent.
pub type ReportDependency<'a> = dyn FnMut(&Path, Option<(&Path, &[u8])>) + 'a;

struct AssetTransformer {
    input_extension: &'static str,
    output_extension: &'static str,
    apply: fn(&Path, &[u8], &mut ReportDependency<'_>) -> io::Result<Vec<u8>>,
}

struct PageTransformer {
    input_extension: &'static str,
    apply: fn(&str) -> String,
}

include!(concat!(env!("OUT_DIR"), "/registry.rs"));

pub fn transform_asset<'a>(
    path: &'a Path,
    contents: Vec<u8>,
    report: &mut ReportDependency<'_>,
) -> io::Result<(Vec<u8>, &'a str)> {
    run(path, contents, ASSET_TRANSFORMERS, report)
}

/// Applies the transforms for one stage of page rendering.
pub fn transform_page<'a>(input_extension: &str, contents: &'a str) -> Cow<'a, str> {
    let mut contents = Cow::Borrowed(contents);
    for transformer in PAGE_TRANSFORMERS {
        if input_extension == transformer.input_extension {
            contents = Cow::Owned((transformer.apply)(&contents));
        }
    }
    contents
}

fn run<'a>(
    path: &'a Path,
    mut contents: Vec<u8>,
    transformers: &[AssetTransformer],
    report: &mut ReportDependency<'_>,
) -> io::Result<(Vec<u8>, &'a str)> {
    let mut extension = path.extension().and_then(|ext| ext.to_str()).unwrap_or("");

    for transformer in transformers {
        if extension.eq_ignore_ascii_case(transformer.input_extension) {
            contents = (transformer.apply)(path, &contents, report)?;
            extension = transformer.output_extension;
        }
    }

    Ok((contents, extension))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_html_assets_unmodified() {
        let contents = b"<p>  Text  </p>";
        let (output, extension) =
            transform_asset(Path::new("example.html"), contents.to_vec(), &mut |_, _| {}).unwrap();

        assert_eq!(output, contents);
        assert_eq!(extension, "html");
    }

    #[test]
    fn runs_matching_transforms_in_order() {
        let transformers = [
            AssetTransformer {
                input_extension: "source",
                output_extension: "intermediate",
                apply: |_, contents, _| Ok(contents.to_ascii_uppercase()),
            },
            AssetTransformer {
                input_extension: "intermediate",
                output_extension: "target",
                apply: |_, contents, _| Ok([contents, b" output"].concat()),
            },
        ];

        let (contents, extension) = run(
            Path::new("file.SOURCE"),
            b"converted".to_vec(),
            &transformers,
            &mut |_, _| {},
        )
        .unwrap();

        assert_eq!(contents, b"CONVERTED output");
        assert_eq!(extension, "target");
    }
}
