fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&[
        "scan_start",
        "scan_status",
        "scan_cancel",
        "playback_watch",
        "playback_load",
        "playback_control",
        "trash_preview",
        "trash_apply",
        "trash_discard",
        "file_open_location",
    ]);
    if let Err(error) =
        tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
    {
        eprintln!("{error:#}");
        std::process::exit(1);
    }
}
