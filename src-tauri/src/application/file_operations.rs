use std::{
    collections::HashSet,
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use crate::{
    domain::file_operations::{
        LocationError, MAX_TRASH_ITEMS, TrashBatch, TrashError, TrashItem, TrashOutcome,
        TrashPreview,
    },
    infrastructure::{duplicates::AuthorizedTracks, file_operations::TrashAdapter},
};

use super::scanner::{Scanner, TrashLease};

pub fn open_location(
    scanner: &Scanner,
    scan_id: u32,
    file_id: u32,
    launch: impl FnOnce(&Path) -> Result<(), LocationError>,
) -> Result<(), LocationError> {
    let tracks = scanner.tracks(scan_id)?;
    let file = tracks.verified_location(file_id)?;
    launch(&file)
}

const PREVIEW_LIFETIME: Duration = Duration::from_secs(5 * 60);

#[derive(Clone, Default)]
pub struct TrashPlans(Arc<Mutex<Option<Plan>>>);

pub struct Plan {
    token: String,
    created: Instant,
    scan_id: u32,
    entries: Vec<Entry>,
}

struct Entry {
    item: TrashItem,
    keep: Arc<[u32]>,
}

impl TrashPlans {
    pub fn preview(&self, lease: &TrashLease, ids: Vec<u32>) -> Result<TrashPreview, TrashError> {
        if !cfg!(target_os = "linux") {
            return Err(TrashError::UnsupportedPlatform);
        }
        let entries = plan_entries(lease, ids)?;
        let token = uuid::Uuid::new_v4().to_string();
        let preview = TrashPreview {
            token: token.clone(),
            items: entries.iter().map(|entry| entry.item.clone()).collect(),
        };
        let plan = Plan {
            token,
            created: Instant::now(),
            scan_id: lease.id,
            entries,
        };
        *self.0.lock().map_err(|_| TrashError::Internal)? = Some(plan);
        Ok(preview)
    }

    pub fn consume(
        &self,
        scan_id: u32,
        token: &str,
        acknowledged: bool,
    ) -> Result<Plan, TrashError> {
        let mut pending = self.0.lock().map_err(|_| TrashError::Internal)?;
        let valid = acknowledged
            && pending.as_ref().is_some_and(|plan| {
                plan.scan_id == scan_id
                    && plan.token == token
                    && plan.created.elapsed() < PREVIEW_LIFETIME
            });
        if !valid {
            return Err(TrashError::InvalidPreview);
        }
        pending.take().ok_or(TrashError::InvalidPreview)
    }

    pub fn discard(&self, scan_id: u32, token: &str) -> Result<(), TrashError> {
        let mut pending = self.0.lock().map_err(|_| TrashError::Internal)?;
        if pending
            .as_ref()
            .is_some_and(|plan| plan.scan_id == scan_id && plan.token == token)
        {
            *pending = None;
        }
        Ok(())
    }
}

fn plan_entries(lease: &TrashLease, ids: Vec<u32>) -> Result<Vec<Entry>, TrashError> {
    if ids.is_empty() || ids.len() > MAX_TRASH_ITEMS {
        return Err(TrashError::InvalidSelection);
    }
    let count = ids.len();
    let ids: HashSet<_> = ids.into_iter().collect();
    if ids.len() != count {
        return Err(TrashError::InvalidSelection);
    }
    let mut entries = Vec::with_capacity(count);
    for group in &lease.groups.exact {
        let (selected, retained): (Vec<_>, Vec<_>) = group
            .files
            .iter()
            .map(|file| file.id)
            .partition(|id| ids.contains(id));
        if selected.is_empty() {
            continue;
        }
        if retained.is_empty() {
            return Err(TrashError::LastCopy);
        }
        let keep = Arc::<[u32]>::from(retained);
        for id in selected {
            entries.push(Entry {
                item: lease.tracks.trash_item(id)?,
                keep: Arc::clone(&keep),
            });
        }
    }
    if entries.len() != count {
        return Err(TrashError::NotExact);
    }
    Ok(entries)
}

pub fn execute(
    lease: TrashLease,
    plan: Plan,
    mut adapter: impl TrashAdapter,
) -> Result<TrashBatch, TrashError> {
    let outcomes: Vec<_> = plan
        .entries
        .into_iter()
        .map(|entry| move_one(&lease.tracks, entry, &mut adapter))
        .collect();
    let snapshot = lease.update(&outcomes)?;
    Ok(TrashBatch { outcomes, snapshot })
}

fn move_one(
    tracks: &AuthorizedTracks,
    entry: Entry,
    adapter: &mut impl TrashAdapter,
) -> TrashOutcome {
    let id = entry.item.id;
    let (moved, error, invalidate) = match tracks.verified_trash_path(id, &entry.keep) {
        Ok(path) => match adapter.move_to_trash(&path) {
            Ok(()) if tracks.trash_path_gone(id) => (true, None, true),
            Err(error) if tracks.trash_path_matches(id) => (false, Some(error), false),
            _ => (false, Some(TrashError::Unconfirmed), true),
        },
        Err(error) => (false, Some(error), error == TrashError::ChangedFile),
    };
    TrashOutcome {
        item: entry.item,
        moved,
        error,
        invalidate,
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
