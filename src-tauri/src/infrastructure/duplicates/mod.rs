mod file;
mod grouping;
mod metadata;
mod tracks;
mod trash_checks;
pub use tracks::{AuthorizedTracks, TrackInput};

use std::{
    collections::{HashMap, HashSet},
    io,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use cap_std::fs::{Dir, Metadata};

use crate::domain::{
    duplicates::{AudioMetadata, MatchFile},
    scanner::{ScanReport, WarningKind},
};
use file::{Fingerprint, inspect};

const MAX_FILES: usize = 25_000;
const PATH_BUDGET: usize = 16 * 1024 * 1024;

struct Candidate {
    path: PathBuf,
    fingerprint: Fingerprint,
    sample: Option<usize>,
}

#[cfg(test)]
mod tests;

#[derive(Default)]
pub struct Inventory {
    files: Vec<Candidate>,
    path_bytes: usize,
    omitted: u64,
}

struct Analyzed {
    row: MatchFile,
    digest: Option<blake3::Hash>,
    eligible_bytes: Option<u64>,
}

impl Inventory {
    pub fn record(&mut self, path: &Path, metadata: &Metadata, sample: Option<usize>) {
        let bytes = path.as_os_str().len();
        if self.files.len() >= MAX_FILES || self.path_bytes.saturating_add(bytes) > PATH_BUDGET {
            self.omitted += 1;
            return;
        }
        self.path_bytes += bytes;
        self.files.push(Candidate {
            path: path.to_path_buf(),
            fingerprint: Fingerprint::of(metadata),
            sample,
        });
    }

    pub fn analyze(
        mut self,
        root: &Dir,
        root_copyable: bool,
        cancelled: &AtomicBool,
        report: &mut ScanReport,
        mut progress: impl FnMut(&ScanReport),
    ) -> Vec<TrackRecord> {
        if cancelled.load(Ordering::Relaxed) {
            return Vec::new();
        }
        self.files.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        let indexed = self.files.len();
        let aliases = self.keep_distinct_files();
        let sizes = size_counts(&self.files);
        let mut results = Vec::new();
        report.analysis_total = Some(self.files.len());
        progress(report);
        for candidate in self.files {
            if cancelled.load(Ordering::Relaxed) {
                break;
            }
            let hash = sizes
                .get(&candidate.fingerprint.size)
                .is_some_and(|count| *count > 1);
            collect(root, cancelled, report, candidate, hash, &mut results);
            progress(report);
        }
        let (analyzed, tracks): (Vec<_>, Vec<_>) = results.into_iter().unzip();
        if !cancelled.load(Ordering::Relaxed) || !analyzed.is_empty() {
            report.duplicates = Some(Arc::new(grouping::build(
                analyzed,
                indexed,
                self.omitted,
                aliases,
                root_copyable,
            )));
        }
        tracks
    }

    fn keep_distinct_files(&mut self) -> usize {
        let before = self.files.len();
        let mut seen = HashSet::new();
        self.files
            .retain(|item| item.fingerprint.identity().is_none_or(|id| seen.insert(id)));
        before - self.files.len()
    }
}

fn size_counts(files: &[Candidate]) -> HashMap<u64, usize> {
    let mut groups = HashMap::new();
    for file in files {
        *groups.entry(file.fingerprint.size).or_default() += 1;
    }
    groups
}

fn collect(
    root: &Dir,
    cancelled: &AtomicBool,
    report: &mut ScanReport,
    candidate: Candidate,
    hash: bool,
    results: &mut Vec<(Analyzed, TrackRecord)>,
) {
    match inspect(root, &candidate, hash, cancelled) {
        Ok(observed) => {
            let metadata = observed.metadata.unwrap_or_else(|| {
                report.warn(&candidate.path, WarningKind::MetadataUnavailable);
                AudioMetadata::default()
            });
            let id = results.len() as u32;
            if let Some(sample) = candidate
                .sample
                .and_then(|index| report.files.get_mut(index))
            {
                sample.track_id = Some(id);
            }
            let analyzed = analyzed_row(&candidate, metadata, observed.digest, id);
            let track = TrackRecord::new(candidate, &analyzed.row.metadata, observed.digest);
            results.push((analyzed, track));
        }
        Err(error)
            if error.kind() == io::ErrorKind::Interrupted && cancelled.load(Ordering::Relaxed) =>
        {
            return;
        }
        Err(error) => report.warn(
            &candidate.path,
            match error.kind() {
                io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof => WarningKind::Changed,
                _ => error.into(),
            },
        ),
    }
    report.analysis_processed += 1;
}

use tracks::TrackRecord;

fn analyzed_row(
    candidate: &Candidate,
    metadata: AudioMetadata,
    digest: Option<blake3::Hash>,
    id: u32,
) -> Analyzed {
    let fingerprint = &candidate.fingerprint;
    let display = candidate.path.to_string_lossy();
    Analyzed {
        row: MatchFile {
            id,
            copyable: candidate.path.to_str().is_some(),
            path: display.into_owned(),
            size_bytes: fingerprint.size,
            hardlinked: fingerprint.hardlinked(),
            metadata,
        },
        digest,
        eligible_bytes: fingerprint.eligible_bytes(),
    }
}
