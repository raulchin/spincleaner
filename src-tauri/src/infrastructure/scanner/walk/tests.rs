use std::fs;

use tempfile::tempdir;

use super::*;

#[test]
fn only_regular_audio_candidates_are_sized_and_recursion_is_optional() {
    let tree = tempdir().unwrap();
    let base = tree.path();
    fs::create_dir(base.join("set")).unwrap();
    fs::write(base.join("track.MP3"), b"123").unwrap();
    fs::write(base.join("notes.txt"), b"ignore").unwrap();
    fs::write(base.join("set/demo.flac"), b"12345").unwrap();
    let shallow = scan(
        AuthorizedRoot::open(base).unwrap(),
        false,
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    let deep = scan(
        AuthorizedRoot::open(base).unwrap(),
        true,
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();

    assert_eq!((shallow.files_seen, shallow.candidates), (2, 1));
    assert_eq!((deep.files_seen, deep.candidates), (3, 2));
    assert!(deep.files.iter().any(|item| item.path
        == Path::new("set").join("demo.flac").to_string_lossy()
        && item.size_bytes == 5));
    #[cfg(unix)]
    assert_eq!(deep.bytes_without_hardlinks, Some(8));
}

#[test]
fn formats_are_candidates_by_case_insensitive_extension_only() {
    for name in [
        "track.MP3",
        "a.FlAc",
        "edit.wav",
        "a.ogg",
        "cut.m4a",
        "live.aac",
    ] {
        assert!(is_audio_candidate(Path::new(name)));
    }
    for name in ["a.mp3.html", "mp3", ".mp3", "demo.opus"] {
        assert!(!is_audio_candidate(Path::new(name)));
    }
}

#[test]
fn published_progress_can_cancel_cooperatively_and_keeps_partial_counts() {
    let tree = tempdir().unwrap();
    for index in 0..10 {
        fs::write(tree.path().join(format!("{index}.wav")), b"x").unwrap();
    }
    let stop = AtomicBool::new(false);
    let mut snapshots = Vec::new();
    let report = scan_at_interval(
        AuthorizedRoot::open(tree.path()).unwrap(),
        true,
        &stop,
        Duration::ZERO,
        |batch| {
            snapshots.push(batch.candidates);
            if batch.candidates == 3 {
                stop.store(true, Ordering::Relaxed);
            }
        },
    )
    .unwrap();
    assert_eq!(snapshots, [1, 2, 3]);
    assert_eq!(report.candidates, 3);
}

#[test]
fn cancellation_before_walk_produces_no_progress() {
    let tree = tempdir().unwrap();
    let report = scan(
        AuthorizedRoot::open(tree.path()).unwrap(),
        true,
        &AtomicBool::new(true),
        |_| panic!("No debía publicar"),
    )
    .unwrap();
    assert_eq!(report.candidates, 0);
}

#[test]
fn preview_is_bounded_without_truncating_counts() {
    let tree = tempdir().unwrap();
    for index in 0..(FILE_PREVIEW_LIMIT + 2) {
        fs::write(tree.path().join(format!("{index}.mp3")), []).unwrap();
    }
    let mut report = scan(
        AuthorizedRoot::open(tree.path()).unwrap(),
        false,
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    assert_eq!(report.files.len(), FILE_PREVIEW_LIMIT);
    assert_eq!(report.candidates, (FILE_PREVIEW_LIMIT + 2) as u64);
    let warnings_before = report.warning_count;
    for _ in 0..25 {
        report.warn(Path::new("unreadable"), WarningKind::PermissionDenied);
    }
    assert_eq!(report.warnings.len(), 20);
    assert_eq!(report.warning_count, warnings_before + 25);
}

#[test]
fn deleted_candidate_reports_its_path_and_processing_can_continue() {
    let tree = tempdir().unwrap();
    fs::write(tree.path().join("removed.mp3"), b"x").unwrap();
    fs::write(tree.path().join("kept.ogg"), b"abc").unwrap();
    let root = AuthorizedRoot::open(tree.path()).unwrap();
    let frame = Frame::new(root.dir, PathBuf::new()).unwrap();
    fs::remove_file(tree.path().join("removed.mp3")).unwrap();

    let mut walk = Walk::default();
    for name in ["removed.mp3", "kept.ogg"].map(Path::new) {
        visit_file(&frame, name, name, &mut walk);
    }
    let report = walk.report;
    assert_eq!((report.candidates, report.warning_count), (1, 1));
    assert_eq!(report.warnings[0].path, "removed.mp3");
    assert_eq!(report.warnings[0].kind, WarningKind::Changed);
    assert_eq!(report.files[0].size_bytes, 3);
}

#[test]
fn depth_limit_is_reported_and_does_not_scan_below_the_limit() {
    let tree = tempdir().unwrap();
    let mut path = tree.path().to_path_buf();
    for _ in 0..(MAX_DEPTH + 1) {
        path.push("nested");
        fs::create_dir(&path).unwrap();
    }
    fs::write(path.join("deep.wav"), b"non-audio").unwrap();
    let report = scan(
        AuthorizedRoot::open(tree.path()).unwrap(),
        true,
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    assert_eq!(report.candidates, 0);
    assert_eq!(report.warning_count, 1);
    assert_eq!(report.warnings[0].kind, WarningKind::DepthLimit);
}

#[test]
fn root_must_be_an_absolute_directory_without_parent_components() {
    let tree = tempdir().unwrap();
    let file = tree.path().join("file.ogg");
    fs::write(&file, []).unwrap();
    assert!(matches!(
        AuthorizedRoot::open(&file),
        Err(ScanError::InvalidFolder)
    ));
    assert!(matches!(
        AuthorizedRoot::open(Path::new("relative")),
        Err(ScanError::InvalidFolder)
    ));
    assert!(matches!(
        AuthorizedRoot::open(&tree.path().join("folder/..")),
        Err(ScanError::InvalidFolder)
    ));
}

#[cfg(unix)]
#[test]
fn a_directory_without_read_permission_does_not_abort_the_scan() {
    use std::os::unix::fs::PermissionsExt;

    let tree = tempdir().unwrap();
    let blocked = tree.path().join("blocked");
    fs::create_dir(&blocked).unwrap();
    fs::write(blocked.join("hidden.mp3"), []).unwrap();
    fs::write(tree.path().join("visible.ogg"), []).unwrap();
    fs::set_permissions(&blocked, fs::Permissions::from_mode(0o000)).unwrap();
    let access_is_denied = fs::read_dir(&blocked).is_err();
    let result = scan(
        AuthorizedRoot::open(tree.path()).unwrap(),
        true,
        &AtomicBool::new(false),
        |_| {},
    );
    fs::set_permissions(&blocked, fs::Permissions::from_mode(0o700)).unwrap();

    // Algunos entornos de pruebas ejecutan Cargo como root.
    if access_is_denied {
        let report = result.unwrap();
        assert_eq!(report.candidates, 1);
        assert!(
            report
                .warnings
                .iter()
                .any(|warning| warning.path == "blocked"
                    && warning.kind == WarningKind::PermissionDenied)
        );
    }
}

#[cfg(unix)]
#[test]
fn does_not_follow_links_to_directories_files_or_ancestors() {
    use std::os::unix::fs::symlink;

    let tree = tempdir().unwrap();
    let outside = tempdir().unwrap();
    fs::write(outside.path().join("outside.wav"), b"synthetic").unwrap();
    symlink(outside.path(), tree.path().join("outside")).unwrap();
    symlink(tree.path(), tree.path().join("cycle")).unwrap();
    symlink(
        outside.path().join("outside.wav"),
        tree.path().join("linked.wav"),
    )
    .unwrap();
    symlink("missing.flac", tree.path().join("broken.flac")).unwrap();
    fs::create_dir(outside.path().join("subdir")).unwrap();

    let report = scan(
        AuthorizedRoot::open(tree.path()).unwrap(),
        true,
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    assert_eq!(
        (
            report.symlinks_skipped,
            report.candidates,
            report.warning_count
        ),
        (4, 0, 0)
    );
    assert!(AuthorizedRoot::open(&tree.path().join("outside")).is_err());
    assert!(AuthorizedRoot::open(&tree.path().join("outside/subdir")).is_err());
}

#[cfg(unix)]
#[test]
fn rejects_directory_replaced_by_a_link_and_excludes_hardlinks_from_bytes() {
    use std::os::unix::fs::symlink;

    let tree = tempdir().unwrap();
    let outside = tempdir().unwrap();
    let subdir = tree.path().join("replaced");
    fs::create_dir(&subdir).unwrap();
    let root = AuthorizedRoot::open(tree.path()).unwrap();
    let frame = Frame::new(root.dir, PathBuf::new()).unwrap();
    fs::remove_dir(&subdir).unwrap();
    symlink(outside.path(), &subdir).unwrap();
    let mut report = ScanReport::default();
    assert!(
        descend(
            &frame,
            Path::new("replaced"),
            PathBuf::from("replaced"),
            0,
            &mut report
        )
        .is_none()
    );
    assert_eq!(report.warning_count, 1);

    fs::write(tree.path().join("one.wav"), b"x").unwrap();
    fs::hard_link(tree.path().join("one.wav"), tree.path().join("two.wav")).unwrap();
    fs::write(tree.path().join("single.wav"), b"abc").unwrap();
    let report = scan(
        AuthorizedRoot::open(tree.path()).unwrap(),
        true,
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    assert_eq!(
        (
            report.candidates,
            report.hardlink_entries,
            report.bytes_without_hardlinks
        ),
        (3, 2, Some(3))
    );
}
