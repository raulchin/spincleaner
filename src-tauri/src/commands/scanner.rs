use std::sync::{Arc, atomic::AtomicBool};

use tauri::{State, WebviewWindow, async_runtime};
use tauri_plugin_dialog::{DialogExt, FilePath};

use crate::{
    application::scanner::Scanner,
    domain::scanner::{ScanError, ScanSnapshot},
    infrastructure::scanner::{AuthorizedRoot, scan_with_tracks},
};

#[tauri::command]
pub async fn scan_start(
    window: WebviewWindow,
    state: State<'_, Scanner>,
    recursive: bool,
) -> Result<Option<ScanSnapshot>, ScanError> {
    let selection = state.reserve_picker()?;
    let Some(picked) = pick_folder(window).await? else {
        return Ok(None);
    };
    let path = picked.into_path().map_err(|_| ScanError::InvalidFolder)?;
    let root = async_runtime::spawn_blocking(move || AuthorizedRoot::open(&path))
        .await
        .map_err(|_| ScanError::Internal)??;
    let (snapshot, cancelled) = selection.begin(root.label(), recursive)?;
    start_worker(
        state.inner().clone(),
        snapshot.id,
        root,
        recursive,
        cancelled,
    );
    Ok(Some(snapshot))
}

async fn pick_folder(window: WebviewWindow) -> Result<Option<FilePath>, ScanError> {
    let (sender, mut receiver) = async_runtime::channel(1);
    window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Seleccionar carpeta de música")
        .set_can_create_directories(false)
        .pick_folder(move |picked| {
            let _ = sender.try_send(picked);
        });
    receiver.recv().await.ok_or(ScanError::Internal)
}

fn start_worker(
    state: Scanner,
    id: u32,
    root: AuthorizedRoot,
    recursive: bool,
    cancelled: Arc<AtomicBool>,
) {
    let progress = state.clone();
    let task = async_runtime::spawn_blocking(move || {
        scan_with_tracks(root, recursive, &cancelled, |report| {
            let _ = progress.publish(id, report);
        })
    });
    async_runtime::spawn(async move {
        let result = task
            .await
            .map_err(|_| ScanError::Internal)
            .and_then(|result| result);
        let _ = state.finish_with_tracks(id, result);
    });
}

#[tauri::command]
pub async fn scan_status(state: State<'_, Scanner>, id: u32) -> Result<ScanSnapshot, ScanError> {
    state.status(id)
}

#[tauri::command]
pub async fn scan_cancel(state: State<'_, Scanner>, id: u32) -> Result<ScanSnapshot, ScanError> {
    state.cancel(id)
}
