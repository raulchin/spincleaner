use std::sync::{
    Arc, Mutex, MutexGuard,
    atomic::{AtomicBool, Ordering},
};

use crate::domain::scanner::{ScanError, ScanPhase, ScanReport, ScanSnapshot};

#[derive(Clone, Default)]
pub struct Scanner(Arc<Mutex<Store>>);

#[derive(Default)]
struct Store {
    picking: bool,
    last_id: u32,
    current: Option<Session>,
}

struct Session {
    snapshot: ScanSnapshot,
    cancelled: Arc<AtomicBool>,
}

pub struct Selection(Scanner);

impl Scanner {
    pub fn reserve_picker(&self) -> Result<Selection, ScanError> {
        let mut store = self.lock()?;
        if store.picking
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

    pub fn finish(&self, id: u32, result: Result<ScanReport, ScanError>) -> Result<(), ScanError> {
        let mut store = self.lock()?;
        let scan = store.session_mut(id)?;
        if !scan.snapshot.phase.is_active() {
            return Ok(());
        }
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
        };
        let cancelled = Arc::new(AtomicBool::new(false));
        store.last_id = id;
        store.current = Some(Session {
            snapshot: snapshot.clone(),
            cancelled: Arc::clone(&cancelled),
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
