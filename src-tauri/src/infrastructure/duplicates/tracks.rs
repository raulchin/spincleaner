use std::{
    io::ErrorKind,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};

use cap_std::fs::File;

use super::{
    Candidate,
    file::{open_verified, verify_path},
};
use crate::{
    domain::{duplicates::AudioMetadata, file_operations::LocationError, playback::PlaybackError},
    infrastructure::scanner::AuthorizedRoot,
};

pub struct TrackRecord {
    pub(super) candidate: Candidate,
    pub label: String,
    duration_ms: Option<u64>,
    pub(super) digest: Option<blake3::Hash>,
    pub(super) unavailable: AtomicBool,
}

impl TrackRecord {
    pub(super) fn new(
        candidate: Candidate,
        metadata: &AudioMetadata,
        digest: Option<blake3::Hash>,
    ) -> Self {
        let label = metadata.title.clone().unwrap_or_else(|| {
            candidate
                .path
                .file_name()
                .unwrap_or(candidate.path.as_os_str())
                .to_string_lossy()
                .into_owned()
        });
        Self {
            candidate,
            label,
            duration_ms: metadata.duration_ms,
            digest,
            unavailable: AtomicBool::new(false),
        }
    }
}

pub struct AuthorizedTracks {
    pub(super) root: AuthorizedRoot,
    pub(super) tracks: Vec<TrackRecord>,
    valid: AtomicBool,
    suspended: AtomicBool,
}

pub struct TrackInput {
    pub file: File,
    pub size: u64,
    pub hint: String,
    pub duration_ms: Option<u64>,
}

impl AuthorizedTracks {
    pub fn new(root: AuthorizedRoot, tracks: Vec<TrackRecord>) -> Self {
        Self {
            root,
            tracks,
            valid: AtomicBool::new(true),
            suspended: AtomicBool::new(false),
        }
    }

    pub fn revoke(&self) {
        self.valid.store(false, Ordering::Release);
    }
    pub fn valid(&self) -> bool {
        self.valid.load(Ordering::Acquire)
    }

    pub fn suspend(&self, suspended: bool) {
        self.suspended.store(suspended, Ordering::Release);
    }

    pub fn label(&self, id: u32) -> Result<&str, PlaybackError> {
        Ok(&self.track(id)?.label)
    }

    pub fn verified_location(&self, id: u32) -> Result<PathBuf, LocationError> {
        let track = self.track(id)?;
        let root = self.root.reopen().map_err(|_| LocationError::ChangedFile)?;
        let entry = &track.candidate;
        verify_path(root.directory(), &entry.path, &entry.fingerprint)
            .map_err(|_| LocationError::ChangedFile)?;
        self.track(id)?;
        Ok(root.path().join(&entry.path))
    }

    pub fn open(&self, id: u32) -> Result<TrackInput, PlaybackError> {
        let track = self.track(id)?;
        let root = self.root.reopen().map_err(|_| PlaybackError::ChangedFile)?;
        let candidate = &track.candidate;
        let file = open_verified(root.directory(), &candidate.path, &candidate.fingerprint)
            .map_err(|error| match error.kind() {
                ErrorKind::PermissionDenied => PlaybackError::ReadFailed,
                _ => PlaybackError::ChangedFile,
            })?;
        self.track(id)?;
        let hint = candidate
            .path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        Ok(TrackInput {
            file,
            hint,
            size: candidate.fingerprint.size,
            duration_ms: track.duration_ms,
        })
    }

    fn track(&self, id: u32) -> Result<&TrackRecord, PlaybackError> {
        if !self.valid() {
            return Err(PlaybackError::StaleSession);
        }
        if self.suspended.load(Ordering::Acquire) {
            return Err(PlaybackError::Busy);
        }
        self.tracks
            .get(id as usize)
            .filter(|track| !track.unavailable.load(Ordering::Acquire))
            .ok_or(PlaybackError::UnknownTrack)
    }
}
