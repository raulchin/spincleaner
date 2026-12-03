#![forbid(unsafe_code)]
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::process::ExitCode;

mod application;
mod commands;
mod domain;
mod infrastructure;

use application::file_operations::TrashPlans;
use application::{playback::Playback, scanner::Scanner};
use commands::file_operations::{file_open_location, trash_apply, trash_discard, trash_preview};
use commands::playback::{playback_control, playback_load, playback_watch};
use commands::scanner::{scan_cancel, scan_start, scan_status};

fn app_context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

fn main() -> ExitCode {
    let player = match Playback::start() {
        Ok(player) => player,
        Err(error) => {
            eprintln!("No se pudo iniciar el hilo de audio: {error}");
            return ExitCode::FAILURE;
        }
    };
    let result = tauri::Builder::default()
        .manage(Scanner::default())
        .manage(TrashPlans::default())
        .manage(player)
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            scan_start,
            scan_status,
            scan_cancel,
            playback_watch,
            playback_load,
            playback_control,
            trash_preview,
            trash_apply,
            trash_discard,
            file_open_location
        ])
        .run(app_context());
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("No se pudo iniciar SpinCleaner: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::app_context;
    use tauri::utils::config::CapabilityEntry;

    #[test]
    fn only_local_main_window_has_the_explicit_permissions() {
        let context = app_context();
        let app = &context.config().app;

        assert_eq!(app.windows.len(), 1);
        assert_eq!(app.windows[0].label, "main");
        assert!(!app.windows[0].decorations);
        assert!(!app.windows[0].drag_drop_enabled);
        assert!(!app.with_global_tauri);
        assert!(!app.security.asset_protocol.enable);
        let [CapabilityEntry::Inlined(capability)] = app.security.capabilities.as_slice() else {
            panic!("Se esperaba una única capacidad explícita");
        };
        assert_eq!(capability.windows, ["main"]);
        let allowed: Vec<_> = capability
            .permissions
            .iter()
            .map(|entry| entry.identifier().get())
            .collect();
        assert_eq!(
            allowed,
            [
                "allow-scan-start",
                "allow-scan-status",
                "allow-scan-cancel",
                "allow-playback-watch",
                "allow-playback-load",
                "allow-playback-control",
                "allow-trash-preview",
                "allow-trash-apply",
                "allow-trash-discard",
                "allow-file-open-location",
                "core:window:allow-close",
                "core:window:allow-minimize",
                "core:window:allow-toggle-maximize",
                "core:window:allow-start-dragging",
                "core:window:allow-internal-toggle-maximize",
            ]
        );
        assert!(capability.remote.is_none());
    }

    #[test]
    fn packaged_csp_denies_connections_and_external_resources_by_default() {
        let context = app_context();
        let policy = match &context.config().app.security.csp {
            Some(policy) => policy.to_string(),
            None => panic!("Se esperaba una CSP de producción"),
        };
        assert!(policy.contains("default-src 'none'"));
        assert!(
            policy
                .split(';')
                .any(|directive| directive.trim() == "connect-src ipc: http://ipc.localhost")
        );
        assert!(!policy.contains("unsafe-inline"));
    }
}
