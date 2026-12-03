use serde::Serialize;

use super::scanner::ScanSnapshot;

pub const MAX_TRASH_ITEMS: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LocationError {
    UnsupportedPlatform,
    Busy,
    StaleSession,
    UnknownTrack,
    ChangedFile,
    OpenFailed,
    Internal,
}

impl From<super::playback::PlaybackError> for LocationError {
    fn from(error: super::playback::PlaybackError) -> Self {
        use super::playback::PlaybackError;
        match error {
            PlaybackError::Busy => Self::Busy,
            PlaybackError::StaleSession => Self::StaleSession,
            PlaybackError::UnknownTrack => Self::UnknownTrack,
            _ => Self::Internal,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TrashError {
    UnsupportedPlatform,
    Busy,
    StaleScan,
    InvalidSelection,
    NotExact,
    LastCopy,
    ProtectedPath,
    Hardlinked,
    UnsafePath,
    InvalidPreview,
    AudioBusy,
    ChangedFile,
    NoVerifiedCopy,
    ContentMismatch,
    ReadFailed,
    TrashUnavailable,
    Unconfirmed,
    Internal,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashItem {
    pub id: u32,
    pub path: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashPreview {
    pub token: String,
    pub items: Vec<TrashItem>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashOutcome {
    pub item: TrashItem,
    pub moved: bool,
    pub error: Option<TrashError>,
    #[serde(skip)]
    pub invalidate: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashBatch {
    pub outcomes: Vec<TrashOutcome>,
    pub snapshot: ScanSnapshot,
}
