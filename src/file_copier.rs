use crate::cache::{fingerprint, write_if_changed, BuildCache};
use lepkefing_asset_pipeline::transform_asset;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::Hasher;
use std::io;
use std::path::Path;

pub(crate) fn copy_file_with_versioning(
    source_path: &Path,
    destination_dir: &Path,
    cache: &BuildCache,
) -> io::Result<String> {
    let contents = fs::read(source_path)?;
    let source_hash = fingerprint(&contents);
    if let Some(fields) = cache.read("assets", source_path) {
        if let Some(file_name) = cached_output(&fields, source_hash, destination_dir) {
            return Ok(file_name);
        }
    }

    let mut dependencies = Vec::new();
    let mut cacheable = true;
    let (processed_contents, output_extension) =
        transform_asset(source_path, contents, &mut |path, input| {
            if let Some(fields) = dependency_fields(path, input) {
                dependencies.extend(fields);
            } else {
                cacheable = false;
            }
        })?;

    let hash = output_hash(&processed_contents);
    let file_stem = source_path
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let file_name = format!("{file_stem}-{hash:x}.{output_extension}");

    write_if_changed(&destination_dir.join(&file_name), &processed_contents)?;
    if cacheable {
        let mut fields = vec![source_hash.to_string(), file_name.clone(), hash.to_string()];
        fields.extend(dependencies);
        cache.write("assets", source_path, &fields);
    }
    Ok(file_name)
}

fn output_hash(contents: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    hasher.write(contents);
    hasher.finish()
}

fn dependency_fields(path: &Path, input: Option<(&Path, &[u8])>) -> Option<[String; 3]> {
    let requested = path.to_str()?.to_owned();
    match input {
        Some((resolved, bytes)) => Some([
            requested,
            resolved.to_str()?.to_owned(),
            fingerprint(bytes).to_string(),
        ]),
        None => Some([requested, String::new(), String::new()]),
    }
}

fn cached_output(fields: &[String], source_hash: u64, destination_dir: &Path) -> Option<String> {
    let [source, file_name, hash, dependencies @ ..] = fields else {
        return None;
    };
    if source.parse::<u64>().ok()? != source_hash
        || Path::new(file_name).file_name()?.to_str()? != file_name
    {
        return None;
    }

    let mut inputs = dependencies.chunks_exact(3);
    if !inputs.remainder().is_empty() || !inputs.all(dependency_matches) {
        return None;
    }

    let bytes = fs::read(destination_dir.join(file_name)).ok()?;
    (output_hash(&bytes) == hash.parse::<u64>().ok()?).then(|| file_name.clone())
}

fn dependency_matches(fields: &[String]) -> bool {
    let [requested, resolved, hash] = fields else {
        return false;
    };
    let requested = Path::new(requested);
    if resolved.is_empty() {
        return hash.is_empty() && !requested.exists();
    }
    let Ok(actual) = requested.canonicalize() else {
        return false;
    };
    actual == Path::new(resolved)
        && fs::read(actual).is_ok_and(|bytes| hash.parse::<u64>() == Ok(fingerprint(&bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{File, FileTimes};
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn test_copy_non_minifiable_file() {
        let dir = tempfile::tempdir().unwrap();
        let cache = BuildCache::new(dir.path().to_str().unwrap(), "test");
        let source = dir.path().join("readme.txt");
        let destination = dir.path().join("assets");
        let content = "This is a regular text file with   spaces.";
        fs::write(&source, content).unwrap();

        let file_name = copy_file_with_versioning(&source, &destination, &cache).unwrap();

        assert!(file_name.starts_with("readme-"));
        assert!(file_name.ends_with(".txt"));
        assert_eq!(
            fs::read_to_string(destination.join(file_name)).unwrap(),
            content
        );
    }

    #[test]
    fn reuses_asset_without_rewriting_and_recreates_missing_output() {
        let dir = tempfile::tempdir().unwrap();
        let output_dir = dir.path().to_str().unwrap();
        let source = dir.path().join("test.txt");
        let destination = dir.path().join("assets");
        let contents = b"stable content";
        fs::write(&source, contents).unwrap();

        let file_name =
            copy_file_with_versioning(&source, &destination, &BuildCache::new(output_dir, "test"))
                .unwrap();
        let output = destination.join(&file_name);
        let old_time = UNIX_EPOCH + Duration::from_secs(1_000_000);
        File::open(&output)
            .unwrap()
            .set_times(FileTimes::new().set_modified(old_time))
            .unwrap();

        let cache = BuildCache::new(output_dir, "test");
        let fields = cache.read("assets", &source).unwrap();
        assert_eq!(
            cached_output(&fields, fingerprint(contents), &destination),
            Some(file_name.clone())
        );
        assert_eq!(
            copy_file_with_versioning(&source, &destination, &cache).unwrap(),
            file_name
        );
        assert_eq!(output.metadata().unwrap().modified().unwrap(), old_time);

        fs::write(&output, "corrupted output").unwrap();
        assert_eq!(
            copy_file_with_versioning(&source, &destination, &cache).unwrap(),
            file_name
        );
        assert_eq!(fs::read(&output).unwrap(), contents);

        fs::remove_file(&output).unwrap();
        assert_eq!(
            copy_file_with_versioning(&source, &destination, &cache).unwrap(),
            file_name
        );
        assert_eq!(fs::read(output).unwrap(), contents);

        fs::write(&source, b"changed content").unwrap();
        let changed = copy_file_with_versioning(&source, &destination, &cache).unwrap();
        assert_ne!(changed, file_name);
        assert_eq!(
            fs::read(destination.join(changed)).unwrap(),
            b"changed content"
        );
    }

    #[test]
    fn changed_import_lookup_invalidates_cached_output() {
        let dir = tempfile::tempdir().unwrap();
        let preferred = dir.path().join("style.scss");
        let fallback = dir.path().join("_style.scss");
        let original = b"original";
        fs::write(&fallback, original).unwrap();
        let resolved = fallback.canonicalize().unwrap();

        let output = b"asset";
        fs::write(dir.path().join("asset.css"), output).unwrap();
        let mut fields = vec![
            "1".into(),
            "asset.css".into(),
            output_hash(output).to_string(),
        ];
        fields.extend(dependency_fields(&preferred, None).unwrap());
        fields.extend(dependency_fields(&fallback, Some((&resolved, original))).unwrap());
        let hit = || cached_output(&fields, 1, dir.path());

        assert!(hit().is_some());
        fs::write(&preferred, original).unwrap();
        assert!(hit().is_none());
        fs::remove_file(preferred).unwrap();
        assert!(hit().is_some());
        fs::write(&fallback, b"changed").unwrap();
        assert!(hit().is_none());
        fs::remove_file(fallback).unwrap();
        assert!(hit().is_none());
    }
}
