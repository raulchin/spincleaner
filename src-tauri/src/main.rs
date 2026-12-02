#![forbid(unsafe_code)]
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::process::ExitCode;

fn app_context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

fn main() -> ExitCode {
    match tauri::Builder::default().run(app_context()) {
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
    fn starts_with_one_window_and_no_frontend_privileges() {
        let context = app_context();
        let app = &context.config().app;

        assert_eq!(app.windows.len(), 1);
        assert_eq!(app.windows[0].label, "main");
        assert!(!app.windows[0].drag_drop_enabled);
        assert!(!app.with_global_tauri);
        assert!(!app.security.asset_protocol.enable);
        let [CapabilityEntry::Inlined(capability)] = app.security.capabilities.as_slice() else {
            panic!("Se esperaba una única capacidad explícita");
        };
        assert_eq!(capability.windows, ["main"]);
        assert!(capability.permissions.is_empty());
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
        assert!(!policy.contains("connect-src"));
        assert!(!policy.contains("unsafe-inline"));
    }
}
