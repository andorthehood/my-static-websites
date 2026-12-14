use std::collections::hash_map::DefaultHasher;
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::hash::{Hash, Hasher};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

const FORMAT_VERSION: &str = "static site cache 1";

pub(crate) struct BuildCache {
    directory: PathBuf,
}

impl BuildCache {
    pub(crate) fn new(output_dir: &str, site_name: &str) -> Self {
        Self {
            directory: Path::new(output_dir)
                .join(".static-site-cache")
                .join(format!("{:016x}", fingerprint(site_name))),
        }
    }

    pub(crate) fn read(&self, namespace: &str, key: impl Hash) -> Option<Vec<String>> {
        let version = executable_fingerprint()?;
        let contents = fs::read_to_string(self.entry_path(namespace, key)).ok()?;
        let (header, contents) = contents.split_once('\n')?;
        if header != format!("{FORMAT_VERSION} {version:016x}") {
            return None;
        }

        let (count, mut contents) = contents.split_once('\n')?;
        let count = count.parse::<usize>().ok()?;
        let mut fields = Vec::new();
        for _ in 0..count {
            let (len, rest) = contents.split_once('\n')?;
            let (field, rest) = rest.split_at_checked(len.parse().ok()?)?;
            fields.push(field.to_owned());
            contents = rest;
        }
        contents.is_empty().then_some(fields)
    }

    pub(crate) fn write(&self, namespace: &str, key: impl Hash, fields: &[String]) {
        let Some(version) = executable_fingerprint() else {
            return;
        };
        let mut contents = format!("{FORMAT_VERSION} {version:016x}\n{}\n", fields.len());
        for field in fields {
            writeln!(contents, "{}", field.len()).expect("writing to a String succeeds");
            contents.push_str(field);
        }
        // A cache write failure should never prevent a site build.
        let _ = write_if_changed(&self.entry_path(namespace, key), contents.as_bytes());
    }

    fn entry_path(&self, namespace: &str, key: impl Hash) -> PathBuf {
        self.directory
            .join(format!("{namespace}-{:016x}", fingerprint(key)))
    }
}

pub(crate) fn fingerprint(value: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn executable_fingerprint() -> Option<u64> {
    static VERSION: OnceLock<Option<u64>> = OnceLock::new();
    *VERSION.get_or_init(|| {
        // Includes generator code, plugin implementations, and their configured order.
        let mut executable = BufReader::new(File::open(std::env::current_exe().ok()?).ok()?);
        let mut hasher = DefaultHasher::new();
        loop {
            let bytes = executable.fill_buf().ok()?;
            if bytes.is_empty() {
                return Some(hasher.finish());
            }
            hasher.write(bytes);
            let len = bytes.len();
            executable.consume(len);
        }
    })
}

pub(crate) fn write_if_changed(path: &Path, contents: &[u8]) -> io::Result<()> {
    if fs::read(path).is_ok_and(|existing| existing == contents) {
        return Ok(());
    }

    static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);
    let directory = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(directory)?;
    let (temporary, mut file) = loop {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let temporary = directory.join(format!(".static-site-write-{}-{id}", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(file) => break (temporary, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };

    let result = file.write_all(contents);
    drop(file);
    let result = result.and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_round_trips_records_and_ignores_truncated_entries() {
        let directory = tempfile::tempdir().unwrap();
        let cache = BuildCache::new(directory.path().to_str().unwrap(), "example.test");
        let fields = vec!["a\nb".to_owned(), "".to_owned(), "café".to_owned()];
        cache.write("test", "entry", &fields);
        assert_eq!(cache.read("test", "entry"), Some(fields));

        let entry = cache.entry_path("test", "entry");
        let mut data = fs::read(&entry).unwrap();
        data.pop();
        fs::write(&entry, data).unwrap();
        assert_eq!(cache.read("test", "entry"), None);
    }
}
