use std::path::Path;

use gio::{DBusError, glib, prelude::*};

use crate::domain::file_operations::LocationError;

const FILE_MANAGER: &str = "org.freedesktop.FileManager1";
const SHOW_TIMEOUT_MS: i32 = 2_000;

#[derive(Debug, PartialEq, Eq)]
enum ShowError {
    Unavailable,
    Failed,
}

pub fn reveal_file(file: &Path) -> Result<(), LocationError> {
    reveal_with(file, show_item, open_folder)
}

fn reveal_with(
    file: &Path,
    show: impl FnOnce(&glib::Variant) -> Result<(), ShowError>,
    open: impl FnOnce(&Path) -> Result<(), LocationError>,
) -> Result<(), LocationError> {
    let uri = gio::File::for_path(file).uri();
    let parameters = (vec![uri.as_str()], "").to_variant();
    match show(&parameters) {
        Ok(()) => Ok(()),
        Err(ShowError::Unavailable) => open(file.parent().ok_or(LocationError::ChangedFile)?),
        Err(ShowError::Failed) => Err(LocationError::OpenFailed),
    }
}

fn show_item(parameters: &glib::Variant) -> Result<(), ShowError> {
    let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE)
        .map_err(|_| ShowError::Unavailable)?;
    bus.call_sync(
        Some(FILE_MANAGER),
        "/org/freedesktop/FileManager1",
        FILE_MANAGER,
        "ShowItems",
        Some(parameters),
        Some(glib::VariantTy::UNIT),
        gio::DBusCallFlags::NONE,
        SHOW_TIMEOUT_MS,
        gio::Cancellable::NONE,
    )
    .map(|_| ())
    .map_err(|error| show_error(&error))
}

fn show_error(error: &glib::Error) -> ShowError {
    match error.kind::<DBusError>() {
        Some(
            DBusError::ServiceUnknown
            | DBusError::NameHasNoOwner
            | DBusError::UnknownMethod
            | DBusError::UnknownInterface
            | DBusError::UnknownObject
            | DBusError::NotSupported,
        ) => ShowError::Unavailable,
        // Una espera agotada no confirma que el gestor no haya mostrado el archivo.
        _ => ShowError::Failed,
    }
}

fn open_folder(folder: &Path) -> Result<(), LocationError> {
    let manager = gio::AppInfo::default_for_type("inode/directory", false)
        .ok_or(LocationError::OpenFailed)?;
    manager
        .launch(&[gio::File::for_path(folder)], gio::AppLaunchContext::NONE)
        .map_err(|_| LocationError::OpenFailed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sends_only_the_local_file_uri_with_the_show_items_signature() {
        reveal_with(
            Path::new("/fixture/Sub #1/track.wav"),
            |parameters| {
                assert_eq!(parameters.type_().as_str(), "(ass)");
                let (uris, startup) = parameters.get::<(Vec<String>, String)>().unwrap();
                assert_eq!(uris, ["file:///fixture/Sub%20%231/track.wav"]);
                assert!(startup.is_empty());
                Ok(())
            },
            |_| panic!("No se debe abrir una segunda ventana"),
        )
        .unwrap();
    }

    #[test]
    fn opens_only_the_parent_if_the_service_or_method_is_missing() {
        for cause in [DBusError::ServiceUnknown, DBusError::UnknownMethod] {
            reveal_with(
                Path::new("/fixture/Sub #1/track.wav"),
                |_| Err(show_error(&glib::Error::new(cause, "fixture"))),
                |folder| {
                    assert_eq!(folder, Path::new("/fixture/Sub #1"));
                    Ok(())
                },
            )
            .unwrap();
        }
    }

    #[test]
    fn never_opens_a_second_window_after_an_ambiguous_timeout() {
        let result = reveal_with(
            Path::new("/fixture/track.wav"),
            |_| Err(show_error(&glib::Error::new(DBusError::NoReply, "fixture"))),
            |_| panic!("La primera petición pudo funcionar"),
        );
        assert_eq!(result, Err(LocationError::OpenFailed));
    }
}
