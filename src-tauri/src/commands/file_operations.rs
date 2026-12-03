use tauri::{State, async_runtime};

use crate::{
    application::{
        file_operations::{TrashPlans, execute, open_location},
        playback::Playback,
        scanner::Scanner,
    },
    domain::file_operations::{LocationError, TrashBatch, TrashError, TrashPreview},
    infrastructure::file_operations::{SystemTrash, reveal_file},
};

#[tauri::command]
pub async fn file_open_location(
    scanner: State<'_, Scanner>,
    scan_id: u32,
    file_id: u32,
) -> Result<(), LocationError> {
    if !cfg!(target_os = "linux") {
        return Err(LocationError::UnsupportedPlatform);
    }
    let scanner = scanner.inner().clone();
    async_runtime::spawn_blocking(move || open_location(&scanner, scan_id, file_id, reveal_file))
        .await
        .map_err(|_| LocationError::Internal)?
}

#[tauri::command]
pub async fn trash_preview(
    scanner: State<'_, Scanner>,
    plans: State<'_, TrashPlans>,
    scan_id: u32,
    file_ids: Vec<u32>,
) -> Result<TrashPreview, TrashError> {
    let lease = scanner.reserve_trash(scan_id)?;
    let plans = plans.inner().clone();
    async_runtime::spawn_blocking(move || plans.preview(&lease, file_ids))
        .await
        .map_err(|_| TrashError::Internal)?
}

#[tauri::command]
pub async fn trash_apply(
    scanner: State<'_, Scanner>,
    plans: State<'_, TrashPlans>,
    player: State<'_, Playback>,
    scan_id: u32,
    token: String,
    dj_acknowledged: bool,
) -> Result<TrashBatch, TrashError> {
    let mut lease = scanner.reserve_trash(scan_id)?;
    let plan = plans.consume(scan_id, &token, dj_acknowledged)?;
    lease.suspend_audio();
    player.quiesce().await.map_err(|_| TrashError::AudioBusy)?;
    async_runtime::spawn_blocking(move || execute(lease, plan, SystemTrash))
        .await
        .map_err(|_| TrashError::Internal)?
}

#[tauri::command]
pub fn trash_discard(
    plans: State<'_, TrashPlans>,
    scan_id: u32,
    token: String,
) -> Result<(), TrashError> {
    plans.discard(scan_id, &token)
}
