use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackId {
    pub scan_id: u32,
    pub file_id: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PlaybackError {
    UnknownTrack,
    StaleSession,
    Busy,
    ChangedFile,
    ReadFailed,
    UnsupportedFormat,
    DecodeFailed,
    OutputUnavailable,
    SeekUnavailable,
    InvalidControl,
    Internal,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PlaybackPhase {
    #[default]
    Idle,
    Loading,
    Playing,
    Paused,
    Stopped,
    Ended,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackState {
    pub session_id: Option<u32>,
    pub track: Option<TrackId>,
    pub label: Option<String>,
    pub phase: PlaybackPhase,
    pub position_ms: u64,
    pub duration_ms: Option<u64>,
    pub seekable: bool,
    pub volume: u8,
    pub error: Option<PlaybackError>,
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self {
            session_id: None,
            track: None,
            label: None,
            phase: PlaybackPhase::Idle,
            position_ms: 0,
            duration_ms: None,
            seekable: false,
            volume: 50,
            error: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase", tag = "action", content = "value")]
pub enum Control {
    Play,
    Pause,
    Stop,
    Seek(u64),
    Volume(u8),
}
