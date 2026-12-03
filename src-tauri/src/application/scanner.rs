use std::sync::{
    Arc, Mutex, MutexGuard,
    atomic::{AtomicBool, Ordering},
};

use crate::{
    domain::{
        file_operations::TrashError,
        playback::PlaybackError,
        scanner::{ScanError, ScanPhase, ScanReport, ScanSnapshot},
    },
    infrastructure::duplicates::AuthorizedTracks,
};

mod trash_lease;
pub use trash_lease::TrashLease;

#[derive(Clone, Default)]
pub struct Scanner(Arc<Mutex<Store>>);

#[derive(Default)]
struct Store {
    picking: bool,
    moving: bool,
    last_id: u32,
    current: Option<Session>,
}

struct Session {
    snapshot: ScanSnapshot,
    cancelled: Arc<AtomicBool>,
    tracks: Option<Arc<AuthorizedTracks>>,
}

pub struct Selection(Scanner);

impl Scanner {
    pub fn reserve_picker(&self) -> Result<Selection, ScanError> {
        let mut store = self.lock()?;
        if store.picking
            || store.moving
            || store
                .current
                .as_ref()
                .is_some_and(|scan| scan.snapshot.phase.is_active())
        {
            return Err(ScanError::Busy);
        }
        store.picking = true;
        Ok(Selection(self.clone()))
    }

    pub fn status(&self, id: u32) -> Result<ScanSnapshot, ScanError> {
        Ok(self.lock()?.session(id)?.snapshot.clone())
    }

    pub fn cancel(&self, id: u32) -> Result<ScanSnapshot, ScanError> {
        let mut store = self.lock()?;
        let scan = store.session_mut(id)?;
        if scan.snapshot.phase == ScanPhase::Running {
            scan.cancelled.store(true, Ordering::Relaxed);
            scan.snapshot.phase = ScanPhase::Cancelling;
        }
        Ok(scan.snapshot.clone())
    }

    pub fn publish(&self, id: u32, report: &ScanReport) -> Result<(), ScanError> {
        let mut store = self.lock()?;
        let scan = store.session_mut(id)?;
        if scan.snapshot.phase.is_active() {
            scan.snapshot.report = report.clone();
        }
        Ok(())
    }

    pub fn finish_with_tracks(
        &self,
        id: u32,
        result: Result<(ScanReport, AuthorizedTracks), ScanError>,
    ) -> Result<(), ScanError> {
        match result {
            Ok((report, tracks)) => self.finish_session(id, Ok(report), Some(Arc::new(tracks))),
            Err(error) => self.finish_session(id, Err(error), None),
        }
    }

    #[cfg(test)]
    fn finish(&self, id: u32, result: Result<ScanReport, ScanError>) -> Result<(), ScanError> {
        self.finish_session(id, result, None)
    }

    fn finish_session(
        &self,
        id: u32,
        result: Result<ScanReport, ScanError>,
        tracks: Option<Arc<AuthorizedTracks>>,
    ) -> Result<(), ScanError> {
        let mut store = self.lock()?;
        let scan = store.session_mut(id)?;
        if !scan.snapshot.phase.is_active() {
            return Ok(());
        }
        scan.tracks = tracks;
        let cancelled = scan.snapshot.phase == ScanPhase::Cancelling;
        let snapshot = &mut scan.snapshot;
        match result {
            Ok(report) => snapshot.report = report,
            Err(error) => snapshot.error = Some(error),
        }
        snapshot.phase = match (cancelled, snapshot.error) {
            (true, _) => ScanPhase::Cancelled,
            (false, Some(_)) => ScanPhase::Failed,
            (false, None) => ScanPhase::Completed,
        };
        Ok(())
    }

    pub fn tracks(&self, id: u32) -> Result<Arc<AuthorizedTracks>, PlaybackError> {
        let store = self.lock().map_err(|_| PlaybackError::Internal)?;
        if store.moving {
            return Err(PlaybackError::Busy);
        }
        let session = store.session(id).map_err(|_| PlaybackError::StaleSession)?;
        session.tracks.clone().ok_or(PlaybackError::UnknownTrack)
    }

    pub fn reserve_trash(&self, id: u32) -> Result<TrashLease, TrashError> {
        let mut store = self.lock().map_err(|_| TrashError::Internal)?;
        if store.picking || store.moving {
            return Err(TrashError::Busy);
        }
        let scan = store.session(id).map_err(|_| TrashError::StaleScan)?;
        if scan.snapshot.phase != ScanPhase::Completed {
            return Err(TrashError::StaleScan);
        }
        let tracks = scan.tracks.clone().ok_or(TrashError::StaleScan)?;
        let groups = scan
            .snapshot
            .report
            .duplicates
            .clone()
            .ok_or(TrashError::NotExact)?;
        store.moving = true;
        Ok(TrashLease::new(self.clone(), id, tracks, groups))
    }

    fn lock(&self) -> Result<MutexGuard<'_, Store>, ScanError> {
        self.0.lock().map_err(|_| ScanError::Internal)
    }
}

impl Selection {
    pub fn begin(
        self,
        root: String,
        recursive: bool,
    ) -> Result<(ScanSnapshot, Arc<AtomicBool>), ScanError> {
        let mut store = self.0.lock()?;
        let id = store.last_id.checked_add(1).ok_or(ScanError::Internal)?;
        let snapshot = ScanSnapshot {
            id,
            root,
            recursive,
            phase: ScanPhase::Running,
            report: ScanReport::default(),
            error: None,
            trash_available: cfg!(target_os = "linux"),
        };
        let cancelled = Arc::new(AtomicBool::new(false));
        if let Some(tracks) = store.current.as_ref().and_then(|scan| scan.tracks.as_ref()) {
            tracks.revoke();
        }
        store.last_id = id;
        store.current = Some(Session {
            snapshot: snapshot.clone(),
            cancelled: Arc::clone(&cancelled),
            tracks: None,
        });
        Ok((snapshot, cancelled))
    }
}

impl Drop for Selection {
    fn drop(&mut self) {
        if let Ok(mut store) = self.0.lock() {
            store.picking = false;
        }
    }
}

impl Store {
    fn session(&self, id: u32) -> Result<&Session, ScanError> {
        self.current
            .as_ref()
            .filter(|scan| scan.snapshot.id == id)
            .ok_or(ScanError::UnknownSession)
    }

    fn session_mut(&mut self, id: u32) -> Result<&mut Session, ScanError> {
        self.current
            .as_mut()
            .filter(|scan| scan.snapshot.id == id)
            .ok_or(ScanError::UnknownSession)
    }
}

#[cfg(test)]
mod tests;
