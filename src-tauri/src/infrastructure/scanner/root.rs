use std::{
    io,
    path::{Component, Path, PathBuf},
};

use cap_fs_ext::DirExt;
use cap_std::{ambient_authority, fs::Dir};

use crate::domain::scanner::ScanError;

pub struct AuthorizedRoot {
    pub(super) path: PathBuf,
    pub(super) dir: Dir,
}

impl AuthorizedRoot {
    pub fn directory(&self) -> &Dir {
        &self.dir
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn open(selected: &Path) -> Result<Self, ScanError> {
        if !selected.is_absolute() || selected.components().any(|p| p == Component::ParentDir) {
            return Err(ScanError::InvalidFolder);
        }
        let dir = open_absolute(selected).map_err(root_error)?;
        let canonical = selected.canonicalize().map_err(root_error)?;
        // No se usa la ruta resuelta para abrir: un enlace en cualquier componente falla.
        if !same_root(selected, &canonical, &dir).map_err(root_error)? {
            return Err(ScanError::InvalidFolder);
        }
        Ok(Self {
            path: canonical,
            dir,
        })
    }

    pub fn label(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }

    pub fn reopen(&self) -> Result<Self, ScanError> {
        let current = Self::open(&self.path)?;
        #[cfg(unix)]
        {
            use cap_std::fs::MetadataExt;
            let before = self.dir.dir_metadata().map_err(root_error)?;
            let after = current.dir.dir_metadata().map_err(root_error)?;
            if (before.dev(), before.ino()) != (after.dev(), after.ino()) {
                return Err(ScanError::InvalidFolder);
            }
        }
        Ok(current)
    }
}

fn open_absolute(path: &Path) -> io::Result<Dir> {
    let anchor = path.ancestors().last().ok_or(io::ErrorKind::InvalidInput)?;
    let tail = path.strip_prefix(anchor).map_err(io::Error::other)?;
    let mut dir = Dir::open_ambient_dir(anchor, ambient_authority())?;
    for component in tail.components() {
        let Component::Normal(name) = component else {
            return Err(io::ErrorKind::InvalidInput.into());
        };
        dir = dir.open_dir_nofollow(name)?;
    }
    Ok(dir)
}

#[cfg(unix)]
fn same_root(selected: &Path, canonical: &Path, dir: &Dir) -> io::Result<bool> {
    use cap_std::fs::MetadataExt as _;
    use std::os::unix::fs::MetadataExt as _;

    let located = std::fs::symlink_metadata(canonical)?;
    let opened = dir.dir_metadata()?;
    Ok(selected == canonical
        && located.is_dir()
        && located.dev() == opened.dev()
        && located.ino() == opened.ino())
}

#[cfg(not(unix))]
fn same_root(selected: &Path, canonical: &Path, _dir: &Dir) -> io::Result<bool> {
    Ok(selected.canonicalize()? == canonical)
}

fn root_error(error: io::Error) -> ScanError {
    match error.kind() {
        io::ErrorKind::InvalidInput | io::ErrorKind::NotADirectory => ScanError::InvalidFolder,
        _ => ScanError::FolderUnreadable,
    }
}
