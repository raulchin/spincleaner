fn main() {
    let scanner =
        tauri_build::AppManifest::new().commands(&["scan_start", "scan_status", "scan_cancel"]);
    if let Err(error) = tauri_build::try_build(tauri_build::Attributes::new().app_manifest(scanner))
    {
        eprintln!("{error:#}");
        std::process::exit(1);
    }
}
