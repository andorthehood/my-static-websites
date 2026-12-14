use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};

#[derive(Default)]
pub(crate) struct SiteIgnore {
    paths: Vec<PathBuf>,
}

impl SiteIgnore {
    pub(crate) fn load(site_dir: &Path) -> io::Result<Self> {
        let ignore_file = site_dir.join(".siteignore");
        let contents = match fs::read_to_string(&ignore_file) {
            Ok(contents) => contents,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => {
                return Err(io::Error::new(
                    error.kind(),
                    format!("Could not read '{}': {error}", ignore_file.display()),
                ));
            }
        };

        let mut paths = Vec::new();
        for (index, line) in contents.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let path = Path::new(line);
            let path = path.strip_prefix(".").unwrap_or(path);
            if path.as_os_str().is_empty()
                || !path
                    .components()
                    .all(|part| matches!(part, Component::Normal(_)))
            {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!(
                        "Expected a site-relative path in '{}' on line {}",
                        ignore_file.display(),
                        index + 1
                    ),
                ));
            }
            paths.push(site_dir.join(path));
        }

        Ok(Self { paths })
    }

    pub(crate) fn contains(&self, path: &Path) -> bool {
        self.paths.iter().any(|ignored| path.starts_with(ignored))
    }
}
