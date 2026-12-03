use tauri::{State, ipc::Channel};

use crate::{
    application::{playback::Playback, scanner::Scanner},
    domain::playback::{Control, PlaybackError, PlaybackState, TrackId},
};

#[tauri::command]
pub async fn playback_watch(
    player: State<'_, Playback>,
    events: Channel<PlaybackState>,
) -> Result<PlaybackState, PlaybackError> {
    player.watch(events).await
}

#[tauri::command]
pub async fn playback_load(
    scanner: State<'_, Scanner>,
    player: State<'_, Playback>,
    track: TrackId,
) -> Result<PlaybackState, PlaybackError> {
    player.load(track, scanner.tracks(track.scan_id)?).await
}

#[tauri::command]
pub async fn playback_control(
    player: State<'_, Playback>,
    id: u32,
    control: Control,
) -> Result<PlaybackState, PlaybackError> {
    player.control(id, control).await
}
