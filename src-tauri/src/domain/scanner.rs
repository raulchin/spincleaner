use std::{io, path::Path, sync::Arc};

use serde::{Serialize, Serializer};

use super::duplicates::DuplicateReport;

pub fn is_audio_candidate(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|extension| {
            ["mp3", "flac", "wav", "ogg", "m4a", "aac"]
                .iter()
                .any(|format| extension.eq_ignore_ascii_case(format))
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanError {
    Busy,
    UnknownSession,
    InvalidFolder,
    FolderUnreadable,
    Internal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanPhase {
    Running,
    Cancelling,
    Completed,
    Cancelled,
    Failed,
}

impl ScanPhase {
    pub fn is_active(self) -> bool {
        matches!(self, Self::Running | Self::Cancelling)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WarningKind {
    PermissionDenied,
    Changed,
    DepthLimit,
    Io,
    MetadataUnavailable,
}

impl From<io::Error> for WarningKind {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::PermissionDenied => Self::PermissionDenied,
            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => Self::Changed,
            _ => Self::Io,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanWarning {
    pub path: String,
    pub kind: WarningKind,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioSample {
    pub path: String,
    #[serde(serialize_with = "serialize_size")]
    pub size_bytes: u64,
    pub track_id: Option<u32>,
}

pub(super) fn serialize_size<S: Serializer>(size: &u64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(size)
}

pub(super) fn serialize_total<S: Serializer>(
    size: &Option<u64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match size {
        Some(value) => serialize_size(value, serializer),
        None => serializer.serialize_none(),
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub files_seen: u64,
    pub candidates: u64,
    pub symlinks_skipped: u64,
    pub hardlink_entries: u64,
    #[serde(serialize_with = "serialize_total")]
    pub bytes_without_hardlinks: Option<u64>,
    pub warning_count: u64,
    pub files: Vec<AudioSample>,
    pub warnings: Vec<ScanWarning>,
    pub analysis_total: Option<usize>,
    pub analysis_processed: usize,
    pub duplicates: Option<Arc<DuplicateReport>>,
}

impl Default for ScanReport {
    fn default() -> Self {
        Self {
            files_seen: 0,
            candidates: 0,
            symlinks_skipped: 0,
            hardlink_entries: 0,
            bytes_without_hardlinks: cfg!(unix).then_some(0),
            warning_count: 0,
            files: Vec::new(),
            warnings: Vec::new(),
            analysis_total: None,
            analysis_processed: 0,
            duplicates: None,
        }
    }
}

impl ScanReport {
    pub fn warn(&mut self, path: &Path, kind: WarningKind) {
        self.warning_count += 1;
        if self.warnings.len() < 20 {
            let path = if path.as_os_str().is_empty() {
                Path::new(".")
            } else {
                path
            };
            self.warnings.push(ScanWarning {
                path: path.to_string_lossy().into_owned(),
                kind,
            });
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSnapshot {
    pub id: u32,
    pub root: String,
    pub recursive: bool,
    pub phase: ScanPhase,
    pub report: ScanReport,
    pub error: Option<ScanError>,
    pub trash_available: bool,
}
