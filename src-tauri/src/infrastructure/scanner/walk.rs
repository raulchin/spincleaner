use std::{
    io,
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

use cap_fs_ext::DirExt;
use cap_std::fs::{Dir, DirEntry, Metadata, ReadDir};

use super::AuthorizedRoot;
use crate::{
    domain::scanner::{AudioSample, ScanError, ScanReport, WarningKind, is_audio_candidate},
    infrastructure::duplicates::{AuthorizedTracks, Inventory},
};

const MAX_DEPTH: usize = 64;
const FILE_PREVIEW_LIMIT: usize = 100;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(200);

struct Frame {
    relative: PathBuf,
    dir: Dir,
    entries: ReadDir,
}

impl Frame {
    fn new(dir: Dir, relative: PathBuf) -> io::Result<Self> {
        let entries = dir.entries()?;
        Ok(Self {
            dir,
            relative,
            entries,
        })
    }
}

#[derive(Default)]
struct Walk {
    report: ScanReport,
    inventory: Inventory,
}

#[cfg(test)]
pub fn scan(
    root: AuthorizedRoot,
    recursive: bool,
    cancelled: &AtomicBool,
    publish: impl FnMut(&ScanReport),
) -> Result<ScanReport, ScanError> {
    scan_at_interval(root, recursive, cancelled, PROGRESS_INTERVAL, publish)
}

pub fn scan_with_tracks(
    root: AuthorizedRoot,
    recursive: bool,
    cancelled: &AtomicBool,
    publish: impl FnMut(&ScanReport),
) -> Result<(ScanReport, AuthorizedTracks), ScanError> {
    scan_worker(root, recursive, cancelled, PROGRESS_INTERVAL, publish)
}

#[cfg(test)]
fn scan_at_interval(
    root: AuthorizedRoot,
    recursive: bool,
    cancelled: &AtomicBool,
    interval: Duration,
    publish: impl FnMut(&ScanReport),
) -> Result<ScanReport, ScanError> {
    scan_worker(root, recursive, cancelled, interval, publish).map(|(report, _)| report)
}

fn scan_worker(
    root: AuthorizedRoot,
    recursive: bool,
    cancelled: &AtomicBool,
    interval: Duration,
    mut publish: impl FnMut(&ScanReport),
) -> Result<(ScanReport, AuthorizedTracks), ScanError> {
    let mut walk = Walk::default();
    if cancelled.load(Ordering::Relaxed) {
        return Ok((walk.report, AuthorizedTracks::new(root, Vec::new())));
    }
    let dir = root
        .dir
        .try_clone()
        .map_err(|_| ScanError::FolderUnreadable)?;
    let top = Frame::new(dir, PathBuf::new()).map_err(|_| ScanError::FolderUnreadable)?;
    let mut stack = vec![top];
    let mut last_progress = Instant::now();
    let mut progress = |report: &ScanReport| {
        if last_progress.elapsed() >= interval {
            publish(report);
            last_progress = Instant::now();
        }
    };
    while !cancelled.load(Ordering::Relaxed) && !stack.is_empty() {
        advance(&mut stack, recursive, &mut walk);
        progress(&walk.report);
    }
    drop(stack);
    let tracks = walk.inventory.analyze(
        &root.dir,
        root.path.to_str().is_some(),
        cancelled,
        &mut walk.report,
        progress,
    );
    Ok((walk.report, AuthorizedTracks::new(root, tracks)))
}

fn advance(stack: &mut Vec<Frame>, recursive: bool, walk: &mut Walk) {
    let depth = stack.len() - 1;
    let Some(frame) = stack.last_mut() else {
        return;
    };
    match frame.entries.next() {
        Some(Ok(entry)) => {
            if let Some(child) = visit(frame, entry, recursive, depth, walk) {
                stack.push(child);
            }
        }
        Some(Err(error)) => walk.report.warn(&frame.relative, error.into()),
        None => {
            stack.pop();
        }
    }
}

fn visit(
    frame: &Frame,
    entry: DirEntry,
    recursive: bool,
    depth: usize,
    walk: &mut Walk,
) -> Option<Frame> {
    let name = entry.file_name();
    let name = Path::new(&name);
    let mut components = name.components();
    if !matches!(
        (components.next(), components.next()),
        (Some(Component::Normal(_)), None)
    ) {
        walk.report.warn(&frame.relative, WarningKind::Io);
        return None;
    }
    let relative = frame.relative.join(name);
    match entry.file_type() {
        Ok(kind) if kind.is_symlink() => walk.report.symlinks_skipped += 1,
        Ok(kind) if kind.is_dir() && recursive => {
            return descend(frame, name, relative, depth, &mut walk.report);
        }
        Ok(kind) if kind.is_file() => visit_file(frame, name, &relative, walk),
        Ok(_) => {}
        Err(error) => walk.report.warn(&relative, error.into()),
    }
    None
}

fn descend(
    frame: &Frame,
    name: &Path,
    relative: PathBuf,
    depth: usize,
    report: &mut ScanReport,
) -> Option<Frame> {
    if depth >= MAX_DEPTH {
        report.warn(&relative, WarningKind::DepthLimit);
        return None;
    }
    match frame
        .dir
        .open_dir_nofollow(name)
        .and_then(|dir| Frame::new(dir, relative.clone()))
    {
        Ok(child) => Some(child),
        Err(error) => {
            report.warn(&relative, error.into());
            None
        }
    }
}

fn visit_file(frame: &Frame, name: &Path, relative: &Path, walk: &mut Walk) {
    walk.report.files_seen += 1;
    if !is_audio_candidate(name) {
        return;
    }

    // Revalidación junto al descriptor del padre: ni el enlace ni su destino se abren.
    match frame.dir.symlink_metadata(name) {
        Ok(meta) if meta.is_file() => {
            let before = walk.report.files.len();
            record_file(&mut walk.report, relative, &meta);
            let sample = (before < walk.report.files.len()).then_some(before);
            walk.inventory.record(relative, &meta, sample);
        }
        Ok(_) => walk.report.warn(relative, WarningKind::Changed),
        Err(error) => walk.report.warn(relative, error.into()),
    }
}

fn record_file(report: &mut ScanReport, relative: &Path, metadata: &Metadata) {
    report.candidates += 1;
    if report.files.len() < FILE_PREVIEW_LIMIT {
        report.files.push(AudioSample {
            path: relative.to_string_lossy().into_owned(),
            size_bytes: metadata.len(),
            track_id: None,
        });
    }
    #[cfg(unix)]
    {
        use cap_std::fs::MetadataExt;
        if metadata.nlink() > 1 {
            report.hardlink_entries += 1;
        } else if let Some(bytes) = &mut report.bytes_without_hardlinks {
            *bytes = bytes.saturating_add(metadata.len());
        }
    }
}

#[cfg(test)]
mod tests;
