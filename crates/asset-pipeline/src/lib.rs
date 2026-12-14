use std::{io, path::Path};

/// Reports an input read, or a candidate path that was absent.
pub type ReportDependency<'a> = dyn FnMut(&Path, Option<(&Path, &[u8])>) + 'a;

struct Transformer {
    input_extension: &'static str,
    output_extension: &'static str,
    apply: fn(&Path, &[u8], &mut ReportDependency<'_>) -> io::Result<Vec<u8>>,
}

include!(concat!(env!("OUT_DIR"), "/registry.rs"));

pub fn transform_asset<'a>(
    path: &'a Path,
    contents: Vec<u8>,
    report: &mut ReportDependency<'_>,
) -> io::Result<(Vec<u8>, &'a str)> {
    run(path, contents, TRANSFORMERS, report)
}

fn run<'a>(
    path: &'a Path,
    mut contents: Vec<u8>,
    transformers: &[Transformer],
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
    fn runs_matching_transforms_in_order() {
        let transformers = [
            Transformer {
                input_extension: "source",
                output_extension: "intermediate",
                apply: |_, contents, _| Ok(contents.to_ascii_uppercase()),
            },
            Transformer {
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
