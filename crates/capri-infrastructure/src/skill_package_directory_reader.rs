//! Bounded filesystem adapter for user-selected, declarative Skill packages.
#![forbid(unsafe_code)]

use capri_application::skills::{
    SkillPackageDirectoryContents, SkillPackageDirectoryFailure, SkillPackageDirectoryReader,
};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path};

const MAX_IMPORT_ENTRIES: usize = 128;
const MAX_IMPORT_FILES: usize = 32;
const MAX_IMPORT_FILE_BYTES: usize = 64 * 1024;
const MAX_IMPORT_MANIFEST_BYTES: usize = 16 * 1024;
const MAX_IMPORT_TOTAL_BYTES: usize = 256 * 1024;

/// Reads a package without executing or interpreting its contents. Domain remains
/// authoritative for manifest schema, hashes, capabilities, and allowed paths.
#[derive(Debug, Default, Clone, Copy)]
pub struct FileSystemSkillPackageDirectoryReader;

fn read_text_file(
    path: &Path,
    maximum_bytes: usize,
) -> Result<String, SkillPackageDirectoryFailure> {
    let file = File::open(path).map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
    let mut limited = file.take(maximum_bytes as u64 + 1);
    let mut bytes = Vec::with_capacity(maximum_bytes.min(8 * 1024));
    limited
        .read_to_end(&mut bytes)
        .map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
    if bytes.len() > maximum_bytes {
        return Err(SkillPackageDirectoryFailure::PackageTooLarge);
    }
    String::from_utf8(bytes).map_err(|_| SkillPackageDirectoryFailure::InvalidUtf8)
}

impl SkillPackageDirectoryReader for FileSystemSkillPackageDirectoryReader {
    fn read_directory(
        &self,
        selected_root: &Path,
    ) -> Result<SkillPackageDirectoryContents, SkillPackageDirectoryFailure> {
        let root_metadata = fs::symlink_metadata(selected_root)
            .map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?;
        if root_metadata.file_type().is_symlink() || !root_metadata.is_dir() {
            return Err(SkillPackageDirectoryFailure::InvalidRoot);
        }
        let root = fs::canonicalize(selected_root)
            .map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?;
        let mut pending_directories = vec![root.clone()];
        let mut manifest_json = None;
        let mut files = BTreeMap::new();
        let mut total_bytes = 0usize;
        let mut visited_entries = 0usize;

        while let Some(directory) = pending_directories.pop() {
            for entry in fs::read_dir(&directory)
                .map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?
            {
                visited_entries += 1;
                if visited_entries > MAX_IMPORT_ENTRIES {
                    return Err(SkillPackageDirectoryFailure::PackageTooLarge);
                }
                let entry =
                    entry.map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
                let path = entry.path();
                let file_type = entry
                    .file_type()
                    .map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
                if file_type.is_symlink() {
                    return Err(SkillPackageDirectoryFailure::UnsupportedEntry);
                }
                let canonical = fs::canonicalize(&path)
                    .map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
                if !canonical.starts_with(&root) {
                    return Err(SkillPackageDirectoryFailure::PathEscapesRoot);
                }
                if file_type.is_dir() {
                    pending_directories.push(canonical);
                    continue;
                }
                if !file_type.is_file() {
                    return Err(SkillPackageDirectoryFailure::UnsupportedEntry);
                }

                let relative = path
                    .strip_prefix(&root)
                    .map_err(|_| SkillPackageDirectoryFailure::PathEscapesRoot)?;
                let mut parts = Vec::new();
                for component in relative.components() {
                    match component {
                        Component::Normal(part) => {
                            parts.push(part.to_string_lossy().to_string())
                        }
                        _ => return Err(SkillPackageDirectoryFailure::PathEscapesRoot),
                    }
                }
                let relative_name = parts.join("/");
                let metadata =
                    fs::metadata(&path).map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
                let file_bytes = usize::try_from(metadata.len())
                    .map_err(|_| SkillPackageDirectoryFailure::PackageTooLarge)?;

                if relative_name == "manifest.json" {
                    if path.parent() != Some(root.as_path())
                        || file_bytes == 0
                        || file_bytes > MAX_IMPORT_MANIFEST_BYTES
                        || manifest_json.is_some()
                    {
                        return Err(SkillPackageDirectoryFailure::MissingManifest);
                    }
                    let contents = read_text_file(&path, MAX_IMPORT_MANIFEST_BYTES)?;
                    total_bytes = total_bytes.saturating_add(contents.len());
                    if total_bytes > MAX_IMPORT_TOTAL_BYTES {
                        return Err(SkillPackageDirectoryFailure::PackageTooLarge);
                    }
                    manifest_json = Some(contents);
                    continue;
                }

                let allowed_markdown = relative_name == "SKILL.md"
                    || relative_name == "README.md"
                    || (relative_name.starts_with("references/")
                        && relative_name.ends_with(".md"));
                if !allowed_markdown {
                    return Err(SkillPackageDirectoryFailure::UnsupportedEntry);
                }
                if files.len() >= MAX_IMPORT_FILES || file_bytes > MAX_IMPORT_FILE_BYTES {
                    return Err(SkillPackageDirectoryFailure::PackageTooLarge);
                }
                let content = read_text_file(&path, MAX_IMPORT_FILE_BYTES)?;
                total_bytes = total_bytes.saturating_add(content.len());
                if total_bytes > MAX_IMPORT_TOTAL_BYTES {
                    return Err(SkillPackageDirectoryFailure::PackageTooLarge);
                }
                if files.insert(relative_name, content).is_some() {
                    return Err(SkillPackageDirectoryFailure::UnsupportedEntry);
                }
            }
        }

        let manifest_json =
            manifest_json.ok_or(SkillPackageDirectoryFailure::MissingManifest)?;
        if !files.contains_key("SKILL.md") {
            return Err(SkillPackageDirectoryFailure::MissingSkillDocument);
        }

        Ok(SkillPackageDirectoryContents {
            manifest_json,
            files,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_directory() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "capri-skill-package-reader-{}-{nonce}",
            std::process::id()
        ))
    }

    #[test]
    fn reader_accepts_manifest_and_bounded_markdown_then_rejects_scripts() {
        let root = unique_directory();
        fs::create_dir_all(root.join("references"))
            .expect("test package directories should be created");
        fs::write(root.join("manifest.json"), r#"{"schema_version":1}"#)
            .expect("manifest fixture should be written");
        fs::write(root.join("SKILL.md"), "# Declarative Skill")
            .expect("Skill document fixture should be written");
        fs::write(root.join("references/REFERENCE.md"), "# Reference")
            .expect("reference fixture should be written");

        let reader = FileSystemSkillPackageDirectoryReader;
        let contents = reader
            .read_directory(&root)
            .expect("bounded Markdown package should be readable");
        assert_eq!(contents.manifest_json, r#"{"schema_version":1}"#);
        assert_eq!(contents.files.len(), 2);
        assert!(contents.files.contains_key("SKILL.md"));
        assert!(contents.files.contains_key("references/REFERENCE.md"));

        fs::write(root.join("run.py"), "print('not allowed')")
            .expect("negative fixture should be written");
        assert_eq!(
            reader.read_directory(&root),
            Err(SkillPackageDirectoryFailure::UnsupportedEntry),
            "executable files must be rejected before Domain import"
        );
        fs::remove_dir_all(&root).expect("test package directory should be removed");
    }

    #[test]
    fn reader_rejects_a_manifest_outside_the_package_root() {
        let root = unique_directory();
        fs::create_dir_all(root.join("metadata"))
            .expect("test package directory should be created");
        fs::write(root.join("SKILL.md"), "# Skill")
            .expect("Skill document fixture should be written");
        fs::write(root.join("metadata/manifest.json"), r#"{"schema_version":1}"#)
            .expect("nested manifest fixture should be written");

        let reader = FileSystemSkillPackageDirectoryReader;
        assert_eq!(
            reader.read_directory(&root),
            Err(SkillPackageDirectoryFailure::UnsupportedEntry)
        );
        fs::remove_dir_all(&root).expect("test package directory should be removed");
    }
}
