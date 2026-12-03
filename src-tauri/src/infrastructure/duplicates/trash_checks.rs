use std::{
    io::{self, Read},
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};

use crate::domain::file_operations::{TrashError, TrashItem};

use super::{
    file::{open_verified, verify_path},
    tracks::{AuthorizedTracks, TrackRecord},
};

impl AuthorizedTracks {
    pub fn trash_item(&self, id: u32) -> Result<TrashItem, TrashError> {
        let track = self.exact_record(id)?;
        if track.candidate.fingerprint.hardlinked() {
            return Err(TrashError::Hardlinked);
        }
        let path = self.absolute(track);
        if protected(&path) {
            return Err(TrashError::ProtectedPath);
        }
        let path = path.to_str().ok_or(TrashError::UnsafePath)?;
        if path.chars().any(unsafe_display) {
            return Err(TrashError::UnsafePath);
        }
        Ok(TrashItem {
            id,
            path: path.to_owned(),
        })
    }

    pub fn verified_trash_path(&self, id: u32, keep: &[u32]) -> Result<PathBuf, TrashError> {
        self.trash_item(id)?;
        let target = self.exact_record(id)?;
        let root = self.root.reopen().map_err(|_| TrashError::ChangedFile)?;
        let dir = root.directory();
        let kept = self.verify_content(dir, target, keep)?;
        // Ya no se conservan descriptores de audio ni de la comparación.
        let current = self.root.reopen().map_err(|_| TrashError::ChangedFile)?;
        let dir = current.directory();
        let kept = &kept.candidate;
        verify_path(dir, &kept.path, &kept.fingerprint).map_err(|_| TrashError::NoVerifiedCopy)?;
        let target = &target.candidate;
        let path = current.path().join(&target.path);
        if protected(&path) {
            return Err(TrashError::ProtectedPath);
        }
        verify_path(dir, &target.path, &target.fingerprint).map_err(changed)?;
        Ok(path)
    }

    pub fn trash_path_gone(&self, id: u32) -> bool {
        let Ok(track) = self.exact_record(id) else {
            return false;
        };
        let Ok(root) = self.root.reopen() else {
            return false;
        };
        let parent = track
            .candidate
            .path
            .parent()
            .unwrap_or_else(|| Path::new(""));
        // Solo se acepta una ausencia en el padre que aún está dentro de la raíz revalidada.
        let Ok(directory) = open_relative_dir(root.directory(), parent) else {
            return false;
        };
        let Some(name) = track.candidate.path.file_name() else {
            return false;
        };
        directory
            .symlink_metadata(name)
            .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
    }

    pub fn invalidate_moved(&self, id: u32) {
        if let Some(track) = self.tracks.get(id as usize) {
            track.unavailable.store(true, Ordering::Release);
        }
    }

    pub fn eligible_bytes(&self, id: u32) -> Option<u64> {
        self.tracks
            .get(id as usize)?
            .candidate
            .fingerprint
            .eligible_bytes()
    }

    pub fn logical_bytes(&self, id: u32) -> Option<u64> {
        Some(self.tracks.get(id as usize)?.candidate.fingerprint.size)
    }

    pub fn trash_path_matches(&self, id: u32) -> bool {
        let Ok(track) = self.exact_record(id) else {
            return false;
        };
        let Ok(root) = self.root.reopen() else {
            return false;
        };
        let candidate = &track.candidate;
        verify_path(root.directory(), &candidate.path, &candidate.fingerprint).is_ok()
    }

    fn absolute(&self, track: &TrackRecord) -> PathBuf {
        self.root.path().join(&track.candidate.path)
    }

    fn exact_record(&self, id: u32) -> Result<&TrackRecord, TrashError> {
        if !self.valid() {
            return Err(TrashError::StaleScan);
        }
        self.tracks
            .get(id as usize)
            .filter(|track| track.digest.is_some() && !track.unavailable.load(Ordering::Acquire))
            .ok_or(TrashError::NotExact)
    }

    fn verify_content(
        &self,
        dir: &cap_std::fs::Dir,
        target: &TrackRecord,
        keep: &[u32],
    ) -> Result<&TrackRecord, TrashError> {
        let entry = &target.candidate;
        let mut input = open_verified(dir, &entry.path, &entry.fingerprint).map_err(changed)?;
        let digest = target.digest.ok_or(TrashError::NotExact)?;
        for &id in keep {
            let Ok(other) = self.exact_record(id) else {
                continue;
            };
            if other.digest != Some(digest) || !distinct(target, other) {
                continue;
            }
            let entry = &other.candidate;
            let Ok(mut retained) = open_verified(dir, &entry.path, &entry.fingerprint) else {
                continue;
            };
            compare(&mut input, &mut retained, entry.fingerprint.size, digest)?;
            return Ok(other);
        }
        Err(TrashError::NoVerifiedCopy)
    }
}

fn unsafe_display(character: char) -> bool {
    character.is_control()
        || matches!(character, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

fn distinct(target: &TrackRecord, other: &TrackRecord) -> bool {
    let a = &target.candidate.fingerprint;
    let b = &other.candidate.fingerprint;
    a.size == b.size && a.identity().zip(b.identity()).is_some_and(|(a, b)| a != b)
}

fn open_relative_dir(root: &cap_std::fs::Dir, path: &Path) -> io::Result<cap_std::fs::Dir> {
    use cap_fs_ext::DirExt;
    let mut dir = root.try_clone()?;
    for component in path.components() {
        let std::path::Component::Normal(name) = component else {
            return Err(io::ErrorKind::InvalidInput.into());
        };
        dir = dir.open_dir_nofollow(name)?;
    }
    Ok(dir)
}

fn compare(
    target: &mut impl Read,
    reference: &mut impl Read,
    mut left: u64,
    digest: blake3::Hash,
) -> Result<(), TrashError> {
    let (mut first, mut second) = ([0; 64 * 1024], [0; 64 * 1024]);
    let mut hash = blake3::Hasher::new();
    while left > 0 {
        let len = left.min(first.len() as u64) as usize;
        target.read_exact(&mut first[..len]).map_err(changed)?;
        reference
            .read_exact(&mut second[..len])
            .map_err(|_| TrashError::NoVerifiedCopy)?;
        if first[..len] != second[..len] {
            return Err(TrashError::ContentMismatch);
        }
        hash.update(&first[..len]);
        left -= len as u64;
    }
    if hash.finalize() != digest {
        return Err(TrashError::ContentMismatch);
    }
    Ok(())
}

fn changed(error: io::Error) -> TrashError {
    match error.kind() {
        io::ErrorKind::PermissionDenied => TrashError::ReadFailed,
        _ => TrashError::ChangedFile,
    }
}

fn protected(path: &Path) -> bool {
    let known = path.components().any(|component| {
        let name = component.as_os_str().to_string_lossy().to_ascii_lowercase();
        name.starts_with(".trash-")
            || name.starts_with("rekordbox")
            || matches!(
                name.as_str(),
                "pioneer"
                    | "pioneer dj"
                    | "_pioneer"
                    | "alphatheta"
                    | "_serato_"
                    | "engine library"
                    | "traktor"
                    | ".trash"
                    | "trash"
                    | "$recycle.bin"
            )
    });
    // Una exportación USB puede guardar el audio fuera de PIONEER.
    known
        || path.ancestors().skip(1).any(|parent| {
            ["PIONEER/rekordbox", "PIONEER/USBANLZ"]
                .iter()
                .any(|marker| match parent.join(marker).symlink_metadata() {
                    Ok(_) => true,
                    Err(error) => !matches!(
                        error.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                    ),
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_every_chunk_and_requires_the_recorded_digest() {
        let data = vec![1; 130_000];
        let digest = blake3::hash(&data);
        let mut changed = data.clone();
        changed[129_999] = 2;
        let size = data.len() as u64;
        assert_eq!(
            compare(&mut &data[..], &mut &data[..], size, digest),
            Ok(())
        );
        assert_eq!(
            compare(&mut &data[..], &mut &changed[..], size, digest),
            Err(TrashError::ContentMismatch)
        );
        assert_eq!(
            compare(&mut &changed[..], &mut &changed[..], size, digest),
            Err(TrashError::ContentMismatch)
        );
    }
}
