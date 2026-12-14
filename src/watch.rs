use crate::config::SiteConfig;
use crate::error::Result;
use crate::generate::generate;
use crate::site_ignore::SiteIgnore;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

const RAMDISK_OUTPUT: &str = "/dev/shm/my-static-websites-out";

/// Sets up a RAM-based directory for storing generated files during development.
///
/// This function creates a temporary directory in RAM (/dev/shm) to store the generated
/// site files instead of writing them to the SSD. This helps prevent SSD wear during
/// development when files are frequently regenerated.
fn setup_ramdisk(config: &SiteConfig) -> Result<()> {
    // Create a directory in /dev/shm which is already a tmpfs
    let out_dir = RAMDISK_OUTPUT;
    if Path::new(out_dir).exists() {
        fs::remove_dir_all(out_dir)?;
    }
    fs::create_dir_all(out_dir)?;

    // Create a symlink from ./out to our ramdisk
    let current_dir = std::env::current_dir()?;
    let out_path = current_dir.join(&config.output_dir);
    if out_path.is_symlink() {
        fs::remove_file(&out_path)?;
    } else if out_path.exists() {
        fs::remove_dir_all(&out_path)?;
    }
    std::os::unix::fs::symlink(out_dir, out_path)?;

    Ok(())
}

fn setup_regular_output(config: &SiteConfig) -> Result<()> {
    let current_dir = std::env::current_dir()?;
    let out_path = current_dir.join(&config.output_dir);
    if !out_path.exists() {
        fs::create_dir_all(&out_path)?;
    }
    Ok(())
}

type SiteSnapshot = HashMap<PathBuf, Option<(SystemTime, u64)>>;

fn snapshot_directory(dir: &Path, ignored: &SiteIgnore, snapshot: &mut SiteSnapshot) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if ignored.contains(&path) {
            continue;
        }

        let metadata = entry.metadata()?;
        let file_state = if metadata.is_dir() {
            snapshot_directory(&path, ignored, snapshot)?;
            // Track the directory's presence without treating changes to ignored children as edits.
            None
        } else {
            Some((metadata.modified()?, metadata.len()))
        };
        snapshot.insert(path, file_state);
    }

    Ok(())
}

fn site_snapshot(dir: &Path) -> Result<SiteSnapshot> {
    let ignored = SiteIgnore::load(dir)?;
    let mut snapshot = SiteSnapshot::new();
    snapshot_directory(dir, &ignored, &mut snapshot)?;
    Ok(snapshot)
}

pub fn watch(site_name: &str, use_ramdisk: bool, config: &SiteConfig) -> Result<()> {
    let site_path = format!("{}/{site_name}", config.sites_base_dir);
    let site_dir = Path::new(&site_path);

    if !site_dir.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Site directory '{site_path}' does not exist"),
        )
        .into());
    }

    println!("\nOutput directory setup:");
    if use_ramdisk {
        #[cfg(target_os = "linux")]
        {
            println!("✓ RAM disk requested: yes");
            println!("✓ RAM disk available: yes (Linux detected)");
            println!("Setting up RAM-based output directory...");
            setup_ramdisk(config)?;
            println!("✓ RAM disk enabled: using {RAMDISK_OUTPUT}");
        }
        #[cfg(not(target_os = "linux"))]
        {
            println!("✓ RAM disk requested: yes");
            println!("✗ RAM disk available: no (Linux required)");
            println!("Falling back to regular disk output...");
            setup_regular_output(config)?;
            println!("✓ Using regular disk output: ./out");
        }
    } else {
        println!("✓ RAM disk requested: no");
        println!("✓ Using regular disk output: ./out");
        setup_regular_output(config)?;
    }

    // Take the snapshot before building so edits made during the build are detected.
    let mut previous = site_snapshot(site_dir)?;
    println!("\nGenerating initial site...");
    if let Err(e) = generate(site_name, config) {
        eprintln!("Error generating initial site: {e}");
    }

    println!("\nWatching for changes...");
    println!("Press Ctrl+C to stop");
    println!("Monitoring site: {site_path}");

    loop {
        let current = site_snapshot(site_dir)?;
        if current != previous {
            println!("\nChanges detected, regenerating site...");
            if let Err(e) = generate(site_name, config) {
                eprintln!("Error generating site: {e}");
            } else {
                println!("Site regenerated successfully!");
            }
            previous = current;
        }
        thread::sleep(Duration::from_secs(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_detects_file_removal() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("_partial.scss");
        fs::write(&path, "body {}").unwrap();
        let before = site_snapshot(directory.path()).unwrap();

        fs::remove_file(path).unwrap();
        let after = site_snapshot(directory.path()).unwrap();

        assert_ne!(before, after);
    }

    #[test]
    fn snapshot_skips_ignored_files_and_subtrees() {
        let directory = tempfile::tempdir().unwrap();
        let site = directory.path();
        let ignored_file = site.join("posts/draft.md");
        let archived_file = site.join("posts/_archived/old.md");
        let active_file = site.join("posts/current.md");
        let ignore_file = site.join(".siteignore");
        fs::create_dir_all(archived_file.parent().unwrap()).unwrap();
        fs::write(&ignore_file, "posts/_archived/\nposts/draft.md\n").unwrap();
        fs::write(&active_file, "Published").unwrap();

        let before = site_snapshot(site).unwrap();
        fs::write(&ignored_file, "Draft").unwrap();
        fs::write(&archived_file, "Archived").unwrap();
        let after = site_snapshot(site).unwrap();

        assert_eq!(before, after);
        assert!(after.contains_key(&active_file));

        fs::remove_file(ignore_file).unwrap();
        let unignored = site_snapshot(site).unwrap();
        assert!(unignored.contains_key(&ignored_file));
        assert!(unignored.contains_key(&archived_file));
    }
}
