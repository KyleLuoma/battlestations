use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
    sync::Mutex,
};

use anyhow::{Context, Result, bail, ensure};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    config::{EntryFile, SetFile, resolve_config_path, validate_song},
    domain::{LyricEvent, Section, Song},
    midi_domain::{MidiDeviceFile, PatchBankFile},
    settings::Settings,
    theme::Theme,
};

const BACKUP_DIRECTORY: &str = ".backups";
const MAX_BACKUPS_PER_DOCUMENT: usize = 20;
static REPOSITORY_WRITE_LOCK: Lazy<Mutex<()>> = Lazy::new(|| Mutex::new(()));

#[derive(Debug)]
pub struct RevisionConflict {
    pub path: String,
}

impl std::fmt::Display for RevisionConflict {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "configuration revision conflict for {}",
            self.path
        )
    }
}

impl std::error::Error for RevisionConflict {}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, Hash, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    Song,
    Set,
    MidiDevices,
    PatchBank,
    Theme,
    Settings,
}

impl DocumentKind {
    fn directory(self) -> &'static str {
        match self {
            Self::Song => "songs",
            Self::Set => "sets",
            Self::MidiDevices => ".",
            Self::PatchBank => "patches",
            Self::Theme => "themes",
            Self::Settings => ".",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "kind", content = "content", rename_all = "snake_case")]
pub enum ConfigDocument {
    Song(Song),
    Set(SetFile),
    MidiDevices(MidiDeviceFile),
    PatchBank(PatchBankFile),
    Theme(Theme),
    Settings(Settings),
}

impl ConfigDocument {
    pub fn kind(&self) -> DocumentKind {
        match self {
            Self::Song(_) => DocumentKind::Song,
            Self::Set(_) => DocumentKind::Set,
            Self::MidiDevices(_) => DocumentKind::MidiDevices,
            Self::PatchBank(_) => DocumentKind::PatchBank,
            Self::Theme(_) => DocumentKind::Theme,
            Self::Settings(_) => DocumentKind::Settings,
        }
    }

    fn parse(kind: DocumentKind, yaml: &str) -> Result<Self> {
        let document = match kind {
            DocumentKind::Song => Self::Song(serde_yaml_ng::from_str(yaml)?),
            DocumentKind::Set => Self::Set(serde_yaml_ng::from_str(yaml)?),
            DocumentKind::MidiDevices => Self::MidiDevices(serde_yaml_ng::from_str(yaml)?),
            DocumentKind::PatchBank => Self::PatchBank(serde_yaml_ng::from_str(yaml)?),
            DocumentKind::Theme => Self::Theme(serde_yaml_ng::from_str(yaml)?),
            DocumentKind::Settings => Self::Settings(serde_yaml_ng::from_str(yaml)?),
        };
        Ok(document)
    }

    pub fn to_yaml(&self) -> Result<String> {
        let yaml = match self {
            Self::Song(value) => serde_yaml_ng::to_string(value)?,
            Self::Set(value) => serde_yaml_ng::to_string(value)?,
            Self::MidiDevices(value) => serde_yaml_ng::to_string(value)?,
            Self::PatchBank(value) => serde_yaml_ng::to_string(value)?,
            Self::Theme(value) => serde_yaml_ng::to_string(value)?,
            Self::Settings(value) => serde_yaml_ng::to_string(value)?,
        };
        Ok(yaml)
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct CatalogEntry {
    pub kind: DocumentKind,
    pub path: String,
    pub revision: String,
    pub bytes: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct LoadedDocument {
    pub kind: DocumentKind,
    pub path: String,
    pub revision: String,
    pub document: ConfigDocument,
    pub yaml: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct SavedDocument {
    pub kind: DocumentKind,
    pub path: String,
    pub revision: String,
    pub backup_path: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct BackupEntry {
    pub path: String,
    pub modified: String,
    pub bytes: u64,
}

#[derive(Debug)]
pub struct Download {
    pub path: String,
    pub filename: String,
    pub contents: Vec<u8>,
}

#[derive(Debug)]
pub struct ConfigRepository {
    root: PathBuf,
}

impl ConfigRepository {
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref();
        ensure!(root.is_dir(), "{} is not a directory", root.display());
        let canonical = root
            .canonicalize()
            .with_context(|| format!("resolving configuration root {}", root.display()))?;
        Ok(Self { root: canonical })
    }

    pub fn catalog(&self) -> Result<Vec<CatalogEntry>> {
        let mut entries = Vec::new();
        for (kind, path) in self.document_paths()? {
            let metadata = fs::symlink_metadata(&path)
                .with_context(|| format!("reading {}", path.display()))?;
            ensure!(
                metadata.file_type().is_file(),
                "{} must be a regular file",
                path.display()
            );
            let bytes = fs::read(&path)?;
            entries.push(CatalogEntry {
                kind,
                path: self.relative_path(&path)?,
                revision: revision(&bytes),
                bytes: bytes.len() as u64,
            });
        }
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(entries)
    }

    pub fn load(&self, relative_path: &str) -> Result<LoadedDocument> {
        let (kind, path) = self.resolve_document_path(relative_path, false)?;
        let yaml = fs::read_to_string(&path)
            .with_context(|| format!("reading configuration {}", path.display()))?;
        let document = ConfigDocument::parse(kind, &yaml)
            .with_context(|| format!("parsing configuration {relative_path}"))?;
        self.validate_document(&document)?;
        Ok(LoadedDocument {
            kind,
            path: relative_path.to_owned(),
            revision: revision(yaml.as_bytes()),
            document,
            yaml,
        })
    }

    pub fn validate(&self) -> Result<()> {
        self.validate_graph(None, None)
    }

    pub fn validate_candidate(&self, relative_path: &str, document: &ConfigDocument) -> Result<()> {
        let (path_kind, _) = self
            .resolve_document_path(relative_path, false)
            .or_else(|_| self.resolve_document_path(relative_path, true))?;
        ensure!(
            path_kind == document.kind(),
            "document kind {} does not match path {relative_path}",
            kind_name(document.kind())
        );
        self.validate_document(document)?;
        self.validate_graph(Some(relative_path), Some(&document.to_yaml()?))
    }

    pub fn save(
        &self,
        relative_path: &str,
        expected_revision: Option<&str>,
        document: &ConfigDocument,
    ) -> Result<SavedDocument> {
        let (path_kind, target) = self.resolve_document_path(relative_path, true)?;
        ensure!(
            path_kind == document.kind(),
            "document kind {} does not match path {relative_path}",
            kind_name(document.kind())
        );
        self.validate_document(document)?;
        let yaml = document.to_yaml()?;
        let new_revision = revision(yaml.as_bytes());
        let _guard = REPOSITORY_WRITE_LOCK
            .lock()
            .map_err(|_| anyhow::anyhow!("configuration repository lock was poisoned"))?;
        let old_bytes = if target.exists() {
            Some(fs::read(&target).with_context(|| format!("reading {}", target.display()))?)
        } else {
            None
        };
        let current_revision = old_bytes.as_deref().map(revision);
        if expected_revision != current_revision.as_deref() {
            return Err(RevisionConflict {
                path: relative_path.to_owned(),
            }
            .into());
        }
        self.validate_graph(Some(relative_path), Some(&yaml))?;
        let latest_revision = if target.exists() {
            Some(revision(&fs::read(&target)?))
        } else {
            None
        };
        if expected_revision != latest_revision.as_deref() {
            return Err(RevisionConflict {
                path: relative_path.to_owned(),
            }
            .into());
        }

        let target_parent = target
            .parent()
            .ok_or_else(|| anyhow::anyhow!("resolved document has no parent"))?;
        fs::create_dir_all(target_parent)?;
        let backup_path = old_bytes
            .as_deref()
            .map(|bytes| self.write_backup(relative_path, bytes))
            .transpose()?;
        let old_permissions = target
            .exists()
            .then(|| fs::metadata(&target).map(|metadata| metadata.permissions()))
            .transpose()?;
        let mut temp = tempfile::NamedTempFile::new_in(target_parent)
            .with_context(|| format!("creating temporary file for {relative_path}"))?;
        if let Some(permissions) = old_permissions {
            temp.as_file().set_permissions(permissions)?;
        }
        temp.write_all(yaml.as_bytes())?;
        temp.as_file().sync_all()?;
        temp.persist(&target)
            .map_err(|error| error.error)
            .with_context(|| format!("replacing {}", target.display()))?;

        Ok(SavedDocument {
            kind: path_kind,
            path: relative_path.to_owned(),
            revision: new_revision,
            backup_path,
        })
    }

    pub fn download(&self, relative_path: &str) -> Result<Download> {
        let loaded = self.load(relative_path)?;
        let filename = Path::new(relative_path)
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| anyhow::anyhow!("validated document path has no UTF-8 filename"))?
            .to_owned();
        Ok(Download {
            path: relative_path.to_owned(),
            filename,
            contents: loaded.yaml.into_bytes(),
        })
    }

    pub fn download_many<'a>(
        &self,
        relative_paths: impl IntoIterator<Item = &'a str>,
    ) -> Result<Vec<Download>> {
        relative_paths
            .into_iter()
            .map(|path| self.download(path))
            .collect()
    }

    pub fn backups(&self, relative_path: &str) -> Result<Vec<BackupEntry>> {
        let (_, target) = self.resolve_document_path(relative_path, false)?;
        let target_parent = target
            .parent()
            .ok_or_else(|| anyhow::anyhow!("document has no parent"))?;
        let target_stem = target
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| anyhow::anyhow!("document filename has no UTF-8 stem"))?;
        let backup_parent = self.root.join(BACKUP_DIRECTORY).join(
            Path::new(relative_path)
                .parent()
                .ok_or_else(|| anyhow::anyhow!("document path has no parent"))?,
        );
        let mut backups = Vec::new();
        if !backup_parent.exists() {
            return Ok(backups);
        }
        let backup_directory_canonical = backup_parent.canonicalize()?;
        let expected_parent = self.root.join(BACKUP_DIRECTORY).join(
            target_parent
                .strip_prefix(&self.root)
                .context("document parent is outside config root")?,
        );
        ensure!(
            backup_directory_canonical.starts_with(expected_parent.canonicalize()?),
            "backup directory escapes configuration root"
        );
        for entry in fs::read_dir(backup_parent)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if !file_type.is_file() {
                continue;
            }
            let name = entry.file_name();
            let name = name
                .to_str()
                .ok_or_else(|| anyhow::anyhow!("backup filename is not UTF-8"))?;
            if !name.starts_with(&format!("{target_stem}.")) || !name.ends_with(".bak") {
                continue;
            }
            let metadata = entry.metadata()?;
            let modified = chrono::DateTime::<chrono::Utc>::from(metadata.modified()?).to_rfc3339();
            backups.push(BackupEntry {
                path: self.relative_path(&entry.path())?,
                modified,
                bytes: metadata.len(),
            });
        }
        backups.sort_by(|a, b| b.modified.cmp(&a.modified));
        Ok(backups)
    }

    pub fn restore(
        &self,
        relative_path: &str,
        backup_path: &str,
        expected_revision: &str,
    ) -> Result<SavedDocument> {
        let (kind, _) = self.resolve_document_path(relative_path, false)?;
        let backup_relative = Path::new(backup_path);
        ensure!(
            backup_relative
                .components()
                .all(|component| matches!(component, Component::Normal(_))),
            "backup path must be relative to the configuration root"
        );
        let allowed = self.backups(relative_path)?;
        ensure!(
            allowed.iter().any(|backup| backup.path == backup_path),
            "backup does not belong to {relative_path}"
        );
        let backup = self.root.join(backup_relative);
        ensure!(
            backup.canonicalize()?.starts_with(&self.root),
            "backup escapes configuration root"
        );
        let yaml = fs::read_to_string(backup)?;
        let document = ConfigDocument::parse(kind, &yaml)?;
        self.save(relative_path, Some(expected_revision), &document)
    }

    fn write_backup(&self, relative_path: &str, bytes: &[u8]) -> Result<String> {
        let timestamp = chrono::Utc::now().format("%Y%m%dT%H%M%S%.3fZ").to_string();
        let backup_relative = Path::new(BACKUP_DIRECTORY)
            .join(relative_path)
            .with_extension(format!("{timestamp}.bak"));
        let backup = self.root.join(&backup_relative);
        let backup_parent = backup
            .parent()
            .ok_or_else(|| anyhow::anyhow!("backup path has no parent"))?;
        fs::create_dir_all(backup_parent)?;
        let mut temp = tempfile::NamedTempFile::new_in(backup_parent)?;
        temp.write_all(bytes)?;
        temp.as_file().sync_all()?;
        temp.persist(&backup)
            .map_err(|error| error.error)
            .with_context(|| format!("creating backup {}", backup.display()))?;
        self.trim_backups(&backup)?;
        backup_relative
            .to_str()
            .map(ToOwned::to_owned)
            .ok_or_else(|| anyhow::anyhow!("backup path is not UTF-8"))
    }

    fn trim_backups(&self, newest: &Path) -> Result<()> {
        let parent = newest
            .parent()
            .ok_or_else(|| anyhow::anyhow!("backup path has no parent"))?;
        let filename = newest
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| anyhow::anyhow!("backup filename is not UTF-8"))?;
        let stem = Path::new(filename)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| anyhow::anyhow!("backup stem is not UTF-8"))?
            .split_once('.')
            .map(|(document_stem, _)| document_stem)
            .ok_or_else(|| anyhow::anyhow!("backup filename has no timestamp"))?
            .to_owned();
        let mut backups = Vec::new();
        for entry in fs::read_dir(parent)? {
            let entry = entry?;
            if entry.path().to_str().is_some_and(|name| {
                Path::new(name)
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| {
                        name.starts_with(&format!("{stem}.")) && name.ends_with(".bak")
                    })
            }) {
                backups.push((entry.metadata()?.modified()?, entry.path()));
            }
        }
        backups.sort_by(|a, b| b.0.cmp(&a.0));
        for (_, expired) in backups.into_iter().skip(MAX_BACKUPS_PER_DOCUMENT) {
            fs::remove_file(expired)?;
        }
        Ok(())
    }

    fn validate_document(&self, document: &ConfigDocument) -> Result<()> {
        match document {
            ConfigDocument::Song(song) => validate_song(song),
            ConfigDocument::Set(set) => {
                ensure!(set.schema_version == 1, "unsupported set schema version");
                ensure!(!set.id.trim().is_empty(), "set id must not be empty");
                ensure!(!set.title.trim().is_empty(), "set title must not be empty");
                ensure!(!set.entries.is_empty(), "set entries must not be empty");
                Ok(())
            }
            ConfigDocument::MidiDevices(file) => validate_midi_devices(file),
            ConfigDocument::PatchBank(file) => validate_patch_bank(file),
            ConfigDocument::Theme(theme) => {
                ensure!(
                    theme.schema_version == 1,
                    "unsupported theme schema version"
                );
                Ok(())
            }
            ConfigDocument::Settings(settings) => {
                ensure!(
                    settings.schema_version == 1,
                    "unsupported settings schema version"
                );
                Ok(())
            }
        }
    }

    fn validate_graph(
        &self,
        override_path: Option<&str>,
        override_yaml: Option<&str>,
    ) -> Result<()> {
        let mut documents = HashMap::new();
        for (kind, path) in self.document_paths()? {
            let relative = self.relative_path(&path)?;
            if Some(relative.as_str()) == override_path {
                continue;
            }
            let yaml = fs::read_to_string(&path)?;
            let document = ConfigDocument::parse(kind, &yaml)
                .with_context(|| format!("parsing configuration {relative}"))?;
            self.validate_document(&document)?;
            documents.insert(relative, document);
        }
        if let (Some(path), Some(yaml)) = (override_path, override_yaml) {
            let (kind, _) = self
                .resolve_document_path(path, false)
                .or_else(|_| self.resolve_document_path(path, true))?;
            let document = ConfigDocument::parse(kind, yaml)
                .with_context(|| format!("parsing configuration {path}"))?;
            self.validate_document(&document)?;
            documents.insert(path.to_owned(), document);
        }

        let midi = documents.values().find_map(|document| match document {
            ConfigDocument::MidiDevices(value) => Some(value),
            _ => None,
        });
        let songs: HashMap<&str, &Song> = documents
            .iter()
            .filter_map(|(path, document)| match document {
                ConfigDocument::Song(song) => Some((path.as_str(), song)),
                _ => None,
            })
            .collect();
        let effective_midi_patches = midi
            .map(|file| effective_patch_ids(file, &documents, &self.root))
            .transpose()?;

        for (path, document) in &documents {
            match document {
                ConfigDocument::Song(song) => {
                    if let Some(midi) = midi {
                        validate_song_midi(
                            path,
                            song,
                            midi,
                            effective_midi_patches
                                .as_ref()
                                .expect("MIDI patch map exists with MIDI file"),
                        )?;
                    } else {
                        ensure!(
                            !song_requires_midi(song),
                            "{path}: song has MIDI references but no midi-devices.yaml exists"
                        );
                    }
                }
                ConfigDocument::Set(set) => {
                    validate_set_references(path, set, &songs, &documents, &self.root)?;
                }
                ConfigDocument::MidiDevices(file) => {
                    validate_patch_bank_links(path, file, &documents, &self.root)?;
                }
                ConfigDocument::PatchBank(bank) => {
                    ensure!(
                        midi.is_some_and(|file| {
                            file.devices
                                .iter()
                                .any(|device| device.id == bank.bank_info.device_id)
                        }),
                        "{path}: patch bank references unknown device {:?}",
                        bank.bank_info.device_id
                    );
                }
                _ => {}
            }
        }
        let mut song_ids = HashMap::new();
        for (path, song) in &songs {
            ensure!(
                song_ids.insert(song.id.as_str(), path).is_none(),
                "duplicate song id {:?}",
                song.id
            );
        }
        Ok(())
    }

    fn document_paths(&self) -> Result<Vec<(DocumentKind, PathBuf)>> {
        let mut paths = Vec::new();
        for kind in [
            DocumentKind::Song,
            DocumentKind::Set,
            DocumentKind::PatchBank,
            DocumentKind::Theme,
        ] {
            let directory = self.root.join(kind.directory());
            if directory.exists() {
                let metadata = fs::symlink_metadata(&directory)?;
                ensure!(
                    metadata.file_type().is_dir(),
                    "{} must be a directory",
                    directory.display()
                );
                for entry in fs::read_dir(&directory)? {
                    let path = entry?.path();
                    if path
                        .extension()
                        .and_then(|extension| extension.to_str())
                        .is_some_and(|extension| matches!(extension, "yaml" | "yml"))
                    {
                        paths.push((kind, path));
                    }
                }
            }
        }
        for (kind, filename) in [
            (DocumentKind::MidiDevices, "midi-devices.yaml"),
            (DocumentKind::Settings, "settings.yaml"),
        ] {
            let path = self.root.join(filename);
            if path.exists() {
                paths.push((kind, path));
            }
        }
        Ok(paths)
    }

    fn resolve_document_path(
        &self,
        relative_path: &str,
        allow_new: bool,
    ) -> Result<(DocumentKind, PathBuf)> {
        let relative = Path::new(relative_path);
        ensure!(
            !relative.is_absolute()
                && relative
                    .components()
                    .all(|component| matches!(component, Component::Normal(_))),
            "path must be relative to the configuration root"
        );
        let kind = classify_path(relative)?;
        let path = self.root.join(relative);
        if path.exists() {
            let metadata = fs::symlink_metadata(&path)?;
            ensure!(
                metadata.file_type().is_file(),
                "{relative_path} must be a regular file"
            );
            ensure!(
                path.canonicalize()?.starts_with(&self.root),
                "{relative_path} escapes the configuration root"
            );
        } else {
            ensure!(allow_new, "{relative_path} does not exist");
            let parent = path
                .parent()
                .ok_or_else(|| anyhow::anyhow!("document path has no parent"))?;
            ensure!(parent.is_dir(), "{} does not exist", parent.display());
            ensure!(
                parent.canonicalize()?.starts_with(&self.root),
                "{relative_path} escapes the configuration root"
            );
        }
        Ok((kind, path))
    }

    fn relative_path(&self, path: &Path) -> Result<String> {
        path.strip_prefix(&self.root)?
            .to_str()
            .map(ToOwned::to_owned)
            .ok_or_else(|| anyhow::anyhow!("configuration path is not UTF-8"))
    }
}

fn revision(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("sha256:{:x}", hasher.finalize())
}

fn kind_name(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Song => "song",
        DocumentKind::Set => "set",
        DocumentKind::MidiDevices => "midi_devices",
        DocumentKind::PatchBank => "patch_bank",
        DocumentKind::Theme => "theme",
        DocumentKind::Settings => "settings",
    }
}

fn classify_path(path: &Path) -> Result<DocumentKind> {
    let components: Vec<_> = path.components().collect();
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .ok_or_else(|| anyhow::anyhow!("configuration document must be YAML"))?;
    ensure!(
        matches!(extension, "yaml" | "yml"),
        "configuration document must be .yaml or .yml"
    );
    match components.as_slice() {
        [Component::Normal(filename)] if *filename == "midi-devices.yaml" => {
            Ok(DocumentKind::MidiDevices)
        }
        [Component::Normal(filename)] if *filename == "settings.yaml" => Ok(DocumentKind::Settings),
        [Component::Normal(directory), Component::Normal(_)] if *directory == "songs" => {
            Ok(DocumentKind::Song)
        }
        [Component::Normal(directory), Component::Normal(_)] if *directory == "sets" => {
            Ok(DocumentKind::Set)
        }
        [Component::Normal(directory), Component::Normal(_)] if *directory == "patches" => {
            Ok(DocumentKind::PatchBank)
        }
        [Component::Normal(directory), Component::Normal(_)] if *directory == "themes" => {
            Ok(DocumentKind::Theme)
        }
        _ => bail!("unsupported configuration path {}", path.display()),
    }
}

fn validate_midi_devices(file: &MidiDeviceFile) -> Result<()> {
    ensure!(
        file.schema_version == 1,
        "unsupported MIDI device schema version"
    );
    let mut ids = HashMap::new();
    for device in &file.devices {
        ensure!(
            !device.id.trim().is_empty(),
            "MIDI device id must not be empty"
        );
        ensure!(
            device.channel >= 1 && device.channel <= 16,
            "device {:?} channel must be 1-16",
            device.id
        );
        ensure!(
            ids.insert(device.id.as_str(), ()).is_none(),
            "duplicate MIDI device id {:?}",
            device.id
        );
        for (patch_id, patch) in &device.patches {
            ensure!(!patch_id.trim().is_empty(), "patch id must not be empty");
            ensure!(
                patch.program <= 127,
                "patch {patch_id:?} program must be 0-127"
            );
            if let Some(msb) = patch.bank_msb {
                ensure!(msb <= 127, "patch {patch_id:?} bank MSB must be 0-127");
            }
            if let Some(lsb) = patch.bank_lsb {
                ensure!(lsb <= 127, "patch {patch_id:?} bank LSB must be 0-127");
            }
        }
        for (bank_id, bank) in &device.banks {
            ensure!(!bank_id.trim().is_empty(), "bank id must not be empty");
            ensure!(bank.msb <= 127, "bank {bank_id:?} MSB must be 0-127");
            if let Some(lsb) = bank.lsb {
                ensure!(lsb <= 127, "bank {bank_id:?} LSB must be 0-127");
            }
        }
    }
    Ok(())
}

fn validate_patch_bank_links(
    path: &str,
    file: &MidiDeviceFile,
    documents: &HashMap<String, ConfigDocument>,
    root: &Path,
) -> Result<()> {
    for device in &file.devices {
        let Some(bank_path) = &device.patch_bank_file else {
            continue;
        };
        let resolved = resolve_config_path(root, bank_path, "patch_bank_file")?;
        let relative = resolved.strip_prefix(root)?.to_string_lossy().to_string();
        let ConfigDocument::PatchBank(bank) = documents.get(&relative).with_context(|| {
            format!(
                "{path}: device {:?} references missing patch bank {relative:?}",
                device.id
            )
        })?
        else {
            bail!("{path}: patch_bank_file {relative:?} is not a patch-bank document");
        };
        ensure!(
            bank.bank_info.device_id == device.id,
            "{path}: device {:?} cannot import patch bank for {:?}",
            device.id,
            bank.bank_info.device_id
        );
        for group in bank.patch_groups.values() {
            for patch in &group.patches {
                ensure!(
                    !device.patches.contains_key(&patch.id),
                    "{path}: patch ID {:?} collides between inline and imported patches on device {:?}",
                    patch.id,
                    device.id
                );
            }
        }
    }
    Ok(())
}

fn effective_patch_ids(
    file: &MidiDeviceFile,
    documents: &HashMap<String, ConfigDocument>,
    root: &Path,
) -> Result<HashMap<String, HashSet<String>>> {
    let mut effective = HashMap::new();
    for device in &file.devices {
        let mut patch_ids: HashSet<String> = device.patches.keys().cloned().collect();
        if let Some(bank_path) = &device.patch_bank_file {
            let resolved = resolve_config_path(root, bank_path, "patch_bank_file")?;
            let relative = resolved.strip_prefix(root)?.to_string_lossy().to_string();
            let ConfigDocument::PatchBank(bank) = documents
                .get(&relative)
                .with_context(|| format!("missing linked patch bank {relative:?}"))?
            else {
                bail!("linked document {relative:?} is not a patch bank");
            };
            for group in bank.patch_groups.values() {
                for patch in &group.patches {
                    patch_ids.insert(patch.id.clone());
                }
            }
        }
        effective.insert(device.id.clone(), patch_ids);
    }
    Ok(effective)
}

fn validate_patch_bank(file: &PatchBankFile) -> Result<()> {
    ensure!(
        file.schema_version == 1,
        "unsupported patch bank schema version"
    );
    ensure!(
        !file.bank_info.device_id.trim().is_empty(),
        "patch bank device_id must not be empty"
    );
    let mut patch_ids = HashMap::new();
    for (group_id, group) in &file.patch_groups {
        ensure!(
            !group_id.trim().is_empty(),
            "patch group id must not be empty"
        );
        ensure!(
            group.patch_count == group.patches.len(),
            "patch group {group_id:?} patch_count does not match patches"
        );
        for patch in &group.patches {
            ensure!(
                patch.program <= 127,
                "patch {:?} program must be 0-127",
                patch.id
            );
            ensure!(
                patch_ids.insert(patch.id.as_str(), ()).is_none(),
                "duplicate patch bank patch id {:?}",
                patch.id
            );
        }
    }
    Ok(())
}

fn song_requires_midi(song: &Song) -> bool {
    song.arrangements.iter().any(|arrangement| {
        arrangement
            .instruments
            .iter()
            .any(|instrument| instrument.midi_device.is_some())
            || arrangement.midi.device.is_some()
            || !arrangement.midi.secondary_devices.is_empty()
            || !arrangement.midi.instrument_patches.is_empty()
            || arrangement.pages.iter().any(|page| {
                page.sections.iter().any(|section| {
                    if let Section::LyricCues { lines, .. } = section {
                        lines.iter().any(|line| {
                            line.segments.iter().any(|segment| {
                                segment
                                    .events
                                    .iter()
                                    .any(|event| matches!(event, LyricEvent::MidiPatch { .. }))
                            })
                        })
                    } else {
                        false
                    }
                })
            })
    })
}

fn validate_song_midi(
    path: &str,
    song: &Song,
    midi: &MidiDeviceFile,
    effective_patches: &HashMap<String, HashSet<String>>,
) -> Result<()> {
    let devices: HashMap<_, _> = midi
        .devices
        .iter()
        .map(|device| (device.id.as_str(), device))
        .collect();
    for arrangement in &song.arrangements {
        for instrument in &arrangement.instruments {
            if let Some(device) = &instrument.midi_device {
                ensure!(
                    devices.contains_key(device.as_str()),
                    "{path}: instrument {:?} references unknown MIDI device {device:?}",
                    instrument.id
                );
            }
        }
        if let Some(device_id) = &arrangement.midi.device {
            devices.get(device_id.as_str()).with_context(|| {
                format!(
                    "{path}: arrangement {:?} references unknown MIDI device",
                    arrangement.id
                )
            })?;
            if let Some(patch) = &arrangement.midi.auto_patch {
                ensure!(
                    effective_patches
                        .get(device_id)
                        .is_some_and(|patches| patches.contains(patch)),
                    "{path}: MIDI patch {patch:?} not found on device {device_id:?}"
                );
            }
        }
        for mapping in &arrangement.midi.instrument_patches {
            devices.get(mapping.device.as_str()).with_context(|| {
                format!(
                    "{path}: instrument mapping references unknown MIDI device {:?}",
                    mapping.device
                )
            })?;
            ensure!(
                effective_patches
                    .get(&mapping.device)
                    .is_some_and(|patches| patches.contains(&mapping.auto_patch)),
                "{path}: MIDI patch {:?} not found on device {:?}",
                mapping.auto_patch,
                mapping.device
            );
        }
        for device_id in &arrangement.midi.secondary_devices {
            ensure!(
                devices.contains_key(device_id.as_str()),
                "{path}: secondary_devices references unknown MIDI device {device_id:?}"
            );
        }
        let orphan_sections = arrangement
            .unassigned_sections
            .iter()
            .map(|section| ("unassigned_sections", section));
        let page_sections = arrangement.pages.iter().flat_map(|page| {
            page.sections
                .iter()
                .map(move |section| (page.id.as_str(), section))
        });
        for (_location, section) in orphan_sections.chain(page_sections) {
            if let Section::LyricCues { lines, .. } = section {
                for line in lines {
                    for segment in &line.segments {
                        for event in &segment.events {
                            if let LyricEvent::MidiPatch { device, patch } = event {
                                let device = devices.get(device.as_str()).with_context(|| {
                                    format!(
                                        "{path}: event references unknown MIDI device {device:?}"
                                    )
                                })?;
                                ensure!(
                                    effective_patches
                                        .get(&device.id)
                                        .is_some_and(|patches| patches.contains(patch)),
                                    "{path}: event MIDI patch {patch:?} not found on device {:?}",
                                    device.id
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn validate_set_references(
    path: &str,
    set: &SetFile,
    songs: &HashMap<&str, &Song>,
    documents: &HashMap<String, ConfigDocument>,
    root: &Path,
) -> Result<()> {
    if let Some(theme) = &set.view.theme {
        let resolved = resolve_config_path(root, theme, "view.theme")?;
        let relative = resolved.strip_prefix(root)?.to_string_lossy().to_string();
        ensure!(
            documents.contains_key(&relative),
            "{path}: theme {theme:?} was not found"
        );
    }
    for (index, entry) in set.entries.iter().enumerate() {
        validate_set_entry(path, index, entry, songs, root)?;
    }
    Ok(())
}

fn validate_set_entry(
    set_path: &str,
    index: usize,
    entry: &EntryFile,
    songs: &HashMap<&str, &Song>,
    root: &Path,
) -> Result<()> {
    let resolved = resolve_config_path(root, &entry.song, "entries.song")?;
    let relative = resolved.strip_prefix(root)?.to_string_lossy().to_string();
    let song = songs
        .get(relative.as_str())
        .with_context(|| format!("{set_path}: entries[{index}].song {relative:?} was not found"))?;
    ensure!(
        song.arrangements
            .iter()
            .any(|arrangement| arrangement.id == entry.arrangement),
        "{set_path}: entries[{index}].arrangement {:?} was not found in {relative}",
        entry.arrangement
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn copy_directory(source: &Path, destination: &Path) {
        fs::create_dir_all(destination).unwrap();
        for entry in fs::read_dir(source).unwrap() {
            let entry = entry.unwrap();
            let target = destination.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_directory(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    fn config_copy() -> (tempfile::TempDir, ConfigRepository) {
        let temporary = tempfile::tempdir().unwrap();
        copy_directory(
            Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/config")),
            temporary.path(),
        );
        let repository = ConfigRepository::open(temporary.path()).unwrap();
        (temporary, repository)
    }

    #[test]
    fn discovers_loads_and_validates_all_configuration_kinds() {
        let (_temporary, repository) = config_copy();
        let catalog = repository.catalog().unwrap();
        assert_eq!(
            catalog
                .iter()
                .map(|entry| entry.kind)
                .collect::<std::collections::HashSet<_>>(),
            [
                DocumentKind::Song,
                DocumentKind::Set,
                DocumentKind::MidiDevices,
                DocumentKind::PatchBank,
                DocumentKind::Theme,
                DocumentKind::Settings,
            ]
            .into_iter()
            .collect()
        );
        for entry in catalog {
            let loaded = repository.load(&entry.path).unwrap();
            assert_eq!(loaded.revision, entry.revision);
            assert_eq!(loaded.kind, entry.kind);
        }
        repository.validate().unwrap();
    }

    #[test]
    fn saves_atomically_with_revision_and_backup() {
        let (temporary, repository) = config_copy();
        let path = "songs/practice-song.yaml";
        let mut loaded = repository.load(path).unwrap();
        let original = fs::read(temporary.path().join(path)).unwrap();
        let ConfigDocument::Song(song) = &mut loaded.document else {
            panic!("expected song document");
        };
        song.title = "Updated Practice Song".to_owned();

        let saved = repository
            .save(path, Some(&loaded.revision), &loaded.document)
            .unwrap();
        assert_ne!(saved.revision, loaded.revision);
        assert!(
            saved
                .backup_path
                .as_deref()
                .is_some_and(|backup| backup.starts_with(".backups/"))
        );
        assert_eq!(
            fs::read(temporary.path().join(saved.backup_path.unwrap())).unwrap(),
            original
        );
        assert!(
            repository
                .save(path, Some(&loaded.revision), &loaded.document)
                .is_err()
        );
        let reloaded = repository.load(path).unwrap();
        let ConfigDocument::Song(song) = reloaded.document else {
            panic!("expected song document");
        };
        assert_eq!(song.title, "Updated Practice Song");
    }

    #[test]
    fn lists_and_restores_document_backups_safely() {
        let (_temporary, repository) = config_copy();
        let path = "songs/practice-song.yaml";
        let mut loaded = repository.load(path).unwrap();
        let ConfigDocument::Song(original_song) = &loaded.document else {
            panic!("expected song document");
        };
        let original_id = original_song.id.clone();
        let ConfigDocument::Song(song) = &mut loaded.document else {
            panic!("expected song document");
        };
        song.title = "Temporary title".to_owned();
        let saved = repository
            .save(path, Some(&loaded.revision), &loaded.document)
            .unwrap();
        let backups = repository.backups(path).unwrap();
        assert_eq!(backups.len(), 1);

        let restored = repository
            .restore(path, &backups[0].path, &saved.revision)
            .unwrap();
        let restored_loaded = repository.load(path).unwrap();
        let ConfigDocument::Song(restored_song) = restored_loaded.document else {
            panic!("expected song document");
        };
        assert_eq!(restored_song.id, original_id);
        assert_eq!(restored_song.title, "Practice Song");
        assert_ne!(restored.revision, saved.revision);
        assert!(
            repository
                .restore(
                    path,
                    ".backups/themes/theme.20000101T000000.000Z.bak",
                    &restored.revision
                )
                .is_err()
        );
    }

    #[test]
    fn rejects_invalid_reference_without_replacing_document() {
        let (temporary, repository) = config_copy();
        let path = "songs/when-you-were-young-multi.yaml";
        let mut loaded = repository.load(path).unwrap();
        let original = fs::read(temporary.path().join(path)).unwrap();
        let ConfigDocument::Song(song) = &mut loaded.document else {
            panic!("expected song document");
        };
        song.arrangements[0].midi.instrument_patches[0].auto_patch = "missing-patch".to_owned();

        let error = repository
            .save(path, Some(&loaded.revision), &loaded.document)
            .unwrap_err();
        assert!(format!("{error:#}").contains("missing-patch"));
        assert_eq!(fs::read(temporary.path().join(path)).unwrap(), original);
    }

    #[test]
    fn accepts_patch_ids_imported_from_linked_patch_bank() {
        let (_temporary, repository) = config_copy();
        let path = "songs/when-you-were-young-multi.yaml";
        let mut loaded = repository.load(path).unwrap();
        let ConfigDocument::Song(song) = &mut loaded.document else {
            panic!("expected song document");
        };
        song.arrangements[0].midi.instrument_patches[1].auto_patch = "piano-01".to_owned();

        repository
            .save(path, Some(&loaded.revision), &loaded.document)
            .unwrap();
        assert_eq!(
            repository.load(path).unwrap().revision,
            repository
                .catalog()
                .unwrap()
                .iter()
                .find(|entry| entry.path == path)
                .unwrap()
                .revision
        );
    }

    #[test]
    fn rejects_unsupported_and_traversing_paths() {
        let (_temporary, repository) = config_copy();
        assert!(repository.load("../outside.yaml").is_err());
        assert!(repository.load("songs/../../outside.yaml").is_err());
        assert!(repository.load("unknown/file.yaml").is_err());
        assert!(repository.load("songs/not-yaml.txt").is_err());
    }

    #[test]
    fn downloads_exactly_the_validated_yaml() {
        let (temporary, repository) = config_copy();
        let download = repository.download("songs/practice-song.yaml").unwrap();
        assert_eq!(download.filename, "practice-song.yaml");
        assert_eq!(
            download.contents,
            fs::read(temporary.path().join("songs/practice-song.yaml")).unwrap()
        );
        assert_eq!(
            repository
                .download_many(["songs/practice-song.yaml"])
                .unwrap()
                .len(),
            1
        );
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_file_and_parent_escape() {
        use std::os::unix::fs::symlink;

        let (temporary, repository) = config_copy();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("outside.yaml"), "schema_version: 1").unwrap();
        symlink(
            outside.path().join("outside.yaml"),
            temporary.path().join("songs/outside.yaml"),
        )
        .unwrap();
        assert!(repository.load("songs/outside.yaml").is_err());

        fs::remove_file(temporary.path().join("songs/outside.yaml")).unwrap();
        fs::remove_dir_all(temporary.path().join("patches")).unwrap();
        symlink(outside.path(), temporary.path().join("patches")).unwrap();
        assert!(repository.load("patches/outside.yaml").is_err());
    }
}
