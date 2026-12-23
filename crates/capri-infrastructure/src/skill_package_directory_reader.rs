//! Bounded filesystem adapter for user-selected, declarative Skill packages.
#![forbid(unsafe_code)]

use capri_application::skills::{
    SkillPackageDirectoryContents, SkillPackageDirectoryFailure, SkillPackageDirectoryReader,
};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path};

#[cfg(unix)]
use rustix::fs::{Dir, Mode, OFlags, openat};
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;

#[cfg(windows)]
use std::fs::OpenOptions;
#[cfg(windows)]
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
#[cfg(windows)]
use std::path::{PathBuf, Prefix};

const MAX_IMPORT_ENTRIES: usize = 128;
const MAX_IMPORT_FILES: usize = 32;
const MAX_IMPORT_FILE_BYTES: usize = 64 * 1024;
const MAX_IMPORT_MANIFEST_BYTES: usize = 16 * 1024;
const MAX_IMPORT_TOTAL_BYTES: usize = 256 * 1024;

#[derive(Debug, Default, Clone, Copy)]
pub struct FileSystemSkillPackageDirectoryReader;

#[cfg(unix)]
fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

#[cfg(windows)]
fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(any(unix, windows)))]
fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

fn validate_directory_handle(file: &File) -> Result<(), SkillPackageDirectoryFailure> {
    let metadata = file
        .metadata()
        .map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
    if !metadata.is_dir() || is_reparse_point(&metadata) {
        return Err(SkillPackageDirectoryFailure::InvalidRoot);
    }
    Ok(())
}

fn validate_regular_file_handle(file: &File) -> Result<fs::Metadata, SkillPackageDirectoryFailure> {
    let metadata = file
        .metadata()
        .map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
    if !metadata.is_file() || is_reparse_point(&metadata) {
        return Err(SkillPackageDirectoryFailure::UnsupportedEntry);
    }
    Ok(metadata)
}

#[cfg(unix)]
fn open_directory_candidate(
    parent: &File,
    name: &OsStr,
) -> Result<Option<File>, SkillPackageDirectoryFailure> {
    let flags =
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::DIRECTORY | OFlags::NONBLOCK;
    match openat(parent, name, flags, Mode::empty()) {
        Ok(handle) => {
            let directory = File::from(handle);
            validate_directory_handle(&directory)
                .map_err(|_| SkillPackageDirectoryFailure::UnsupportedEntry)?;
            Ok(Some(directory))
        }
        Err(error) if error == rustix::io::Errno::NOTDIR => Ok(None),
        Err(error) if error == rustix::io::Errno::LOOP => {
            Err(SkillPackageDirectoryFailure::UnsupportedEntry)
        }
        Err(_) => Err(SkillPackageDirectoryFailure::IoUnavailable),
    }
}

#[cfg(windows)]
fn open_directory_candidate(
    parent: &File,
    name: &OsStr,
) -> Result<Option<File>, SkillPackageDirectoryFailure> {
    let mut options = fs_at::OpenOptions::default();
    let directory = match options
        .read(true)
        .follow(false)
        .open_dir_at(parent, Path::new(name))
    {
        Ok(directory) => directory,
        Err(_) => return Ok(None),
    };
    let metadata = directory
        .metadata()
        .map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
    if is_reparse_point(&metadata) {
        return Err(SkillPackageDirectoryFailure::UnsupportedEntry);
    }
    if metadata.is_dir() {
        Ok(Some(directory))
    } else if metadata.is_file() {
        Ok(None)
    } else {
        Err(SkillPackageDirectoryFailure::UnsupportedEntry)
    }
}

#[cfg(not(any(unix, windows)))]
fn open_directory_candidate(
    _parent: &File,
    _name: &OsStr,
) -> Result<Option<File>, SkillPackageDirectoryFailure> {
    Err(SkillPackageDirectoryFailure::UnsupportedEntry)
}

#[cfg(unix)]
fn open_regular_file_at(parent: &File, name: &OsStr) -> Result<File, SkillPackageDirectoryFailure> {
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let handle = openat(parent, name, flags, Mode::empty()).map_err(|error| {
        if error == rustix::io::Errno::LOOP {
            SkillPackageDirectoryFailure::UnsupportedEntry
        } else {
            SkillPackageDirectoryFailure::IoUnavailable
        }
    })?;
    let file = File::from(handle);
    validate_regular_file_handle(&file)?;
    Ok(file)
}

#[cfg(windows)]
fn open_regular_file_at(parent: &File, name: &OsStr) -> Result<File, SkillPackageDirectoryFailure> {
    let mut options = fs_at::OpenOptions::default();
    let file = options
        .read(true)
        .follow(false)
        .open_at(parent, Path::new(name))
        .map_err(|_| SkillPackageDirectoryFailure::UnsupportedEntry)?;
    validate_regular_file_handle(&file)?;
    Ok(file)
}

#[cfg(not(any(unix, windows)))]
fn open_regular_file_at(
    _parent: &File,
    _name: &OsStr,
) -> Result<File, SkillPackageDirectoryFailure> {
    Err(SkillPackageDirectoryFailure::UnsupportedEntry)
}

#[cfg(unix)]
fn open_absolute_directory(path: &Path) -> Result<File, SkillPackageDirectoryFailure> {
    if !path.is_absolute() {
        return Err(SkillPackageDirectoryFailure::InvalidRoot);
    }
    let mut components = path.components();
    if !matches!(components.next(), Some(Component::RootDir)) {
        return Err(SkillPackageDirectoryFailure::InvalidRoot);
    }

    let mut current = File::open("/").map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?;
    for component in components {
        match component {
            Component::Normal(name) => {
                current = open_directory_candidate(&current, name)
                    .map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?
                    .ok_or(SkillPackageDirectoryFailure::InvalidRoot)?;
            }
            _ => return Err(SkillPackageDirectoryFailure::InvalidRoot),
        }
    }
    validate_directory_handle(&current).map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?;
    Ok(current)
}

#[cfg(windows)]
fn open_absolute_directory(path: &Path) -> Result<File, SkillPackageDirectoryFailure> {
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

    if !path.is_absolute() {
        return Err(SkillPackageDirectoryFailure::InvalidRoot);
    }
    let mut components = path.components();
    let prefix = match components.next() {
        Some(Component::Prefix(prefix)) => prefix,
        _ => return Err(SkillPackageDirectoryFailure::InvalidRoot),
    };
    match prefix.kind() {
        Prefix::Disk(_)
        | Prefix::VerbatimDisk(_)
        | Prefix::UNC(_, _)
        | Prefix::VerbatimUNC(_, _) => {}
        _ => return Err(SkillPackageDirectoryFailure::InvalidRoot),
    }
    if !matches!(components.next(), Some(Component::RootDir)) {
        return Err(SkillPackageDirectoryFailure::InvalidRoot);
    }

    let mut root_name = prefix.as_os_str().to_os_string();
    root_name.push("\\");
    let mut options = OpenOptions::new();
    let mut current = options
        .read(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(PathBuf::from(root_name))
        .map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?;
    validate_directory_handle(&current).map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?;

    for component in components {
        match component {
            Component::Normal(name) => {
                current = open_directory_candidate(&current, name)
                    .map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?
                    .ok_or(SkillPackageDirectoryFailure::InvalidRoot)?;
            }
            _ => return Err(SkillPackageDirectoryFailure::InvalidRoot),
        }
    }
    validate_directory_handle(&current).map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?;
    Ok(current)
}

#[cfg(not(any(unix, windows)))]
fn open_absolute_directory(_path: &Path) -> Result<File, SkillPackageDirectoryFailure> {
    Err(SkillPackageDirectoryFailure::InvalidRoot)
}

/// Resolve only the selected directory's parent. The final directory entry is
/// opened relative to that parent handle with no-follow semantics.
fn open_selected_root(selected_root: &Path) -> Result<File, SkillPackageDirectoryFailure> {
    let absolute = if selected_root.is_absolute() {
        selected_root.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?
            .join(selected_root)
    };
    let parent_path = absolute
        .parent()
        .ok_or(SkillPackageDirectoryFailure::InvalidRoot)?;
    let final_name = absolute
        .file_name()
        .ok_or(SkillPackageDirectoryFailure::InvalidRoot)?;
    if final_name.to_string_lossy().contains(':') {
        return Err(SkillPackageDirectoryFailure::InvalidRoot);
    }
    let canonical_parent =
        fs::canonicalize(parent_path).map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?;
    let parent = open_absolute_directory(&canonical_parent)?;
    let root = open_directory_candidate(&parent, final_name)
        .map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?
        .ok_or(SkillPackageDirectoryFailure::InvalidRoot)?;
    validate_directory_handle(&root).map_err(|_| SkillPackageDirectoryFailure::InvalidRoot)?;
    Ok(root)
}

fn validate_entry_name(name: &OsStr) -> Result<String, SkillPackageDirectoryFailure> {
    let name = name
        .to_str()
        .ok_or(SkillPackageDirectoryFailure::UnsupportedEntry)?;
    if name.is_empty() || name.contains(':') {
        return Err(SkillPackageDirectoryFailure::PathEscapesRoot);
    }
    let mut components = Path::new(name).components();
    if !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
        return Err(SkillPackageDirectoryFailure::PathEscapesRoot);
    }
    Ok(name.to_owned())
}

#[cfg(unix)]
fn read_names(
    directory: &File,
    maximum_entries: usize,
) -> Result<Vec<OsString>, SkillPackageDirectoryFailure> {
    let mut stream =
        Dir::read_from(directory).map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
    let mut names = Vec::new();
    for entry in &mut stream {
        let entry = entry.map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
        let name = OsStr::from_bytes(entry.file_name().to_bytes());
        if name == OsStr::new(".") || name == OsStr::new("..") {
            continue;
        }
        if names.len() >= maximum_entries {
            return Err(SkillPackageDirectoryFailure::PackageTooLarge);
        }
        names.push(name.to_os_string());
    }
    Ok(names)
}

#[cfg(windows)]
fn read_names(
    directory: &mut File,
    maximum_entries: usize,
) -> Result<Vec<OsString>, SkillPackageDirectoryFailure> {
    let mut stream =
        fs_at::read_dir(directory).map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
    let mut names = Vec::new();
    for entry in &mut stream {
        let entry = entry.map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;
        let name = entry.name();
        if name == OsStr::new(".") || name == OsStr::new("..") {
            continue;
        }
        if names.len() >= maximum_entries {
            return Err(SkillPackageDirectoryFailure::PackageTooLarge);
        }
        names.push(name.to_os_string());
    }
    Ok(names)
}

#[cfg(not(any(unix, windows)))]
fn read_names(
    _directory: &File,
    _maximum_entries: usize,
) -> Result<Vec<OsString>, SkillPackageDirectoryFailure> {
    Err(SkillPackageDirectoryFailure::IoUnavailable)
}

fn read_text_file(
    file: &mut File,
    maximum_bytes: usize,
) -> Result<String, SkillPackageDirectoryFailure> {
    let before = validate_regular_file_handle(file)?;
    if before.len() > maximum_bytes as u64 {
        return Err(SkillPackageDirectoryFailure::PackageTooLarge);
    }
    let mut limited = (&mut *file).take(maximum_bytes as u64 + 1);
    let mut bytes = Vec::with_capacity(maximum_bytes.min(8 * 1024));
    limited
        .read_to_end(&mut bytes)
        .map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?;

    if bytes.len() > maximum_bytes {
        return Err(SkillPackageDirectoryFailure::PackageTooLarge);
    }
    let after = validate_regular_file_handle(file)?;
    if before.len() != after.len() {
        return Err(SkillPackageDirectoryFailure::IoUnavailable);
    }
    String::from_utf8(bytes).map_err(|_| SkillPackageDirectoryFailure::InvalidUtf8)
}

struct PendingDirectory {
    handle: File,
    relative_components: Vec<String>,
}

impl SkillPackageDirectoryReader for FileSystemSkillPackageDirectoryReader {
    fn read_directory(
        &self,
        selected_root: &Path,
    ) -> Result<SkillPackageDirectoryContents, SkillPackageDirectoryFailure> {
        let root = open_selected_root(selected_root)?;
        let mut pending_directories = vec![PendingDirectory {
            handle: root,
            relative_components: Vec::new(),
        }];
        let mut manifest_json = None;
        let mut files = BTreeMap::new();
        let mut total_bytes = 0usize;
        let mut visited_entries = 0usize;

        while let Some(mut directory) = pending_directories.pop() {
            #[cfg(unix)]
            let names = read_names(
                &directory.handle,
                MAX_IMPORT_ENTRIES.saturating_sub(visited_entries),
            )?;
            #[cfg(windows)]
            let names = read_names(
                &mut directory.handle,
                MAX_IMPORT_ENTRIES.saturating_sub(visited_entries),
            )?;
            #[cfg(not(any(unix, windows)))]
            let names = read_names(
                &directory.handle,
                MAX_IMPORT_ENTRIES.saturating_sub(visited_entries),
            )?;

            for entry_name in names {
                visited_entries += 1;
                if visited_entries > MAX_IMPORT_ENTRIES {
                    return Err(SkillPackageDirectoryFailure::PackageTooLarge);
                }
                let name = validate_entry_name(&entry_name)?;
                if let Some(child_directory) =
                    open_directory_candidate(&directory.handle, entry_name.as_os_str())?
                {
                    let mut relative_components = directory.relative_components.clone();
                    relative_components.push(name);
                    pending_directories.push(PendingDirectory {
                        handle: child_directory,
                        relative_components,
                    });
                    continue;
                }

                let mut file = open_regular_file_at(&directory.handle, entry_name.as_os_str())?;
                let mut parts = directory.relative_components.clone();
                parts.push(name);
                let relative_name = parts.join("/");
                let file_bytes = usize::try_from(
                    file.metadata()
                        .map_err(|_| SkillPackageDirectoryFailure::IoUnavailable)?
                        .len(),
                )
                .map_err(|_| SkillPackageDirectoryFailure::PackageTooLarge)?;

                if relative_name == "manifest.json" {
                    if file_bytes == 0
                        || file_bytes > MAX_IMPORT_MANIFEST_BYTES
                        || manifest_json.is_some()
                    {
                        return Err(SkillPackageDirectoryFailure::MissingManifest);
                    }
                    let contents = read_text_file(&mut file, MAX_IMPORT_MANIFEST_BYTES)?;
                    total_bytes = total_bytes.saturating_add(contents.len());
                    if total_bytes > MAX_IMPORT_TOTAL_BYTES {
                        return Err(SkillPackageDirectoryFailure::PackageTooLarge);
                    }
                    manifest_json = Some(contents);
                    continue;
                }

                let allowed_markdown = relative_name == "SKILL.md"
                    || relative_name == "README.md"
                    || (relative_name.starts_with("references/") && relative_name.ends_with(".md"));
                if !allowed_markdown {
                    return Err(SkillPackageDirectoryFailure::UnsupportedEntry);
                }
                if files.len() >= MAX_IMPORT_FILES || file_bytes > MAX_IMPORT_FILE_BYTES {
                    return Err(SkillPackageDirectoryFailure::PackageTooLarge);
                }
                let contents = read_text_file(&mut file, MAX_IMPORT_FILE_BYTES)?;
                total_bytes = total_bytes.saturating_add(contents.len());
                if total_bytes > MAX_IMPORT_TOTAL_BYTES {
                    return Err(SkillPackageDirectoryFailure::PackageTooLarge);
                }
                if files.insert(relative_name, contents).is_some() {
                    return Err(SkillPackageDirectoryFailure::UnsupportedEntry);
                }
            }
        }

        let manifest_json = manifest_json.ok_or(SkillPackageDirectoryFailure::MissingManifest)?;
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

    fn write_valid_package(root: &Path) {
        fs::create_dir_all(root).expect("test package directory should be created");
        fs::write(root.join("manifest.json"), r#"{"schema_version":1}"#)
            .expect("manifest fixture should be written");
        fs::write(root.join("SKILL.md"), "# Original Skill")
            .expect("Skill document fixture should be written");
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
        fs::write(
            root.join("metadata/manifest.json"),
            r#"{"schema_version":1}"#,
        )
        .expect("nested manifest fixture should be written");

        assert_eq!(
            FileSystemSkillPackageDirectoryReader.read_directory(&root),
            Err(SkillPackageDirectoryFailure::UnsupportedEntry)
        );
        fs::remove_dir_all(&root).expect("test package directory should be removed");
    }

    #[test]
    fn reader_bounds_directory_enumeration_before_collecting_all_entries() {
        let root = unique_directory();
        write_valid_package(&root);
        for index in 0..(MAX_IMPORT_ENTRIES + 1) {
            fs::create_dir(root.join(format!("extra-{index:03}")))
                .expect("extra directory fixture should be created");
        }

        assert_eq!(
            FileSystemSkillPackageDirectoryReader.read_directory(&root),
            Err(SkillPackageDirectoryFailure::PackageTooLarge),
            "the reader must stop enumeration before retaining an unbounded entry list"
        );
        fs::remove_dir_all(&root).expect("test package directory should be removed");
    }

    #[test]
    fn opened_file_handle_is_not_redirected_when_its_name_is_replaced() {
        let root = unique_directory();
        write_valid_package(&root);
        let directory = open_selected_root(&root).expect("package directory should open");
        let mut skill = open_regular_file_at(&directory, OsStr::new("SKILL.md"))
            .expect("Skill file should open through the directory handle");

        fs::rename(root.join("SKILL.md"), root.join("renamed-SKILL.md"))
            .expect("opened file should be renameable while its handle is retained");
        fs::write(root.join("SKILL.md"), "# Replacement Skill")
            .expect("replacement file should be written");

        assert_eq!(
            read_text_file(&mut skill, MAX_IMPORT_FILE_BYTES)
                .expect("the opened handle should remain readable"),
            "# Original Skill"
        );
        drop(skill);
        drop(directory);
        fs::remove_dir_all(&root).expect("test package directory should be removed");
    }

    #[cfg(unix)]
    #[test]
    fn concurrent_symlink_replacement_never_redirects_package_reads_outside_root() {
        use std::os::unix::fs::symlink;
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        use std::thread;

        let root = unique_directory();
        write_valid_package(&root);
        let outside = root.with_extension("outside-secret");
        fs::write(&outside, "# OUTSIDE SECRET").expect("outside sentinel should be written");

        let stop = Arc::new(AtomicBool::new(false));
        let writer_root = root.clone();
        let writer_outside = outside.clone();
        let writer_stop = Arc::clone(&stop);
        let writer = thread::spawn(move || {
            let original = writer_root.join("SKILL.md");
            let held = writer_root.join("SKILL.held");
            while !writer_stop.load(Ordering::Acquire) {
                if fs::rename(&original, &held).is_ok() {
                    if symlink(&writer_outside, &original).is_ok() {
                        let _ = fs::remove_file(&original);
                    }
                    let _ = fs::rename(&held, &original);
                }
                thread::yield_now();
            }
        });

        let reader = FileSystemSkillPackageDirectoryReader;
        for _ in 0..200 {
            match reader.read_directory(&root) {
                Ok(contents) => {
                    assert_eq!(
                        contents.files.get("SKILL.md").map(String::as_str),
                        Some("# Original Skill"),
                        "reader must return content from the file handle opened under the package root"
                    );
                }
                Err(
                    SkillPackageDirectoryFailure::UnsupportedEntry
                    | SkillPackageDirectoryFailure::IoUnavailable
                    | SkillPackageDirectoryFailure::MissingSkillDocument,
                ) => {}
                Err(error) => panic!("unexpected failure during replacement race: {error:?}"),
            }
        }

        stop.store(true, Ordering::Release);
        writer.join().expect("replacement thread should finish");
        let _ = fs::remove_file(&held);
        assert_eq!(
            reader
                .read_directory(&root)
                .expect("package should be restored after the race")
                .files
                .get("SKILL.md")
                .map(String::as_str),
            Some("# Original Skill")
        );

        fs::remove_dir_all(&root).expect("package directory should be removed");
        fs::remove_file(&outside).expect("outside sentinel should be removed");
    }

    #[cfg(unix)]
    #[test]
    fn reader_rejects_file_and_directory_symlinks_and_fifos_without_blocking() {
        use rustix::fs::{Mode, mkfifoat};

        let root = unique_directory();
        write_valid_package(&root);
        let outside_file = root.with_extension("outside-file");
        let outside_directory = root.with_extension("outside-directory");
        fs::write(&outside_file, "outside").expect("outside file should be written");
        fs::create_dir_all(&outside_directory).expect("outside directory should be created");
        fs::write(outside_directory.join("REFERENCE.md"), "# Outside")
            .expect("outside reference should be written");

        std::os::unix::fs::symlink(&outside_file, root.join("README.md"))
            .expect("file symlink should be created");
        let reader = FileSystemSkillPackageDirectoryReader;
        assert_eq!(
            reader.read_directory(&root),
            Err(SkillPackageDirectoryFailure::UnsupportedEntry)
        );
        fs::remove_file(root.join("README.md")).expect("file symlink should be removed");

        std::os::unix::fs::symlink(&outside_directory, root.join("references"))
            .expect("directory symlink should be created");
        assert_eq!(
            reader.read_directory(&root),
            Err(SkillPackageDirectoryFailure::UnsupportedEntry)
        );
        fs::remove_file(root.join("references")).expect("directory symlink should be removed");

        let directory = open_selected_root(&root).expect("package directory should reopen");
        mkfifoat(&directory, "named-pipe", Mode::RUSR | Mode::WUSR)
            .expect("FIFO fixture should be created");
        assert_eq!(
            reader.read_directory(&root),
            Err(SkillPackageDirectoryFailure::UnsupportedEntry)
        );

        fs::remove_dir_all(&root).expect("package directory should be removed");
        fs::remove_dir_all(&outside_directory).expect("outside directory should be removed");
        fs::remove_file(&outside_file).expect("outside file should be removed");
    }

    #[cfg(unix)]
    #[test]
    fn reader_rejects_a_selected_root_that_is_a_symlink() {
        use std::os::unix::fs::symlink;

        let root = unique_directory();
        let link = root.with_extension("link");
        write_valid_package(&root);
        symlink(&root, &link).expect("selected-root symlink should be created");

        assert_eq!(
            FileSystemSkillPackageDirectoryReader.read_directory(&link),
            Err(SkillPackageDirectoryFailure::InvalidRoot)
        );
        fs::remove_file(&link).expect("selected-root symlink should be removed");
        fs::remove_dir_all(&root).expect("test package directory should be removed");
    }

    #[cfg(windows)]
    fn create_test_junction(link: &Path, target: &Path) -> std::process::Output {
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "$ErrorActionPreference = 'Stop'; New-Item -ItemType Junction -Path $env:CAPRI_TEST_JUNCTION -Target $env:CAPRI_TEST_TARGET | Out-Null",
            ])
            .env("CAPRI_TEST_JUNCTION", link)
            .env("CAPRI_TEST_TARGET", target)
            .output()
            .expect("PowerShell should be available to create a test junction")
    }

    #[cfg(windows)]
    #[test]
    fn reader_rejects_windows_reparse_points() {
        use std::os::windows::fs::symlink_file;
        use std::process::Command;

        let root = unique_directory();
        write_valid_package(&root);
        let outside_file = root.with_extension("outside-file");
        let outside_directory = root.with_extension("outside-directory");
        fs::write(&outside_file, "outside").expect("outside file should be written");
        fs::create_dir_all(&outside_directory).expect("outside directory should be created");
        fs::write(outside_directory.join("REFERENCE.md"), "# Outside")
            .expect("outside reference should be written");

        let reader = FileSystemSkillPackageDirectoryReader;
        match symlink_file(&outside_file, root.join("README.md")) {
            Ok(()) => {
                assert_eq!(
                    reader.read_directory(&root),
                    Err(SkillPackageDirectoryFailure::UnsupportedEntry)
                );
                fs::remove_file(root.join("README.md")).expect("file symlink should be removed");
            }
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
                eprintln!("SKIP file-symlink fixture: Windows runner denied symlink creation");
            }
            Err(error) => panic!("file symlink fixture could not be created: {error}"),
        }

        let junction = root.join("references");
        let output = create_test_junction(&junction, &outside_directory);
        assert!(
            output.status.success(),
            "test junction creation failed: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            reader.read_directory(&root),
            Err(SkillPackageDirectoryFailure::UnsupportedEntry)
        );

        let selected_root_link = root.with_extension("junction");
        let root_output = create_test_junction(&selected_root_link, &outside_directory);
        assert!(
            root_output.status.success(),
            "root junction creation failed: stdout={} stderr={}",
            String::from_utf8_lossy(&root_output.stdout),
            String::from_utf8_lossy(&root_output.stderr)
        );
        assert_eq!(
            reader.read_directory(&selected_root_link),
            Err(SkillPackageDirectoryFailure::InvalidRoot)
        );

        fs::remove_dir(&selected_root_link).expect("root junction should be removed");
        fs::remove_dir(&junction).expect("test junction should be removed");
        fs::remove_dir_all(&root).expect("package directory should be removed");
        fs::remove_dir_all(&outside_directory).expect("outside directory should be removed");
        fs::remove_file(&outside_file).expect("outside file should be removed");
    }
}
