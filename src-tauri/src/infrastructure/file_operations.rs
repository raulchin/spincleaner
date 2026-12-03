use std::path::Path;

#[cfg(not(target_os = "linux"))]
use crate::domain::file_operations::LocationError;
use crate::domain::file_operations::TrashError;

#[cfg(target_os = "linux")]
mod location;
#[cfg(target_os = "linux")]
pub use location::reveal_file;

#[cfg(not(target_os = "linux"))]
pub fn reveal_file(_file: &Path) -> Result<(), LocationError> {
    Err(LocationError::UnsupportedPlatform)
}

pub trait TrashAdapter {
    fn move_to_trash(&mut self, path: &Path) -> Result<(), TrashError>;
}

pub struct SystemTrash;

impl TrashAdapter for SystemTrash {
    fn move_to_trash(&mut self, path: &Path) -> Result<(), TrashError> {
        #[cfg(all(target_os = "linux", not(test)))]
        {
            trash::delete(path).map_err(|_| TrashError::TrashUnavailable)
        }
        #[cfg(all(target_os = "linux", test))]
        {
            let _ = path;
            Err(TrashError::TrashUnavailable)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = path;
            Err(TrashError::UnsupportedPlatform)
        }
    }
}
