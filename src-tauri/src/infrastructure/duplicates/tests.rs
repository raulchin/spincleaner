use std::{fs, path::Path};

use tempfile::tempdir;

use crate::{
    domain::duplicates::DuplicateReport,
    infrastructure::scanner::{AuthorizedRoot, scan},
};

use super::*;

// PCM mono de 8 kHz y LIST/INFO construidos en memoria, sin depender de códecs externos.
fn wave(title_artist: Option<(&str, &str)>, samples: usize) -> Vec<u8> {
    fn chunk(data: &mut Vec<u8>, id: &[u8; 4], value: &[u8]) {
        data.extend(id);
        data.extend((value.len() as u32).to_le_bytes());
        data.extend(value);
        if !value.len().is_multiple_of(2) {
            data.push(0);
        }
    }
    let mut wave = b"WAVE".to_vec();
    let mut fmt = vec![1, 0, 1, 0];
    fmt.extend(8000_u32.to_le_bytes());
    fmt.extend(16000_u32.to_le_bytes());
    fmt.extend([2, 0, 16, 0]);
    chunk(&mut wave, b"fmt ", &fmt);
    if let Some((title, artist)) = title_artist {
        let mut info = b"INFO".to_vec();
        chunk(&mut info, b"INAM", format!("{title}\0").as_bytes());
        chunk(&mut info, b"IART", format!("{artist}\0").as_bytes());
        chunk(&mut wave, b"LIST", &info);
    }
    chunk(&mut wave, b"data", &vec![0; samples * 2]);
    let mut riff = Vec::new();
    chunk(&mut riff, b"RIFF", &wave);
    riff
}

fn run(path: &Path) -> Arc<DuplicateReport> {
    scan(
        AuthorizedRoot::open(path).unwrap(),
        true,
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap()
    .duplicates
    .unwrap()
}

#[test]
fn renamed_identical_files_group_but_same_size_different_bytes_do_not() {
    let tree = tempdir().unwrap();
    for (name, bytes) in [
        ("b.WAV", b"one"),
        ("a.mp3", b"one"),
        ("c.wav", b"two"),
        ("d.wav", b"dos"),
    ] {
        fs::write(tree.path().join(name), bytes).unwrap();
    }
    fs::write(tree.path().join("unique.wav"), b"unique-length").unwrap();
    let report = run(tree.path());
    assert_eq!(report.hashed, 4);
    assert_eq!(report.exact.len(), 1);
    assert!(report.possible.is_empty());
    let files = &report.exact[0].files;
    assert_eq!(
        files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        ["a.mp3", "b.WAV"]
    );
    assert!(files[0].metadata.title.is_none());
    #[cfg(unix)]
    assert_eq!(report.recoverable_bytes, Some(3));
}

#[test]
fn lofty_metadata_normalizes_unicode_and_keeps_dj_versions_distinct() {
    let tree = tempdir().unwrap();
    let base = wave(Some(("Café del Mar", "Straße")), 8000);
    fs::write(tree.path().join("a.wav"), &base).unwrap();
    fs::write(tree.path().join("b-copy.wav"), &base).unwrap();
    fs::write(
        tree.path().join("c.wav"),
        wave(Some(("CAFE\u{301}   DEL MAR", "STRASSE")), 8080),
    )
    .unwrap();
    for qualifier in ["Remix", "Live", "Extended", "Intro", "Radio Edit"] {
        let title = format!("Café del Mar ({qualifier})");
        fs::write(
            tree.path().join(format!("{qualifier}.wav")),
            wave(Some((&title, "Straße")), 8000),
        )
        .unwrap();
    }
    fs::write(tree.path().join("missing.wav"), wave(None, 8000)).unwrap();

    let report = run(tree.path());
    assert_eq!(report.exact.len(), 1);
    assert_eq!(report.possible.len(), 1);
    let files = &report.possible[0].files;
    assert_eq!(
        files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        ["a.wav", "c.wav"]
    );
    let metadata = &files[0].metadata;
    assert_eq!(metadata.title.as_deref(), Some("Café del Mar"));
    assert_eq!(metadata.artist.as_deref(), Some("Straße"));
    assert_eq!(metadata.duration_ms, Some(1000));
    assert_eq!(metadata.bitrate_kbps, Some(128));
    assert_eq!(metadata.sample_rate_hz, Some(8000));
    assert_eq!(metadata.channels, Some(1));
}

#[test]
fn valid_untagged_audio_has_properties_but_no_title_or_artist() {
    let tree = tempdir().unwrap();
    let data = wave(None, 8000);
    fs::write(tree.path().join("a.wav"), &data).unwrap();
    fs::write(tree.path().join("b.wav"), &data).unwrap();
    let report = run(tree.path());
    let file = &report.exact[0].files[0];
    assert!(file.metadata.title.is_none());
    assert!(file.metadata.artist.is_none());
    assert_eq!(file.metadata.duration_ms, Some(1000));
    assert!(report.possible.is_empty());
}

#[cfg(unix)]
#[test]
fn hardlink_aliases_never_form_duplicates_or_add_recoverable_bytes() {
    let tree = tempdir().unwrap();
    let base = tree.path().join("a.wav");
    fs::write(&base, b"1234").unwrap();
    fs::hard_link(&base, tree.path().join("b.wav")).unwrap();
    let report = run(tree.path());
    assert!(report.exact.is_empty());
    assert_eq!(report.hashed, 0);
    assert_eq!(report.aliases, 1);

    fs::copy(&base, tree.path().join("c.wav")).unwrap();
    let report = run(tree.path());
    assert_eq!(report.exact[0].files.len(), 2);
    assert_eq!(report.analyzed, 2);
    assert_eq!(report.recoverable_bytes, Some(0));
    assert!(report.exact[0].files[0].hardlinked);
}

#[cfg(unix)]
#[test]
fn estimate_does_not_count_unallocated_sparse_bytes() {
    let tree = tempdir().unwrap();
    for name in ["a.wav", "b.wav"] {
        fs::File::create(tree.path().join(name))
            .unwrap()
            .set_len(1024 * 1024)
            .unwrap();
    }
    let report = run(tree.path());
    assert_eq!(report.exact[0].files[0].size_bytes, 1024 * 1024);
    assert_eq!(report.recoverable_bytes, Some(0));
}

#[test]
fn cancellation_during_analysis_retains_verified_groups_only() {
    let tree = tempdir().unwrap();
    for name in ["a.wav", "b.wav", "c.wav"] {
        fs::write(tree.path().join(name), b"1234").unwrap();
    }
    let dir = Dir::open_ambient_dir(tree.path(), cap_std::ambient_authority()).unwrap();
    let mut inventory = Inventory::default();
    for name in ["a.wav", "b.wav", "c.wav"] {
        inventory.record(Path::new(name), &dir.symlink_metadata(name).unwrap(), None);
    }
    let mut report = ScanReport::default();
    let token = AtomicBool::new(false);
    inventory.analyze(&dir, true, &token, &mut report, |batch| {
        if batch.analysis_processed == 2 {
            token.store(true, Ordering::Relaxed);
        }
    });
    let partial = report.duplicates.unwrap();
    assert_eq!(
        (report.analysis_total, report.analysis_processed),
        (Some(3), 2)
    );
    assert_eq!(partial.exact[0].files.len(), 2);
    assert_eq!(partial.analyzed, 2);
}

#[test]
fn inventory_explains_omissions_at_path_memory_limit() {
    let tree = tempdir().unwrap();
    let path = tree.path().join("demo.wav");
    fs::write(&path, b"test").unwrap();
    let dir = Dir::open_ambient_dir(tree.path(), cap_std::ambient_authority()).unwrap();
    let mut inventory = Inventory {
        path_bytes: PATH_BUDGET,
        ..Inventory::default()
    };
    inventory.record(
        Path::new("demo.wav"),
        &dir.symlink_metadata("demo.wav").unwrap(),
        None,
    );
    let mut report = ScanReport::default();
    inventory.analyze(&dir, true, &AtomicBool::new(false), &mut report, |_| {});
    let summary = report.duplicates.unwrap();
    assert_eq!((summary.indexed, summary.omitted), (0, 1));
}

// Admite validar contenedores generados con herramientas locales sin exigirlas para cargo test.
#[test]
#[ignore = "requiere fixtures sintéticos externos MP3, FLAC, WAV, OGG, M4A y AAC"]
fn reads_linux_format_fixtures() {
    let folder = std::env::var_os("SPINCLEANER_AUDIO_FIXTURES").unwrap();
    let directory = Path::new(&folder).join("originals");
    let original = run(&directory);
    assert_eq!(original.analyzed, 6);
    assert!(original.exact.is_empty());
    let copy = Path::new(&folder).join("pairs");
    let report = run(&copy);
    assert_eq!(report.exact.len(), 6);
    for group in &report.exact {
        let row = &group.files[0];
        eprintln!("{}: {:?}", row.path, row.metadata);
        assert!(row.metadata.sample_rate_hz.is_some(), "{}", row.path);
        assert!(row.metadata.channels.is_some(), "{}", row.path);
    }
}
