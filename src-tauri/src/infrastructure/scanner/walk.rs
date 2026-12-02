use std::{
    io,
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

use cap_fs_ext::DirExt;
use cap_std::fs::{Dir, DirEntry, Metadata, ReadDir};

use super::AuthorizedRoot;
use crate::domain::scanner::{
    AudioSample, ScanError, ScanReport, ScanWarning, WarningKind, is_audio_candidate,
};

const MAX_DEPTH: usize = 64;
const FILE_PREVIEW_LIMIT: usize = 100;
const WARNING_PREVIEW_LIMIT: usize = 20;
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

pub fn scan(
    root: AuthorizedRoot,
    recursive: bool,
    cancelled: &AtomicBool,
    publish: impl FnMut(&ScanReport),
) -> Result<ScanReport, ScanError> {
    scan_at_interval(root, recursive, cancelled, PROGRESS_INTERVAL, publish)
}

fn scan_at_interval(
    root: AuthorizedRoot,
    recursive: bool,
    cancelled: &AtomicBool,
    interval: Duration,
    mut publish: impl FnMut(&ScanReport),
) -> Result<ScanReport, ScanError> {
    let mut report = ScanReport::default();
    if cancelled.load(Ordering::Relaxed) {
        return Ok(report);
    }
    let top = Frame::new(root.dir, PathBuf::new()).map_err(|_| ScanError::FolderUnreadable)?;
    let mut stack = vec![top];
    let mut last_progress = Instant::now();
    while !cancelled.load(Ordering::Relaxed) && !stack.is_empty() {
        advance(&mut stack, recursive, &mut report);
        if last_progress.elapsed() >= interval {
            publish(&report);
            last_progress = Instant::now();
        }
    }
    Ok(report)
}

fn advance(stack: &mut Vec<Frame>, recursive: bool, report: &mut ScanReport) {
    let depth = stack.len() - 1;
    let Some(frame) = stack.last_mut() else {
        return;
    };
    match frame.entries.next() {
        Some(Ok(entry)) => {
            if let Some(child) = visit(frame, entry, recursive, depth, report) {
                stack.push(child);
            }
        }
        Some(Err(error)) => warn(report, &frame.relative, error.into()),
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
    report: &mut ScanReport,
) -> Option<Frame> {
    let name = entry.file_name();
    let name = Path::new(&name);
    let mut components = name.components();
    if !matches!(
        (components.next(), components.next()),
        (Some(Component::Normal(_)), None)
    ) {
        warn(report, &frame.relative, WarningKind::Io);
        return None;
    }
    let relative = frame.relative.join(name);
    match entry.file_type() {
        Ok(kind) if kind.is_symlink() => report.symlinks_skipped += 1,
        Ok(kind) if kind.is_dir() && recursive => {
            return descend(frame, name, relative, depth, report);
        }
        Ok(kind) if kind.is_file() => visit_file(frame, name, &relative, report),
        Ok(_) => {}
        Err(error) => warn(report, &relative, error.into()),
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
        warn(report, &relative, WarningKind::DepthLimit);
        return None;
    }
    match frame
        .dir
        .open_dir_nofollow(name)
        .and_then(|dir| Frame::new(dir, relative.clone()))
    {
        Ok(child) => Some(child),
        Err(error) => {
            warn(report, &relative, error.into());
            None
        }
    }
}

fn visit_file(frame: &Frame, name: &Path, relative: &Path, report: &mut ScanReport) {
    report.files_seen += 1;
    if !is_audio_candidate(name) {
        return;
    }

    // Revalidación junto al descriptor del padre: ni el enlace ni su destino se abren.
    match frame.dir.symlink_metadata(name) {
        Ok(meta) if meta.is_file() => record_file(report, relative, &meta),
        Ok(_) => warn(report, relative, WarningKind::Changed),
        Err(error) => warn(report, relative, error.into()),
    }
}

fn record_file(report: &mut ScanReport, relative: &Path, metadata: &Metadata) {
    report.candidates += 1;
    if report.files.len() < FILE_PREVIEW_LIMIT {
        report.files.push(AudioSample {
            path: relative.to_string_lossy().into_owned(),
            size_bytes: metadata.len(),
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

fn warn(report: &mut ScanReport, path: &Path, kind: WarningKind) {
    report.warning_count += 1;
    if report.warnings.len() < WARNING_PREVIEW_LIMIT {
        let path = if path.as_os_str().is_empty() {
            Path::new(".")
        } else {
            path
        };
        report.warnings.push(ScanWarning {
            path: path.to_string_lossy().into_owned(),
            kind,
        });
    }
}

#[cfg(test)]
mod tests;
