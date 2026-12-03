use std::{
    io::{self, Read, Seek, SeekFrom},
    path::{Component, Path},
    sync::atomic::{AtomicBool, Ordering},
    time::SystemTime,
};

use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
use cap_std::fs::{Dir, File, Metadata, OpenOptions};

use super::{Candidate, metadata};
use crate::domain::duplicates::AudioMetadata;

#[derive(PartialEq, Eq)]
pub(super) struct Fingerprint {
    pub size: u64,
    modified: Option<SystemTime>,
    #[cfg(unix)]
    unix: UnixStat,
}

#[cfg(unix)]
#[derive(PartialEq, Eq)]
struct UnixStat {
    device: u64,
    inode: u64,
    changed: (i64, i64),
    links: u64,
    blocks: u64,
}

impl Fingerprint {
    pub fn of(meta: &Metadata) -> Self {
        #[cfg(unix)]
        use cap_std::fs::MetadataExt;
        Self {
            size: meta.len(),
            modified: meta.modified().ok().map(|time| time.into_std()),
            #[cfg(unix)]
            unix: UnixStat {
                device: meta.dev(),
                inode: meta.ino(),
                changed: (meta.ctime(), meta.ctime_nsec()),
                links: meta.nlink(),
                blocks: meta.blocks(),
            },
        }
    }

    pub fn identity(&self) -> Option<(u64, u64)> {
        #[cfg(unix)]
        return Some((self.unix.device, self.unix.inode));
        #[cfg(not(unix))]
        None
    }

    pub fn hardlinked(&self) -> bool {
        #[cfg(unix)]
        return self.unix.links > 1;
        #[cfg(not(unix))]
        false
    }

    pub fn eligible_bytes(&self) -> Option<u64> {
        #[cfg(unix)]
        return Some(if self.hardlinked() {
            0
        } else {
            self.size.min(self.unix.blocks.saturating_mul(512))
        });
        #[cfg(not(unix))]
        None
    }

    fn verify(&self, current: &Metadata) -> io::Result<()> {
        if current.is_file() && self == &Self::of(current) {
            return Ok(());
        }
        Err(io::ErrorKind::InvalidData.into())
    }
}

pub(super) struct Observed {
    pub digest: Option<blake3::Hash>,
    pub metadata: Option<AudioMetadata>,
}

pub(super) fn inspect(
    root: &Dir,
    candidate: &Candidate,
    hash: bool,
    cancelled: &AtomicBool,
) -> io::Result<Observed> {
    check_cancelled(cancelled)?;
    let stamp = &candidate.fingerprint;
    let mut file = open_verified(root, &candidate.path, stamp)?;
    let digest = hash
        .then(|| stream_hash(&mut file, stamp.size, cancelled))
        .transpose()?;
    file.seek(SeekFrom::Start(0))?;
    let metadata = metadata::read(&mut file, cancelled);
    check_cancelled(cancelled)?;
    stamp.verify(&file.metadata()?)?;
    verify_path(root, &candidate.path, stamp)?;
    Ok(Observed { digest, metadata })
}

pub(super) fn open_verified(root: &Dir, path: &Path, stamp: &Fingerprint) -> io::Result<File> {
    let (parent, name) = open_parent(root, path)?;
    stamp.verify(&parent.symlink_metadata(name)?)?;
    let opened = parent.open_with(name, &read_options())?;
    stamp.verify(&opened.metadata()?)?;
    verify_path(root, path, stamp)?;
    Ok(opened)
}

pub(super) fn verify_path(root: &Dir, path: &Path, stamp: &Fingerprint) -> io::Result<()> {
    let (parent, name) = open_parent(root, path)?;
    stamp.verify(&parent.symlink_metadata(name)?)
}

fn open_parent<'a>(root: &Dir, relative: &'a Path) -> io::Result<(Dir, &'a Path)> {
    let mut parts = relative.components().peekable();
    let mut dir = root.try_clone()?;
    while let Some(component) = parts.next() {
        let Component::Normal(name) = component else {
            return Err(io::ErrorKind::InvalidData.into());
        };
        if parts.peek().is_none() {
            return Ok((dir, Path::new(name)));
        }
        dir = dir.open_dir_nofollow(name)?;
    }
    Err(io::ErrorKind::InvalidData.into())
}

fn read_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.read(true).follow(FollowSymlinks::No);
    #[cfg(unix)]
    {
        use cap_std::fs::OpenOptionsExt;
        // No bloquear ante una sustitución por FIFO antes de verificar el descriptor.
        options.custom_flags(libc::O_NONBLOCK);
    }
    options
}

fn stream_hash(
    reader: &mut impl Read,
    mut size: u64,
    cancelled: &AtomicBool,
) -> io::Result<blake3::Hash> {
    let mut buffer = [0; 64 * 1024];
    let mut hasher = blake3::Hasher::new();
    while size > 0 {
        check_cancelled(cancelled)?;
        let chunk = size.min(buffer.len() as u64) as usize;
        reader.read_exact(&mut buffer[..chunk])?;
        hasher.update(&buffer[..chunk]);
        size -= chunk as u64;
    }
    Ok(hasher.finalize())
}

pub(super) fn check_cancelled(cancelled: &AtomicBool) -> io::Result<()> {
    if cancelled.load(Ordering::Relaxed) {
        Err(io::ErrorKind::Interrupted.into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests;
