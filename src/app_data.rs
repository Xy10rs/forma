//! Typed application values and private, atomic persistence for generated apps.
//!
//! The project file contains definitions, never a user's runtime records. Data
//! lives in `$XDG_DATA_HOME/forma/apps/<data_id>/data.json` (or the usual
//! `$HOME/.local/share` fallback). Previews use `forma/previews` independently.
//! `FORMA_APP_DATA_DIR` overrides the *forma* base directory for controlled runs;
//! the `apps`/`previews` namespace and stable project identifier still apply.
//!
//! A failed load must be treated as read-only by callers: `memory` is a separate,
//! deliberately nonpersistent mode, not an automatic replacement for bad files.
//! Writes compare the complete bytes observed at open, acquire a private lock,
//! and commit by rename only after syncing a complete replacement. A conflict
//! requires reopening the application, rather than silently losing another
//! instance's changes. The permanent `.data.lock` sidecar uses an OS advisory
//! lock which is released when the file handle closes, including process exit.

use crate::i18n::{format as message, tr};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

pub const MAX_VALUE_BYTES: usize = 1024 * 1024;
pub const MAX_VARIABLES: usize = 256;
pub const MAX_RECORDS: usize = 1000;
pub const MAX_RECORD_TEXT_BYTES: usize = 4096;

// Forma's shipped runtime targets Linux. These Linux open(2) flags prevent a
// substituted final symlink from being followed and a substituted FIFO blocking
// the UI between the metadata check and open. No additional dependency is needed.
const READ_FLAGS: i32 = 0x20000 | 0x800; // O_NOFOLLOW | O_NONBLOCK
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueKind {
    #[default]
    Text,
    Number,
    Boolean,
    List,
    Object,
}

impl ValueKind {
    pub const ALL: [Self; 5] = [
        Self::Text,
        Self::Number,
        Self::Boolean,
        Self::List,
        Self::Object,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "Text",
            Self::Number => "Number",
            Self::Boolean => "Boolean",
            Self::List => "List",
            Self::Object => "Object",
        }
    }

    pub fn default_value(self) -> Value {
        match self {
            Self::Text => Value::String(String::new()),
            Self::Number => Value::from(0),
            Self::Boolean => Value::Bool(false),
            Self::List => Value::Array(Vec::new()),
            Self::Object => Value::Object(Default::default()),
        }
    }

    pub fn accepts(self, value: &Value) -> bool {
        match self {
            Self::Text => value.is_string(),
            Self::Number => value.as_f64().is_some_and(f64::is_finite),
            Self::Boolean => value.is_boolean(),
            Self::List => value.is_array(),
            Self::Object => value.is_object(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Variable {
    pub name: String,
    pub kind: ValueKind,
    pub initial: Value,
    pub persistent: bool,
}

impl Default for Variable {
    fn default() -> Self {
        Self {
            name: "value".into(),
            kind: ValueKind::Text,
            initial: ValueKind::Text.default_value(),
            persistent: false,
        }
    }
}

pub fn valid_variable_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

pub fn validate_data_id(data_id: &str) -> Result<(), String> {
    if (1..=96).contains(&data_id.len())
        && data_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        Ok(())
    } else {
        Err(tr(
            "Application data ID must contain 1–96 ASCII letters, digits, hyphens or underscores.",
        )
        .into())
    }
}

fn unique_id(prefix: &str) -> String {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let next = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{time:x}-{:x}-{next:x}", std::process::id())
}

/// Generate once at project creation, then serialize the ID with the design.
pub fn new_data_id() -> String {
    unique_id("app")
}

struct LimitedBuffer {
    bytes: Vec<u8>,
    exceeded: bool,
}

impl Write for LimitedBuffer {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if data.len() > MAX_VALUE_BYTES.saturating_sub(self.bytes.len()) {
            self.exceeded = true;
            return Err(io::Error::other("application data size limit"));
        }
        self.bytes.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn encode_bounded<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, String> {
    let mut writer = LimitedBuffer {
        bytes: Vec::new(),
        exceeded: false,
    };
    match serde_json::to_writer(&mut writer, value) {
        Ok(()) => Ok(writer.bytes),
        Err(_) if writer.exceeded => Err(tr("Application data exceeds the 1 MiB limit.").into()),
        Err(error) => Err(message(
            "Cannot encode application data: {}",
            &[&error.to_string()],
        )),
    }
}

pub fn validate_definitions(definitions: &[Variable]) -> Result<(), String> {
    if definitions.len() > MAX_VARIABLES {
        return Err(tr("A project supports at most 256 variables.").into());
    }
    let mut names = BTreeSet::new();
    let mut initial = BTreeMap::new();
    for definition in definitions {
        if !valid_variable_name(&definition.name) {
            return Err(message(
                "Invalid variable name: {}. Use a letter or underscore followed by letters, digits or underscores, up to 64 characters.",
                &[&definition.name],
            ));
        }
        if !names.insert(&definition.name) {
            return Err(message(
                "Variable {} is defined more than once.",
                &[&definition.name],
            ));
        }
        if !definition.kind.accepts(&definition.initial) {
            return Err(message(
                "Initial value for {} must have type {}.",
                &[&definition.name, tr(definition.kind.label())],
            ));
        }
        initial.insert(&definition.name, &definition.initial);
    }
    encode_bounded(&initial)?;
    Ok(())
}

/// Parse a signal at a typed variable boundary. Text stays byte-for-byte intact;
/// other kinds accept JSON syntax. Booleans also explicitly accept the existing
/// English/Russian Switch values Yes/No and Да/Нет, ignoring case and whitespace.
/// Numeric truthiness and other words are deliberately not guessed.
pub fn parse_value(kind: ValueKind, input: &str) -> Result<Value, String> {
    if input.len() > MAX_VALUE_BYTES {
        return Err(tr("Application data exceeds the 1 MiB limit.").into());
    }
    let value = match kind {
        ValueKind::Text => Value::String(input.into()),
        ValueKind::Boolean => match input.trim().to_lowercase().as_str() {
            "true" | "yes" | "да" => Value::Bool(true),
            "false" | "no" | "нет" => Value::Bool(false),
            _ => return Err(message("Expected a value of type {}.", &[tr(kind.label())])),
        },
        _ => serde_json::from_str::<Value>(input)
            .map_err(|error| message("Invalid typed value: {}", &[&error.to_string()]))?,
    };
    if !kind.accepts(&value) {
        return Err(message("Expected a value of type {}.", &[tr(kind.label())]));
    }
    encode_bounded(&value)?;
    Ok(value)
}

pub fn display_value(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub id: String,
    pub text: String,
    pub done: bool,
}

fn validate_record_text(text: &str) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err(tr("A record needs nonempty text.").into());
    }
    if text.len() > MAX_RECORD_TEXT_BYTES {
        return Err(tr("Record text exceeds the 4096-byte limit.").into());
    }
    Ok(())
}

pub fn new_record(text: &str) -> Result<Record, String> {
    validate_record_text(text)?;
    Ok(Record {
        id: unique_id("record"),
        text: text.into(),
        done: false,
    })
}

fn validate_records(records: &[Record]) -> Result<(), String> {
    if records.len() > MAX_RECORDS {
        return Err(tr("A record list supports at most 1000 records.").into());
    }
    let mut ids = BTreeSet::new();
    for record in records {
        validate_data_id(&record.id)
            .map_err(|_| tr("A record has an invalid identifier.").to_owned())?;
        if !ids.insert(&record.id) {
            return Err(tr("A record list contains duplicate identifiers.").into());
        }
        validate_record_text(&record.text)?;
    }
    encode_bounded(records)?;
    Ok(())
}

pub fn decode_records(value: &Value) -> Result<Vec<Record>, String> {
    if !value.is_array() {
        return Err(tr("A record list requires a List variable.").into());
    }
    encode_bounded(value)?;
    let records = serde_json::from_value::<Vec<Record>>(value.clone())
        .map_err(|error| message("Invalid record list: {}", &[&error.to_string()]))?;
    validate_records(&records)?;
    Ok(records)
}

pub fn encode_records(records: &[Record]) -> Result<Value, String> {
    validate_records(records)?;
    serde_json::to_value(records)
        .map_err(|error| message("Cannot encode record list: {}", &[&error.to_string()]))
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u8,
    #[serde(deserialize_with = "deserialize_values")]
    values: BTreeMap<String, Value>,
}

fn deserialize_values<'de, D>(deserializer: D) -> Result<BTreeMap<String, Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct UniqueValues;
    impl<'de> serde::de::Visitor<'de> for UniqueValues {
        type Value = BTreeMap<String, Value>;
        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("a variable object with unique names")
        }
        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
            A: serde::de::MapAccess<'de>,
        {
            let mut values = BTreeMap::new();
            while let Some((name, value)) = map.next_entry::<String, Value>()? {
                if values.insert(name, value).is_some() {
                    return Err(serde::de::Error::custom("duplicate stored variable name"));
                }
                if values.len() > MAX_VARIABLES {
                    return Err(serde::de::Error::custom("too many stored variables"));
                }
            }
            Ok(values)
        }
    }
    deserializer.deserialize_map(UniqueValues)
}

impl Default for Document {
    fn default() -> Self {
        Self {
            version: 1,
            values: BTreeMap::new(),
        }
    }
}

fn validate_document(document: &Document) -> Result<(), String> {
    if document.version != 1 {
        return Err(
            tr("Unsupported application data format. Existing data was left unchanged.").into(),
        );
    }
    if document.values.len() > MAX_VARIABLES
        || document
            .values
            .keys()
            .any(|name| !valid_variable_name(name))
    {
        return Err(tr(
            "The application data file has invalid variable names or too many variables.",
        )
        .into());
    }
    encode_bounded(document)?;
    Ok(())
}

pub fn storage_path(data_id: &str, preview: bool) -> Result<PathBuf, String> {
    validate_data_id(data_id)?;
    let base = if let Some(directory) = env::var_os("FORMA_APP_DATA_DIR") {
        PathBuf::from(directory)
    } else if let Some(directory) = env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        PathBuf::from(directory).join("forma")
    } else {
        let directory = env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .ok_or_else(|| tr("Cannot locate application data: HOME is not set.").to_owned())?;
        PathBuf::from(directory).join(".local/share/forma")
    };
    if !base.is_absolute() || base.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(tr(
            "The application data directory must be an absolute path without parent traversal.",
        )
        .into());
    }
    Ok(base
        .join(if preview { "previews" } else { "apps" })
        .join(data_id)
        .join("data.json"))
}

fn path_error(action: &'static str, path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {} • {error}", tr(action), path.display())
}

/// Inspect every existing component before any read/write; never follow a
/// storage-directory symlink supplied by an imported project or another process.
fn check_directories(path: &Path, create: bool) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| tr("Application data path has no parent directory.").to_owned())?;
    if !parent.is_absolute()
        || parent
            .components()
            .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(tr(
            "The application data directory must be an absolute path without parent traversal.",
        )
        .into());
    }
    let mut current = PathBuf::new();
    for component in parent.components() {
        current.push(component.as_os_str());
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                return Err(message(
                    "Application data directory is not a real directory: {}",
                    &[&current.display().to_string()],
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound && create => {
                match fs::DirBuilder::new().mode(0o700).create(&current) {
                    Ok(()) => {}
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                        let metadata = fs::symlink_metadata(&current).map_err(|e| {
                            path_error("Cannot inspect application data directory", &current, e)
                        })?;
                        if metadata.file_type().is_symlink() || !metadata.is_dir() {
                            return Err(message(
                                "Application data directory is not a real directory: {}",
                                &[&current.display().to_string()],
                            ));
                        }
                    }
                    Err(error) => {
                        return Err(path_error(
                            "Cannot create application data directory",
                            &current,
                            error,
                        ));
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => {
                return Err(path_error(
                    "Cannot inspect application data directory",
                    &current,
                    error,
                ));
            }
        }
    }
    Ok(())
}

fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, String> {
    check_directories(path, false)?;
    let before = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(path_error("Cannot inspect application data", path, error)),
    };
    if before.file_type().is_symlink() || !before.is_file() {
        return Err(message(
            "Application data is not a regular file: {}",
            &[&path.display().to_string()],
        ));
    }
    if before.len() > MAX_VALUE_BYTES as u64 {
        return Err(tr("Application data exceeds the 1 MiB limit.").into());
    }
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(READ_FLAGS)
        .open(path)
        .map_err(|error| path_error("Cannot read application data", path, error))?;
    let after = file
        .metadata()
        .map_err(|error| path_error("Cannot inspect application data", path, error))?;
    if !after.is_file() || (before.dev(), before.ino()) != (after.dev(), after.ino()) {
        return Err(tr(
            "Application data changed while it was being opened. Reopen the application.",
        )
        .into());
    }
    if after.len() > MAX_VALUE_BYTES as u64 {
        return Err(tr("Application data exceeds the 1 MiB limit.").into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_VALUE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| path_error("Cannot read application data", path, error))?;
    if bytes.len() > MAX_VALUE_BYTES {
        return Err(tr("Application data exceeds the 1 MiB limit.").into());
    }
    Ok(Some(bytes))
}

struct PrivateFile {
    path: PathBuf,
    file: File,
    identity: (u64, u64),
}

impl PrivateFile {
    fn create(path: PathBuf) -> io::Result<Self> {
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)?;
        let metadata = file.metadata()?;
        Ok(Self {
            path,
            file,
            identity: (metadata.dev(), metadata.ino()),
        })
    }
}

impl Drop for PrivateFile {
    fn drop(&mut self) {
        if fs::symlink_metadata(&self.path)
            .is_ok_and(|metadata| (metadata.dev(), metadata.ino()) == self.identity)
        {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn conflict() -> String {
    tr("Application data changed in another instance. Reopen the application before saving again.")
        .into()
}

/// The sidecar is permanent. Unlinking it would let another process lock a new
/// inode while an older process still held the original inode's lock.
fn acquire_lock(path: &Path) -> Result<File, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err(message(
                "Application data lock is not a regular file: {}",
                &[&path.display().to_string()],
            ));
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(path_error(
                "Cannot inspect application data lock",
                path,
                error,
            ));
        }
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .custom_flags(READ_FLAGS)
        .mode(0o600)
        .open(path)
        .map_err(|error| path_error("Cannot open application data lock", path, error))?;
    let metadata = file
        .metadata()
        .map_err(|error| path_error("Cannot inspect application data lock", path, error))?;
    if !metadata.is_file() {
        return Err(message(
            "Application data lock is not a regular file: {}",
            &[&path.display().to_string()],
        ));
    }
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            return Err(tr("Application data is being saved by another instance. Try again after that save finishes.").into());
        }
        Err(TryLockError::Error(error)) => {
            return Err(path_error("Cannot lock application data", path, error));
        }
    }
    let current = fs::symlink_metadata(path)
        .map_err(|error| path_error("Cannot inspect application data lock", path, error))?;
    if current.file_type().is_symlink()
        || !current.is_file()
        || (metadata.dev(), metadata.ino()) != (current.dev(), current.ino())
    {
        return Err(
            tr("Application data lock changed while it was being opened. Try again.").into(),
        );
    }
    Ok(file)
}

fn commit(path: &Path, expected: &Option<Vec<u8>>, bytes: &[u8]) -> Result<(), String> {
    check_directories(path, true)?;
    let parent = path.parent().unwrap();
    let lock_path = parent.join(".data.lock");
    let _lock = acquire_lock(&lock_path)?;
    if &read_optional(path)? != expected {
        return Err(conflict());
    }
    let temp_path = parent.join(format!(".{}.tmp", unique_id("data")));
    let mut temporary = PrivateFile::create(temp_path.clone()).map_err(|error| {
        path_error(
            "Cannot create application data temporary file",
            &temp_path,
            error,
        )
    })?;
    temporary
        .file
        .write_all(bytes)
        .and_then(|_| temporary.file.sync_all())
        .map_err(|error| path_error("Cannot write application data", path, error))?;
    // Recheck after syncing the temporary file. This also rejects a destination
    // switched to a symlink while work was in progress.
    if &read_optional(path)? != expected {
        return Err(conflict());
    }
    check_directories(path, false)?;
    fs::rename(&temporary.path, path)
        .map_err(|error| path_error("Cannot replace application data", path, error))?;
    // The rename has committed. A filesystem may not support directory fsync;
    // do not report a failed action after a successfully visible replacement.
    if let Ok(directory) = File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}

struct DiskState {
    path: PathBuf,
    observed: Option<Vec<u8>>,
    document: Document,
}

pub struct AppData {
    definitions: BTreeMap<String, Variable>,
    values: BTreeMap<String, Value>,
    disk: Option<DiskState>,
}

impl AppData {
    pub fn memory(definitions: &[Variable]) -> Result<Self, String> {
        validate_definitions(definitions)?;
        Ok(Self {
            definitions: definitions
                .iter()
                .map(|d| (d.name.clone(), d.clone()))
                .collect(),
            values: definitions
                .iter()
                .map(|d| (d.name.clone(), d.initial.clone()))
                .collect(),
            disk: None,
        })
    }

    pub fn open(data_id: &str, definitions: &[Variable], preview: bool) -> Result<Self, String> {
        validate_data_id(data_id)?;
        if !definitions.iter().any(|definition| definition.persistent) {
            return Self::memory(definitions);
        }
        Self::open_path(storage_path(data_id, preview)?, definitions)
    }

    fn open_path(path: PathBuf, definitions: &[Variable]) -> Result<Self, String> {
        let mut data = Self::memory(definitions)?;
        let observed = read_optional(&path)?;
        let document = match &observed {
            Some(bytes) => serde_json::from_slice::<Document>(bytes).map_err(|error| {
                message(
                    "Cannot load application data: {}. Existing data was left unchanged.",
                    &[&error.to_string()],
                )
            })?,
            None => Document::default(),
        };
        validate_document(&document)?;
        for definition in definitions
            .iter()
            .filter(|definition| definition.persistent)
        {
            if let Some(value) = document.values.get(&definition.name) {
                if !definition.kind.accepts(value) {
                    return Err(message(
                        "Stored value for {} has a different type. Existing data was left unchanged.",
                        &[&definition.name],
                    ));
                }
                data.values.insert(definition.name.clone(), value.clone());
            }
        }
        encode_bounded(&data.values)?;
        data.disk = Some(DiskState {
            path,
            observed,
            document,
        });
        Ok(data)
    }

    pub fn path(&self) -> Option<&Path> {
        self.disk.as_ref().map(|disk| disk.path.as_path())
    }

    pub fn get(&self, name: &str) -> Result<Value, String> {
        self.values
            .get(name)
            .cloned()
            .ok_or_else(|| message("Unknown variable: {}", &[name]))
    }

    pub fn set_input(&mut self, name: &str, input: &str) -> Result<bool, String> {
        let kind = self
            .definitions
            .get(name)
            .map(|definition| definition.kind)
            .ok_or_else(|| message("Unknown variable: {}", &[name]))?;
        self.set(name, parse_value(kind, input)?)
    }

    /// Commit disk first, then memory. A failed action leaves both unchanged.
    pub fn set(&mut self, name: &str, value: Value) -> Result<bool, String> {
        let definition = self
            .definitions
            .get(name)
            .ok_or_else(|| message("Unknown variable: {}", &[name]))?;
        if !definition.kind.accepts(&value) {
            return Err(message(
                "Variable {} requires type {}.",
                &[name, tr(definition.kind.label())],
            ));
        }
        if self.values.get(name) == Some(&value) {
            return Ok(false);
        }
        let mut proposed = self.values.clone();
        proposed.insert(name.into(), value);
        encode_bounded(&proposed)?;
        if definition.persistent
            && let Some(disk) = self.disk.as_mut()
        {
            let mut document = disk.document.clone();
            // Keep unknown/removed keys intact. A variable made nonpersistent
            // stops reading/updating its prior value without destroying it.
            for definition in self.definitions.values().filter(|d| d.persistent) {
                document
                    .values
                    .insert(definition.name.clone(), proposed[&definition.name].clone());
            }
            validate_document(&document)?;
            let bytes = encode_bounded(&document)?;
            commit(&disk.path, &disk.observed, &bytes)?;
            disk.observed = Some(bytes);
            disk.document = document;
        }
        self.values = proposed;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    struct TempDir(PathBuf);
    impl TempDir {
        fn new() -> Self {
            let directory = env::temp_dir().join(unique_id("forma-app-data-test"));
            fs::DirBuilder::new()
                .mode(0o700)
                .create(&directory)
                .unwrap();
            Self(directory)
        }
        fn file(&self) -> PathBuf {
            self.0.join("app/data.json")
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn definition(name: &str, kind: ValueKind, persistent: bool) -> Variable {
        Variable {
            name: name.into(),
            kind,
            initial: kind.default_value(),
            persistent,
        }
    }
    fn defs() -> Vec<Variable> {
        vec![
            definition("title", ValueKind::Text, true),
            definition("draft", ValueKind::Text, false),
            definition("tasks", ValueKind::List, true),
        ]
    }
    fn open(temp: &TempDir, definitions: &[Variable]) -> AppData {
        AppData::open_path(temp.file(), definitions).unwrap()
    }

    #[test]
    fn typed_values_preserve_text_and_reject_coercions() {
        assert_eq!(
            parse_value(ValueKind::Text, "  12\n").unwrap(),
            Value::String("  12\n".into())
        );
        assert_eq!(
            parse_value(ValueKind::Number, " 12.5 ").unwrap(),
            Value::from(12.5)
        );
        assert_eq!(
            parse_value(ValueKind::Boolean, "true").unwrap(),
            Value::Bool(true)
        );
        for value in ["NaN", "inf", "1e999", "\"2\"", "true"] {
            assert!(parse_value(ValueKind::Number, value).is_err());
        }
        for value in ["true", " TRUE\n", "Yes", "yes", "ДА", " Да "] {
            assert_eq!(
                parse_value(ValueKind::Boolean, value).unwrap(),
                Value::Bool(true)
            );
        }
        for value in ["false", " FALSE\n", "No", "no", "НЕТ", " Нет "] {
            assert_eq!(
                parse_value(ValueKind::Boolean, value).unwrap(),
                Value::Bool(false)
            );
        }
        for value in [
            "on",
            "off",
            "enabled",
            "1",
            "0",
            "null",
            "\"false\"",
            "даже",
        ] {
            assert!(parse_value(ValueKind::Boolean, value).is_err());
        }
        assert!(parse_value(ValueKind::List, "{}").is_err());
        assert!(parse_value(ValueKind::Object, "[]").is_err());
        assert_eq!(
            display_value(&serde_json::json!({"a": [1, true]})),
            "{\"a\":[1,true]}"
        );
    }

    #[test]
    fn definitions_and_data_ids_are_bounded_and_unique() {
        let first = new_data_id();
        assert_ne!(first, new_data_id());
        assert!(validate_data_id(&first).is_ok());
        for value in [
            "",
            ".",
            "..",
            "../outside",
            "/tmp/outside",
            "a/b",
            "а",
            "a b",
        ] {
            assert!(validate_data_id(value).is_err());
        }
        let mut definitions = defs();
        definitions.push(definitions[0].clone());
        assert!(validate_definitions(&definitions).is_err());
        for name in ["", "1name", "a-b", "a b", "имя", "../name"] {
            assert!(validate_definitions(&[definition(name, ValueKind::Text, true)]).is_err());
        }
        let definitions = (0..257)
            .map(|i| definition(&format!("v_{i}"), ValueKind::Text, true))
            .collect::<Vec<_>>();
        assert!(validate_definitions(&definitions).is_err());
        let mut invalid = definition("answer", ValueKind::Number, true);
        invalid.initial = Value::String("42".into());
        assert!(validate_definitions(&[invalid]).is_err());
    }

    #[test]
    fn persistent_values_survive_restart_ephemeral_values_do_not() {
        let temp = TempDir::new();
        let mut data = open(&temp, &defs());
        assert!(!temp.file().exists());
        data.set_input("title", "Remember me").unwrap();
        let stored = fs::read(temp.file()).unwrap();
        data.set_input("draft", "Only this session").unwrap();
        assert_eq!(fs::read(temp.file()).unwrap(), stored);
        let data = open(&temp, &defs());
        assert_eq!(data.get("title").unwrap(), Value::from("Remember me"));
        assert_eq!(data.get("draft").unwrap(), Value::from(""));
        let document: Document = serde_json::from_slice(&stored).unwrap();
        assert!(!document.values.contains_key("draft"));
        assert_eq!(
            fs::metadata(temp.file()).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            fs::metadata(temp.file().parent().unwrap())
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        let lock = temp.file().parent().unwrap().join(".data.lock");
        assert!(lock.is_file());
        assert_eq!(
            fs::metadata(lock).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    #[test]
    fn unknown_and_invalid_writes_do_not_mutate_memory_or_disk() {
        let temp = TempDir::new();
        let mut data = open(&temp, &defs());
        data.set_input("title", "Keep").unwrap();
        let stored = fs::read(temp.file()).unwrap();
        assert!(data.set("title", Value::Bool(true)).is_err());
        assert!(data.set_input("missing", "ignored").is_err());
        assert!(data.get("missing").is_err());
        assert_eq!(data.get("title").unwrap(), Value::from("Keep"));
        assert_eq!(fs::read(temp.file()).unwrap(), stored);
        assert!(!data.set_input("title", "Keep").unwrap());
    }

    #[test]
    fn removed_values_are_preserved_and_new_variables_get_defaults() {
        let temp = TempDir::new();
        let mut data = open(&temp, &defs());
        data.set_input("title", "Old title").unwrap();
        let mut next = vec![definition("new_value", ValueKind::Number, true)];
        next[0].initial = Value::from(7);
        let mut newer = open(&temp, &next);
        assert_eq!(newer.get("new_value").unwrap(), Value::from(7));
        newer.set_input("new_value", "8").unwrap();
        let restored = open(&temp, &defs());
        assert_eq!(restored.get("title").unwrap(), Value::from("Old title"));
    }

    #[test]
    fn changed_type_and_corrupt_files_are_left_untouched() {
        let temp = TempDir::new();
        let mut data = open(&temp, &defs());
        data.set_input("title", "Original").unwrap();
        let original = fs::read(temp.file()).unwrap();
        let changed = [definition("title", ValueKind::Number, true)];
        assert!(AppData::open_path(temp.file(), &changed).is_err());
        assert_eq!(fs::read(temp.file()).unwrap(), original);
        for invalid in [
            "broken",
            "{\"version\":2,\"values\":{}}",
            "{\"version\":1,\"values\":{\"title\":1,\"title\":2}}",
            "{\"version\":1,\"values\":{},\"unknown\":1}",
        ] {
            fs::write(temp.file(), invalid).unwrap();
            assert!(AppData::open_path(temp.file(), &defs()).is_err());
            assert_eq!(fs::read_to_string(temp.file()).unwrap(), invalid);
        }
    }

    #[test]
    fn concurrent_updates_and_external_changes_are_rejected() {
        let temp = TempDir::new();
        let mut first = open(&temp, &defs());
        let mut second = open(&temp, &defs());
        first.set_input("title", "First").unwrap();
        let first_bytes = fs::read(temp.file()).unwrap();
        assert!(second.set_input("title", "Second").is_err());
        assert_eq!(second.get("title").unwrap(), Value::from(""));
        assert_eq!(fs::read(temp.file()).unwrap(), first_bytes);
        let mut reopened = open(&temp, &defs());
        reopened.set_input("title", "Reopened").unwrap();
        fs::write(temp.file(), "corrupt external edit").unwrap();
        assert!(reopened.set_input("title", "Do not overwrite").is_err());
        assert_eq!(reopened.get("title").unwrap(), Value::from("Reopened"));
        assert_eq!(
            fs::read_to_string(temp.file()).unwrap(),
            "corrupt external edit"
        );
    }

    #[test]
    fn lock_and_symlink_failures_leave_values_unchanged() {
        let temp = TempDir::new();
        let mut data = open(&temp, &defs());
        data.set_input("title", "Original").unwrap();
        let original = fs::read(temp.file()).unwrap();
        let lock = temp.file().parent().unwrap().join(".data.lock");
        let held = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&lock)
            .unwrap();
        held.try_lock().unwrap();
        assert!(data.set_input("title", "Blocked").is_err());
        assert_eq!(fs::read(temp.file()).unwrap(), original);
        assert_eq!(data.get("title").unwrap(), Value::from("Original"));
        drop(held);
        assert!(lock.is_file());
        let target = temp.0.join("outside.json");
        fs::rename(temp.file(), &target).unwrap();
        symlink(&target, temp.file()).unwrap();
        assert!(AppData::open_path(temp.file(), &defs()).is_err());
        assert!(data.set_input("title", "Blocked").is_err());
        assert_eq!(fs::read(&target).unwrap(), original);
    }

    #[test]
    fn released_lock_and_leftover_sidecar_do_not_block_saves() {
        let temp = TempDir::new();
        fs::create_dir_all(temp.file().parent().unwrap()).unwrap();
        let lock_path = temp.file().parent().unwrap().join(".data.lock");
        fs::write(&lock_path, "leftover sidecar with no held lock").unwrap();
        let mut data = open(&temp, &defs());
        data.set_input("title", "First").unwrap();
        let held = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&lock_path)
            .unwrap();
        held.try_lock().unwrap();
        assert!(data.set_input("title", "Second").is_err());
        assert_eq!(data.get("title").unwrap(), Value::from("First"));
        drop(held);
        data.set_input("title", "Second").unwrap();
        assert_eq!(
            open(&temp, &defs()).get("title").unwrap(),
            Value::from("Second")
        );
        assert!(lock_path.is_file());
    }

    #[test]
    fn simultaneous_writers_commit_only_one_complete_value() {
        use std::sync::{Arc, Barrier};
        let temp = TempDir::new();
        let first = open(&temp, &defs());
        let second = open(&temp, &defs());
        let barrier = Arc::new(Barrier::new(2));
        let workers = [(first, "First"), (second, "Second")]
            .into_iter()
            .map(|(mut data, value)| {
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    let result = data.set_input("title", value);
                    if result.is_err() {
                        assert_eq!(data.get("title").unwrap(), Value::from(""));
                    }
                    (result, value)
                })
            })
            .collect::<Vec<_>>();
        let results = workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            results.iter().filter(|(result, _)| result.is_ok()).count(),
            1
        );
        let saved = open(&temp, &defs()).get("title").unwrap();
        let winner = results.iter().find(|(result, _)| result.is_ok()).unwrap().1;
        assert_eq!(saved, Value::from(winner));
    }

    #[test]
    fn storage_directory_symlinks_are_rejected() {
        let temp = TempDir::new();
        let outside = TempDir::new();
        symlink(&outside.0, temp.file().parent().unwrap()).unwrap();
        assert!(AppData::open_path(temp.file(), &defs()).is_err());
        assert!(!outside.0.join("data.json").exists());
    }

    #[test]
    fn whole_state_and_serialized_escaping_count_toward_limits() {
        let mut definitions = vec![
            definition("a", ValueKind::Text, false),
            definition("b", ValueKind::Text, false),
        ];
        definitions[0].initial = Value::from("a".repeat(MAX_VALUE_BYTES / 2));
        let mut data = AppData::memory(&definitions).unwrap();
        assert!(
            data.set_input("b", &"b".repeat(MAX_VALUE_BYTES / 2))
                .is_err()
        );
        assert_eq!(data.get("b").unwrap(), Value::from(""));
        assert!(parse_value(ValueKind::Text, &"\n".repeat(MAX_VALUE_BYTES / 2 + 1)).is_err());
        definitions[1].initial = Value::from("b".repeat(MAX_VALUE_BYTES / 2));
        assert!(validate_definitions(&definitions).is_err());
        let temp = TempDir::new();
        fs::create_dir_all(temp.file().parent().unwrap()).unwrap();
        fs::write(temp.file(), vec![b' '; MAX_VALUE_BYTES + 1]).unwrap();
        assert!(AppData::open_path(temp.file(), &defs()).is_err());
    }

    #[test]
    fn records_keep_identity_and_persist_edits_completion_and_deletion() {
        let temp = TempDir::new();
        let mut data = open(&temp, &defs());
        let first = new_record("Buy tea").unwrap();
        let second = new_record("Read a book").unwrap();
        let mut records = vec![first.clone(), second.clone()];
        data.set("tasks", encode_records(&records).unwrap())
            .unwrap();
        records[0].text = "Buy green tea".into();
        records[0].done = true;
        records.remove(1);
        data.set("tasks", encode_records(&records).unwrap())
            .unwrap();
        let restored = decode_records(&open(&temp, &defs()).get("tasks").unwrap()).unwrap();
        assert_eq!(restored, records);
        assert_eq!(restored[0].id, first.id);
        assert_ne!(first.id, second.id);
        assert!(
            decode_records(
                &serde_json::json!([{"id":"a", "text":"ok", "done":false, "surprise":7}])
            )
            .is_err()
        );
        assert!(decode_records(&serde_json::json!([{"id":"a", "text":"ok"}])).is_err());
        assert!(encode_records(&[first.clone(), first]).is_err());
        assert!(new_record(" \n ").is_err());
        assert!(new_record(&"я".repeat(MAX_RECORD_TEXT_BYTES / 2 + 1)).is_err());
        assert!(
            encode_records(
                &(0..1001)
                    .map(|_| new_record("x").unwrap())
                    .collect::<Vec<_>>()
            )
            .is_err()
        );
    }
}
