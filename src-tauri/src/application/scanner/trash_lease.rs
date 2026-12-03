use std::{collections::HashSet, sync::Arc};

use crate::{
    domain::{
        duplicates::{DuplicateReport, minimum_recoverable_bytes},
        file_operations::{TrashError, TrashOutcome},
        scanner::{ScanReport, ScanSnapshot},
    },
    infrastructure::duplicates::AuthorizedTracks,
};

use super::Scanner;

pub struct TrashLease {
    scanner: Scanner,
    pub id: u32,
    pub tracks: Arc<AuthorizedTracks>,
    pub groups: Arc<DuplicateReport>,
    suspended: bool,
}

impl TrashLease {
    pub(super) fn new(
        scanner: Scanner,
        id: u32,
        tracks: Arc<AuthorizedTracks>,
        groups: Arc<DuplicateReport>,
    ) -> Self {
        Self {
            scanner,
            id,
            tracks,
            groups,
            suspended: false,
        }
    }

    pub fn suspend_audio(&mut self) {
        self.tracks.suspend(true);
        self.suspended = true;
    }

    pub fn update(&self, outcomes: &[TrashOutcome]) -> Result<ScanSnapshot, TrashError> {
        let mut store = self.scanner.lock().map_err(|_| TrashError::Internal)?;
        let session = store
            .session_mut(self.id)
            .map_err(|_| TrashError::StaleScan)?;
        update_report(&mut session.snapshot.report, &self.tracks, outcomes);
        Ok(session.snapshot.clone())
    }
}

impl Drop for TrashLease {
    fn drop(&mut self) {
        if self.suspended {
            self.tracks.suspend(false);
        }
        if let Ok(mut store) = self.scanner.lock() {
            store.moving = false;
        }
    }
}

fn update_report(report: &mut ScanReport, tracks: &AuthorizedTracks, outcomes: &[TrashOutcome]) {
    let invalid: HashSet<_> = outcomes
        .iter()
        .filter(|outcome| outcome.invalidate)
        .map(|outcome| outcome.item.id)
        .collect();
    if invalid.is_empty() {
        return;
    }
    for &id in &invalid {
        tracks.invalidate_moved(id);
    }
    report
        .files
        .retain(|file| file.track_id.is_none_or(|id| !invalid.contains(&id)));
    for item in outcomes.iter().filter(|outcome| outcome.moved) {
        report.files_seen = report.files_seen.saturating_sub(1);
        report.candidates = report.candidates.saturating_sub(1);
        if let Some(bytes) = &mut report.bytes_without_hardlinks {
            *bytes = bytes.saturating_sub(tracks.logical_bytes(item.item.id).unwrap_or_default());
        }
    }
    if let Some(groups) = &mut report.duplicates {
        update_groups(Arc::make_mut(groups), tracks, &invalid);
    }
}

fn update_groups(groups: &mut DuplicateReport, tracks: &AuthorizedTracks, invalid: &HashSet<u32>) {
    groups.exact.retain_mut(|group| {
        group.files.retain(|file| !invalid.contains(&file.id));
        group.recoverable_bytes = minimum_recoverable_bytes(
            group
                .files
                .iter()
                .map(|file| tracks.eligible_bytes(file.id)),
        );
        group.files.len() >= 2
    });
    groups.possible.retain_mut(|group| {
        group.files.retain(|file| !invalid.contains(&file.id));
        group.files.len() >= 2
    });
    if groups.recoverable_bytes.is_some() {
        groups.recoverable_bytes = Some(
            groups
                .exact
                .iter()
                .filter_map(|group| group.recoverable_bytes)
                .fold(0_u64, u64::saturating_add),
        );
    }
}
