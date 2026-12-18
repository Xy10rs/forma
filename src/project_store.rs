//! Project, recovery and preferences files. All paths are chosen by the caller.
//!
//! Writes use a private temporary file in the destination directory and replace
//! the destination only after the complete file has been flushed. Recovery and
//! preferences create their parent directories with private permissions.

use crate::model::Project;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

pub const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;
const MAX_RECENT_FILES: usize = 10;
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

fn parent_directory(path: &Path) -> &Path {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

fn file_error(action: &str, path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {} • {error}", crate::i18n::tr(action), path.display())
}

fn size_error(path: &Path) -> String {
    format!(
        "File is larger than the 32 MiB limit: {}. Reduce embedded images or split the project.",
        path.display()
    )
}

fn check_size(path: &Path, bytes: u64) -> Result<(), String> {
    if bytes > MAX_FILE_BYTES {
        Err(size_error(path))
    } else {
        Ok(())
    }
}

/// Reading an explicitly selected symlink is allowed; writes never follow one.
fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    // Inspect before opening too: opening a FIFO can otherwise block forever.
    let before_open = fs::metadata(path).map_err(|e| file_error("Cannot inspect file", path, e))?;
    if !before_open.is_file() {
        return Err(format!("Path is not a regular file: {}", path.display()));
    }
    check_size(path, before_open.len())?;
    let file = File::open(path).map_err(|e| file_error("Cannot open file", path, e))?;
    let metadata = file
        .metadata()
        .map_err(|e| file_error("Cannot inspect file", path, e))?;
    if !metadata.is_file() {
        return Err(format!("Path is not a regular file: {}", path.display()));
    }
    check_size(path, metadata.len())?;
    let mut data = Vec::new();
    // The second bound also covers files that grow after the metadata check.
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut data)
        .map_err(|e| file_error("Cannot read file", path, e))?;
    check_size(path, data.len() as u64)?;
    Ok(data)
}

fn check_destination(path: &Path) -> Result<bool, String> {
    if path.file_name().is_none() {
        return Err(format!("A file name is required: {}", path.display()));
    }
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(format!(
            "Refusing to replace a symbolic link: {}. Choose the actual file or another name.",
            path.display()
        )),
        Ok(metadata) if !metadata.is_file() => {
            Err(format!("Path is not a regular file: {}", path.display()))
        }
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(file_error("Cannot inspect destination", path, error)),
    }
}

struct TemporaryFile {
    path: PathBuf,
    file: File,
}

impl TemporaryFile {
    fn create(parent: &Path) -> Result<Self, String> {
        for _ in 0..32 {
            let counter = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let path = parent.join(format!(
                ".forma-save-{}-{stamp}-{counter}.tmp",
                std::process::id()
            ));
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path)
            {
                Ok(file) => return Ok(Self { path, file }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(file_error("Cannot create temporary file", &path, error));
                }
            }
        }
        Err(format!(
            "Cannot choose a unique temporary file in {}",
            parent.display()
        ))
    }
}

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn atomic_write(path: &Path, data: &[u8]) -> Result<(), String> {
    check_size(path, data.len() as u64)?;
    check_destination(path)?;
    let parent = parent_directory(path);
    let mut temporary = TemporaryFile::create(parent)?;
    temporary
        .file
        .write_all(data)
        .and_then(|_| temporary.file.sync_all())
        .map_err(|e| file_error("Cannot write temporary file", path, e))?;
    // Recheck after writing, so a destination changed to a symlink is rejected.
    check_destination(path)?;
    fs::rename(&temporary.path, path)
        .map_err(|e| file_error("Cannot replace destination", path, e))?;
    // Replacement has committed. Some filesystems do not support directory
    // fsync; do not report a failed save after successfully replacing the file.
    if let Ok(directory) = File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}

fn serialize<T: Serialize>(value: &T, path: &Path) -> Result<Vec<u8>, String> {
    let data =
        serde_json::to_vec_pretty(value).map_err(|e| file_error("Cannot encode JSON", path, e))?;
    check_size(path, data.len() as u64)?;
    Ok(data)
}

fn prepare_private_directory(path: &Path) -> Result<(), String> {
    let parent = parent_directory(path);
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(parent)
        .map_err(|e| file_error("Cannot create storage directory", parent, e))
}

/// Manual saves should pass `true`; export and autosave should pass `false`.
/// The backup retains the previous file's exact bytes as `name.json.bak`.
pub fn save_project(project: &Project, path: &Path, make_backup: bool) -> Result<(), String> {
    // Validate the new size before changing either the project or its backup.
    let data = serialize(project, path)?;
    // Never commit a project which this version could not open again.
    Project::parse(std::str::from_utf8(&data).map_err(|e| e.to_string())?)
        .map_err(|e| file_error("Cannot save invalid project", path, e))?;
    if check_destination(path)? && make_backup {
        let previous = read_bytes(path)?;
        let mut backup_name = path.file_name().unwrap().to_os_string();
        backup_name.push(".bak");
        atomic_write(&path.with_file_name(backup_name), &previous)?;
    }
    atomic_write(path, &data)
}

pub fn read_project(path: &Path) -> Result<Project, String> {
    let data = read_bytes(path)?;
    let text = std::str::from_utf8(&data)
        .map_err(|e| file_error("Project is not valid UTF-8", path, e))?;
    Project::parse(text).map_err(|e| file_error("Cannot read project", path, e))
}

#[derive(Clone, Debug, Serialize)]
pub struct Recovery {
    pub project: Project,
    pub original_path: Option<PathBuf>,
    pub timestamp: u64,
}

#[derive(Deserialize)]
struct RecoveryDocument {
    project: serde_json::Value,
    original_path: Option<PathBuf>,
    timestamp: u64,
}

pub fn write_recovery(
    path: &Path,
    project: &Project,
    original_path: Option<&Path>,
) -> Result<(), String> {
    let recovery = Recovery {
        project: project.clone(),
        original_path: original_path.map(Path::to_path_buf),
        timestamp: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| format!("Cannot read system time: {e}"))?
            .as_secs(),
    };
    // The envelope, including path and timestamp, counts toward the size limit.
    let data = serialize(&recovery, path)?;
    prepare_private_directory(path)?;
    atomic_write(path, &data)
}

pub fn read_recovery(path: &Path) -> Result<Option<Recovery>, String> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(file_error("Cannot inspect recovery file", path, error)),
        Ok(_) => {}
    }
    let document: RecoveryDocument = serde_json::from_slice(&read_bytes(path)?)
        .map_err(|e| file_error("Cannot read recovery file", path, e))?;
    // Use the same validation and migration as an ordinary opened project.
    let project = Project::parse(&document.project.to_string())
        .map_err(|e| file_error("Cannot read recovered project", path, e))?;
    Ok(Some(Recovery {
        project,
        original_path: document.original_path,
        timestamp: document.timestamp,
    }))
}

pub fn remove_recovery(path: &Path) -> Result<(), String> {
    if !check_destination(path)? {
        return Ok(());
    }
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(file_error("Cannot remove recovery file", path, error)),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Preferences {
    pub language: String,
    pub theme: String,
    pub recent_files: Vec<PathBuf>,
    pub last_directory: Option<PathBuf>,
    /// Consumed before automatic onboarding opens, even if it is not completed.
    /// A legacy preferences file is evidence of an earlier application launch.
    #[serde(default = "previous_launch")]
    pub onboarding_first_launch_seen: bool,
    pub onboarding_language_chosen: bool,
    pub onboarding_tour_seen: bool,
}

fn previous_launch() -> bool {
    true
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            language: "en".into(),
            theme: "dark".into(),
            recent_files: Vec::new(),
            last_directory: None,
            onboarding_first_launch_seen: false,
            onboarding_language_chosen: false,
            onboarding_tour_seen: false,
        }
    }
}

impl Preferences {
    fn normalize(&mut self) {
        if !matches!(self.language.as_str(), "en" | "ru") {
            self.language = "en".into();
        }
        if !matches!(self.theme.as_str(), "system" | "dark" | "light") {
            self.theme = "dark".into();
        }
        let mut unique = Vec::new();
        for path in self.recent_files.drain(..) {
            if !path.as_os_str().is_empty() && !unique.contains(&path) {
                unique.push(path);
                if unique.len() == MAX_RECENT_FILES {
                    break;
                }
            }
        }
        self.recent_files = unique;
        if self
            .last_directory
            .as_ref()
            .is_some_and(|path| path.as_os_str().is_empty())
        {
            self.last_directory = None;
        }
    }

    pub fn remember(&mut self, path: &Path) {
        if path.as_os_str().is_empty() {
            return;
        }
        let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        self.recent_files.retain(|previous| previous != &path);
        self.last_directory = path.parent().map(Path::to_path_buf);
        self.recent_files.insert(0, path);
        self.normalize();
    }
}

/// Missing, unreadable or malformed settings use safe defaults. An existing
/// settings path still records prior use, so corruption cannot repeat a tour.
pub fn read_preferences(path: &Path) -> Preferences {
    let mut preferences = read_bytes(path)
        .ok()
        .and_then(|data| serde_json::from_slice::<Preferences>(&data).ok())
        .unwrap_or_else(|| Preferences {
            onboarding_first_launch_seen: fs::symlink_metadata(path)
                .map_or_else(|error| error.kind() != io::ErrorKind::NotFound, |_| true),
            ..Preferences::default()
        });
    preferences.normalize();
    preferences
}

pub fn write_preferences(path: &Path, preferences: &Preferences) -> Result<(), String> {
    let mut preferences = preferences.clone();
    preferences.normalize();
    let data = serialize(&preferences, path)?;
    prepare_private_directory(path)?;
    atomic_write(path, &data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    struct TestDirectory(PathBuf);
    impl TestDirectory {
        fn new() -> Self {
            let counter = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "forma storage {}-{stamp}-{counter}",
                std::process::id()
            ));
            fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
            Self(path)
        }

        fn assert_no_temporary_files(&self) {
            assert!(fs::read_dir(&self.0).unwrap().all(|entry| {
                !entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".forma-save-")
            }));
        }
    }
    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn manual_backup_retains_previous_bytes_and_autosave_does_not_change_it() {
        let directory = TestDirectory::new();
        let path = directory.0.join("my project.json");
        let backup = directory.0.join("my project.json.bak");
        let mut project = Project::new(1, true);
        save_project(&project, &path, true).unwrap();
        let previous = fs::read(&path).unwrap();
        assert!(!backup.exists());
        project.name = "Second revision".into();
        save_project(&project, &path, true).unwrap();
        assert_eq!(fs::read(&backup).unwrap(), previous);
        assert_eq!(read_project(&path).unwrap(), project);
        project.name = "Autosaved revision".into();
        save_project(&project, &path, false).unwrap();
        assert_eq!(fs::read(&backup).unwrap(), previous);
        assert_eq!(read_project(&path).unwrap(), project);
        for file in [&path, &backup] {
            assert_eq!(
                fs::metadata(file).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        directory.assert_no_temporary_files();
    }

    #[test]
    fn backup_failure_preserves_existing_project_and_rejects_symlinks() {
        let directory = TestDirectory::new();
        let path = directory.0.join("project.json");
        let backup = directory.0.join("project.json.bak");
        let sentinel = directory.0.join("untouched.txt");
        let mut project = Project::new(1, true);
        save_project(&project, &path, false).unwrap();
        let previous = fs::read(&path).unwrap();
        fs::write(&sentinel, b"private sentinel").unwrap();
        symlink(&sentinel, &backup).unwrap();
        project.name = "Should not replace the original".into();
        assert!(
            save_project(&project, &path, true)
                .unwrap_err()
                .contains("symbolic link")
        );
        assert_eq!(fs::read(&path).unwrap(), previous);
        assert_eq!(fs::read(&sentinel).unwrap(), b"private sentinel");
        let link = directory.0.join("linked-project.json");
        symlink(&path, &link).unwrap();
        assert!(save_project(&project, &link, false).is_err());
        assert_eq!(fs::read(&path).unwrap(), previous);
        directory.assert_no_temporary_files();
    }

    #[test]
    fn oversized_reads_and_writes_are_rejected_before_replacing_data() {
        let directory = TestDirectory::new();
        let oversized = directory.0.join("oversized.json");
        File::create(&oversized)
            .unwrap()
            .set_len(MAX_FILE_BYTES + 1)
            .unwrap();
        assert!(read_project(&oversized).unwrap_err().contains("32 MiB"));
        let path = directory.0.join("project.json");
        let recovery_path = directory.0.join("recovery.json");
        let mut project = Project::new(1, true);
        save_project(&project, &path, true).unwrap();
        write_recovery(&recovery_path, &project, Some(&path)).unwrap();
        let previous = fs::read(&path).unwrap();
        let previous_recovery = fs::read(&recovery_path).unwrap();
        project.name = "x".repeat(MAX_FILE_BYTES as usize);
        assert!(
            save_project(&project, &path, true)
                .unwrap_err()
                .contains("32 MiB")
        );
        assert_eq!(fs::read(&path).unwrap(), previous);
        assert!(!directory.0.join("project.json.bak").exists());
        // An exactly-sized project fits, but its recovery envelope must not
        // silently produce a larger file that the reader could never open.
        project.name.clear();
        let overhead = serialize(&project, &path).unwrap().len();
        project.name = "x".repeat(MAX_FILE_BYTES as usize - overhead);
        assert_eq!(
            serialize(&project, &path).unwrap().len(),
            MAX_FILE_BYTES as usize
        );
        assert!(
            write_recovery(&recovery_path, &project, Some(&path))
                .unwrap_err()
                .contains("32 MiB")
        );
        assert_eq!(fs::read(&recovery_path).unwrap(), previous_recovery);
        directory.assert_no_temporary_files();
    }

    #[test]
    fn recovery_roundtrip_uses_project_validation_and_removal_is_idempotent() {
        let directory = TestDirectory::new();
        let path = directory.0.join("private/recovery.json");
        let original = directory.0.join("original project.json");
        let project = Project::new(1, true);
        assert!(read_recovery(&path).unwrap().is_none());
        write_recovery(&path, &project, Some(&original)).unwrap();
        let restored = read_recovery(&path).unwrap().unwrap();
        assert_eq!(restored.project, project);
        assert_eq!(restored.original_path.as_deref(), Some(original.as_path()));
        assert!(restored.timestamp > 0);
        let mut malformed: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        malformed["project"]["version"] = 255.into();
        fs::write(&path, serde_json::to_vec(&malformed).unwrap()).unwrap();
        assert!(read_recovery(&path).is_err());
        remove_recovery(&path).unwrap();
        remove_recovery(&path).unwrap();
        assert!(read_recovery(&path).unwrap().is_none());
    }

    #[test]
    fn preferences_keep_ten_recent_files_and_recover_from_corruption() {
        let directory = TestDirectory::new();
        let path = directory.0.join("config/preferences.json");
        let mut preferences = Preferences::default();
        assert_eq!(read_preferences(&path), preferences);
        preferences.language = "ru".into();
        preferences.theme = "system".into();
        for index in 0..12 {
            preferences.remember(&directory.0.join(format!("project-{index}.json")));
        }
        assert_eq!(preferences.recent_files.len(), 10);
        let remembered = directory.0.join("project-4.json");
        preferences.remember(&remembered);
        assert_eq!(preferences.recent_files.first(), Some(&remembered));
        assert_eq!(preferences.recent_files.len(), 10);
        assert_eq!(
            preferences.last_directory.as_deref(),
            Some(directory.0.as_path())
        );
        write_preferences(&path, &preferences).unwrap();
        assert_eq!(read_preferences(&path), preferences);
        fs::write(&path, b"{broken json").unwrap();
        assert_eq!(
            read_preferences(&path),
            Preferences {
                onboarding_first_launch_seen: true,
                ..Preferences::default()
            }
        );
        fs::write(
            &path,
            br#"{"language":"bad","theme":"bad","recent_files":["a","a",""]}"#,
        )
        .unwrap();
        let normalized = read_preferences(&path);
        assert_eq!(normalized.language, "en");
        assert_eq!(normalized.theme, "dark");
        assert_eq!(normalized.recent_files, vec![PathBuf::from("a")]);
    }

    #[test]
    fn legacy_preferences_do_not_repeat_onboarding_and_preserve_existing_settings() {
        let directory = TestDirectory::new();
        let path = directory.0.join("preferences.json");
        let recent = directory.0.join("Existing project.json");
        let legacy = serde_json::json!({
            "language": "ru",
            "theme": "light",
            "recent_files": [recent],
            "last_directory": directory.0,
        });
        fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();
        let mut preferences = read_preferences(&path);
        assert_eq!(preferences.language, "ru");
        assert_eq!(preferences.theme, "light");
        assert_eq!(preferences.recent_files, vec![recent]);
        assert_eq!(preferences.last_directory.as_ref(), Some(&directory.0));
        assert!(preferences.onboarding_first_launch_seen);
        assert!(!preferences.onboarding_language_chosen);
        assert!(!preferences.onboarding_tour_seen);

        // Migration preserves prior launches without requiring a language or
        // tour completion flag introduced by a later application version.
        write_preferences(&path, &preferences).unwrap();
        let interrupted = read_preferences(&path);
        assert!(interrupted.onboarding_first_launch_seen);
        assert!(!interrupted.onboarding_language_chosen);
        assert!(!interrupted.onboarding_tour_seen);
        assert_eq!(interrupted, preferences);

        preferences.onboarding_language_chosen = true;
        write_preferences(&path, &preferences).unwrap();
        assert_eq!(read_preferences(&path), preferences);
        assert!(!read_preferences(&path).onboarding_tour_seen);
    }

    #[test]
    fn onboarding_preferences_roundtrip_independently_and_survive_recent_updates() {
        let directory = TestDirectory::new();
        let path = directory.0.join("config/preferences.json");
        for first_launch_seen in [false, true] {
            for (language_chosen, tour_seen) in
                [(false, false), (true, false), (false, true), (true, true)]
            {
                let mut preferences = Preferences {
                    language: "ru".into(),
                    theme: "system".into(),
                    onboarding_first_launch_seen: first_launch_seen,
                    onboarding_language_chosen: language_chosen,
                    onboarding_tour_seen: tour_seen,
                    ..Preferences::default()
                };
                preferences.remember(&directory.0.join("Saved project.json"));
                write_preferences(&path, &preferences).unwrap();
                let mut reloaded = read_preferences(&path);
                assert_eq!(reloaded, preferences);
                reloaded.remember(&directory.0.join("Another project.json"));
                write_preferences(&path, &reloaded).unwrap();
                let reloaded = read_preferences(&path);
                assert_eq!(reloaded.onboarding_first_launch_seen, first_launch_seen);
                assert_eq!(reloaded.onboarding_language_chosen, language_chosen);
                assert_eq!(reloaded.onboarding_tour_seen, tour_seen);
                assert_eq!(reloaded.language, "ru");
                assert_eq!(reloaded.theme, "system");
            }
        }
        directory.assert_no_temporary_files();
    }

    #[test]
    fn failed_onboarding_save_preserves_existing_preferences() {
        let directory = TestDirectory::new();
        let path = directory.0.join("preferences.json");
        let original = Preferences::default();
        write_preferences(&path, &original).unwrap();
        let previous = fs::read(&path).unwrap();
        let link = directory.0.join("linked-preferences.json");
        symlink(&path, &link).unwrap();
        let changed = Preferences {
            language: "ru".into(),
            onboarding_first_launch_seen: true,
            onboarding_language_chosen: true,
            onboarding_tour_seen: true,
            ..original.clone()
        };
        assert!(write_preferences(&link, &changed).is_err());
        assert_eq!(fs::read(&path).unwrap(), previous);
        assert_eq!(read_preferences(&path), original);
        directory.assert_no_temporary_files();
    }

    #[test]
    fn invalid_project_cannot_replace_valid_saved_work() {
        let directory = TestDirectory::new();
        let path = directory.0.join("project.json");
        let mut project = Project::new(1, true);
        save_project(&project, &path, true).unwrap();
        let original = fs::read(&path).unwrap();
        project.language = "invalid".into();
        assert!(save_project(&project, &path, true).is_err());
        assert_eq!(fs::read(&path).unwrap(), original);
        assert!(!directory.0.join("project.json.bak").exists());
    }
}
