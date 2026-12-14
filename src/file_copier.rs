use lepkefing_asset_pipeline::transform_asset;
use std::collections::hash_map::DefaultHasher;
use std::fs::{self, File};
use std::hash::Hasher;
use std::io::{self, Write};
use std::path::Path;

pub fn copy_file_with_versioning(source_path: &str, destination_dir: &str) -> io::Result<String> {
    let source_path = Path::new(source_path);
    let destination_dir = Path::new(destination_dir);

    // Ensure the destination directory exists
    fs::create_dir_all(destination_dir)?;

    let contents = fs::read(source_path)?;
    let (processed_contents, output_extension) = transform_asset(source_path, contents)?;

    // Compute a simple hash of the processed contents
    let mut hasher = DefaultHasher::new();
    hasher.write(&processed_contents);
    let hash = hasher.finish();

    // Split the file name and extension, then reassemble with the hash
    let file_stem = source_path
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or_default();

    let new_file_name = format!("{file_stem}-{hash:x}.{output_extension}");

    let destination_path = destination_dir.join(&new_file_name);

    // Write the processed contents to the destination
    let mut dest_file = File::create(&destination_path)?;
    dest_file.write_all(&processed_contents)?;

    Ok(new_file_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_copy_non_minifiable_file() {
        let temp_dir = TempDir::new().unwrap();
        let source_dir = temp_dir.path().join("source");
        let dest_dir = temp_dir.path().join("dest");
        fs::create_dir_all(&source_dir).unwrap();

        // Create a text file (no minification should occur)
        let txt_content = "This is a regular text file with   spaces.";
        let source_file = source_dir.join("readme.txt");
        fs::write(&source_file, txt_content).unwrap();

        // Copy with versioning (no minification)
        let result =
            copy_file_with_versioning(source_file.to_str().unwrap(), dest_dir.to_str().unwrap());

        assert!(result.is_ok());
        let new_filename = result.unwrap();

        // Verify the file was created with a hash in the name
        assert!(new_filename.starts_with("readme-"));
        assert!(new_filename.ends_with(".txt"));

        // Read the copied file and verify it's unchanged
        let copied_file = dest_dir.join(&new_filename);
        let copied_content = fs::read_to_string(copied_file).unwrap();
        assert_eq!(copied_content, txt_content);
    }

    #[test]
    fn test_file_hashing_consistency() {
        let temp_dir = TempDir::new().unwrap();
        let source_dir = temp_dir.path().join("source");
        let dest_dir = temp_dir.path().join("dest");
        fs::create_dir_all(&source_dir).unwrap();

        let source_file = source_dir.join("test.txt");
        fs::write(&source_file, "stable content").unwrap();

        // Copy the same file twice
        let result1 =
            copy_file_with_versioning(source_file.to_str().unwrap(), dest_dir.to_str().unwrap());
        let result2 =
            copy_file_with_versioning(source_file.to_str().unwrap(), dest_dir.to_str().unwrap());

        assert!(result1.is_ok());
        assert!(result2.is_ok());

        // The filenames should be identical (same hash for same content)
        assert_eq!(result1.unwrap(), result2.unwrap());
    }
}
