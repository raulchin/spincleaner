use std::{
    fs,
    path::{Path, PathBuf},
};

use tempfile::{TempDir, tempdir};

use crate::{
    application::scanner::Scanner,
    domain::playback::PlaybackError,
    infrastructure::scanner::{AuthorizedRoot, scan_with_tracks},
};

use super::*;

#[derive(Default)]
struct FakeTrash {
    calls: Vec<PathBuf>,
    fail: Option<&'static str>,
    leave_source: bool,
}

impl TrashAdapter for &mut FakeTrash {
    fn move_to_trash(&mut self, path: &Path) -> Result<(), TrashError> {
        self.calls.push(path.to_owned());
        if path
            .file_name()
            .is_some_and(|name| Some(name) == self.fail.map(std::ffi::OsStr::new))
        {
            return Err(TrashError::TrashUnavailable);
        }
        if !self.leave_source {
            // Reversible en el fixture: nunca llama al portal, no borra el archivo.
            fs::rename(path, path.with_extension("fake-trash")).unwrap();
        }
        Ok(())
    }
}

fn scan(folder: &Path) -> (Scanner, u32) {
    let scanner = Scanner::default();
    let root = AuthorizedRoot::open(folder).unwrap();
    let (snapshot, cancel) = scanner
        .reserve_picker()
        .unwrap()
        .begin(root.label(), true)
        .unwrap();
    let result = scan_with_tracks(root, true, &cancel, |_| {});
    scanner.finish_with_tracks(snapshot.id, result).unwrap();
    (scanner, snapshot.id)
}

fn fixture() -> (TempDir, Scanner, u32) {
    let temp = tempdir().unwrap();
    for name in ["a.wav", "b.wav", "c.wav"] {
        fs::write(temp.path().join(name), b"exact bytes").unwrap();
    }
    fs::write(temp.path().join("different.wav"), b"other bytes").unwrap();
    let (scanner, id) = scan(temp.path());
    (temp, scanner, id)
}

#[test]
fn passes_the_verified_scan_entry_to_the_file_manager_adapter() {
    let temp = tempdir().unwrap();
    let parent = temp.path().join("Subcarpeta #1");
    fs::create_dir(&parent).unwrap();
    let file = parent.join("track.wav");
    fs::write(&file, b"synthetic bytes").unwrap();
    let (scanner, scan_id) = scan(temp.path());
    let mut opened = None;

    open_location(&scanner, scan_id, 0, |path| {
        opened = Some(path.to_owned());
        Ok(())
    })
    .unwrap();

    assert_eq!(opened.as_deref(), Some(file.as_path()));
    assert_eq!(
        open_location(&scanner, scan_id, 0, |_| Err(LocationError::OpenFailed)),
        Err(LocationError::OpenFailed)
    );
}

#[test]
fn rejects_unknown_or_stale_ids_and_replaced_files() {
    let (temp, scanner, scan_id) = fixture();
    let never = |_: &Path| panic!("No se debe invocar el gestor de archivos");
    assert_eq!(
        open_location(&scanner, scan_id + 1, 0, never),
        Err(LocationError::StaleSession)
    );
    assert_eq!(
        open_location(&scanner, scan_id, 99, never),
        Err(LocationError::UnknownTrack)
    );
    fs::rename(temp.path().join("a.wav"), temp.path().join("saved.wav")).unwrap();
    fs::write(temp.path().join("a.wav"), b"exact bytes").unwrap();
    assert_eq!(
        open_location(&scanner, scan_id, 0, never),
        Err(LocationError::ChangedFile)
    );
}

#[test]
fn rejects_a_parent_replaced_by_a_symlink_even_with_the_same_file() {
    let temp = tempdir().unwrap();
    let outside = tempdir().unwrap();
    let parent = temp.path().join("sub");
    let displaced = outside.path().join("sub");
    fs::create_dir(&parent).unwrap();
    fs::write(parent.join("track.wav"), b"synthetic bytes").unwrap();
    let (scanner, scan_id) = scan(temp.path());

    fs::rename(&parent, &displaced).unwrap();
    std::os::unix::fs::symlink(&displaced, &parent).unwrap();
    assert_eq!(
        open_location(&scanner, scan_id, 0, |_| panic!(
            "No se debe abrir el enlace"
        )),
        Err(LocationError::ChangedFile)
    );
}

fn plan(lease: &TrashLease, ids: Vec<u32>) -> Plan {
    let plans = TrashPlans::default();
    let preview = plans.preview(lease, ids).unwrap();
    plans.consume(lease.id, &preview.token, true).unwrap()
}

#[test]
fn requires_explicit_current_single_use_confirmation() {
    let (temp, scanner, id) = fixture();
    let lease = scanner.reserve_trash(id).unwrap();
    let plans = TrashPlans::default();
    let preview = plans.preview(&lease, vec![1]).unwrap();
    assert_eq!(
        preview.items[0].path,
        temp.path().join("b.wav").to_str().unwrap()
    );
    assert!(matches!(
        plans.consume(id, &preview.token, false),
        Err(TrashError::InvalidPreview)
    ));
    assert!(matches!(
        plans.consume(id + 1, &preview.token, true),
        Err(TrashError::InvalidPreview)
    ));
    let replacement = plans.preview(&lease, vec![0]).unwrap();
    assert!(matches!(
        plans.consume(id, &preview.token, true),
        Err(TrashError::InvalidPreview)
    ));
    plans.discard(id, &replacement.token).unwrap();
    assert!(matches!(
        plans.consume(id, &replacement.token, true),
        Err(TrashError::InvalidPreview)
    ));
    let next = plans.preview(&lease, vec![0]).unwrap();
    plans.consume(id, &next.token, true).unwrap();
    assert!(matches!(
        plans.consume(id, &next.token, true),
        Err(TrashError::InvalidPreview)
    ));
}

#[test]
fn rejects_all_copies_non_exact_ids_and_invalid_selection() {
    let (_temp, scanner, id) = fixture();
    let lease = scanner.reserve_trash(id).unwrap();
    let plans = TrashPlans::default();
    assert!(matches!(
        plans.preview(&lease, vec![0, 1, 2]),
        Err(TrashError::LastCopy)
    ));
    assert!(matches!(
        plans.preview(&lease, vec![3]),
        Err(TrashError::NotExact)
    ));
    assert!(matches!(
        plans.preview(&lease, vec![400]),
        Err(TrashError::NotExact)
    ));
    assert!(matches!(
        plans.preview(&lease, vec![0, 0]),
        Err(TrashError::InvalidSelection)
    ));
    assert!(matches!(
        plans.preview(&lease, vec![]),
        Err(TrashError::InvalidSelection)
    ));
    assert!(matches!(
        plans.preview(&lease, (0..101).collect()),
        Err(TrashError::InvalidSelection)
    ));
}

#[test]
fn returns_partial_errors_and_updates_results_without_revoking_the_keeper() {
    let (temp, scanner, id) = fixture();
    let lease = scanner.reserve_trash(id).unwrap();
    let plan = plan(&lease, vec![0, 1]);
    let mut fake = FakeTrash {
        fail: Some("a.wav"),
        ..FakeTrash::default()
    };
    let batch = execute(lease, plan, &mut fake).unwrap();
    assert_eq!(fake.calls.len(), 2);
    assert_eq!(batch.outcomes[0].error, Some(TrashError::TrashUnavailable));
    assert!(batch.outcomes[1].moved);
    assert!(temp.path().join("a.wav").is_file());
    assert!(temp.path().join("b.fake-trash").is_file());
    assert!(temp.path().join("c.wav").is_file());
    let report = batch.snapshot.report;
    assert_eq!(report.candidates, 3);
    assert!(!report.files.iter().any(|file| file.track_id == Some(1)));
    let groups = report.duplicates.unwrap();
    assert_eq!(
        groups.exact[0]
            .files
            .iter()
            .map(|file| file.id)
            .collect::<Vec<_>>(),
        [0, 2]
    );
    assert_eq!(groups.recoverable_bytes, Some(11));
    let catalog = scanner.tracks(id).unwrap();
    assert!(catalog.label(2).is_ok());
    assert_eq!(catalog.label(1), Err(PlaybackError::UnknownTrack));
}

#[test]
fn a_lost_keeper_blocks_every_remaining_move() {
    let (temp, scanner, id) = fixture();
    let lease = scanner.reserve_trash(id).unwrap();
    let plan = plan(&lease, vec![0, 1]);
    fs::rename(
        temp.path().join("c.wav"),
        temp.path().join("c-retained.wav"),
    )
    .unwrap();
    let mut fake = FakeTrash::default();
    let batch = execute(lease, plan, &mut fake).unwrap();
    assert!(fake.calls.is_empty());
    assert!(
        batch
            .outcomes
            .iter()
            .all(|result| result.error == Some(TrashError::NoVerifiedCopy))
    );
}

#[test]
fn a_target_replaced_by_a_symlink_or_changed_content_is_not_moved() {
    let (temp, scanner, id) = fixture();
    let outside = tempdir().unwrap();
    let protected = outside.path().join("external.wav");
    fs::write(&protected, b"exact bytes").unwrap();
    let lease = scanner.reserve_trash(id).unwrap();
    let plan = plan(&lease, vec![0, 1]);
    fs::rename(temp.path().join("a.wav"), temp.path().join("old.wav")).unwrap();
    std::os::unix::fs::symlink(&protected, temp.path().join("a.wav")).unwrap();
    fs::write(temp.path().join("b.wav"), b"other bytes").unwrap();
    let mut fake = FakeTrash::default();
    let batch = execute(lease, plan, &mut fake).unwrap();
    assert!(fake.calls.is_empty());
    assert!(
        batch
            .outcomes
            .iter()
            .all(|result| result.error == Some(TrashError::ChangedFile))
    );
    assert_eq!(fs::read(protected).unwrap(), b"exact bytes");
}

#[test]
fn unconfirmed_adapter_response_is_not_counted_as_success() {
    let (temp, scanner, id) = fixture();
    let lease = scanner.reserve_trash(id).unwrap();
    let plan = plan(&lease, vec![1]);
    let mut fake = FakeTrash {
        leave_source: true,
        ..FakeTrash::default()
    };
    let batch = execute(lease, plan, &mut fake).unwrap();
    assert!(temp.path().join("b.wav").exists());
    assert!(!batch.outcomes[0].moved);
    assert_eq!(batch.outcomes[0].error, Some(TrashError::Unconfirmed));
    assert_eq!(
        scanner.tracks(id).unwrap().label(1),
        Err(PlaybackError::UnknownTrack)
    );
}

#[test]
fn protects_dj_paths_exports_and_hardlinks() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    fs::create_dir_all(root.join("USB/PIONEER/rekordbox")).unwrap();
    fs::create_dir_all(root.join("USB/Contents")).unwrap();
    fs::create_dir(root.join("rekordbox")).unwrap();
    fs::write(root.join("USB/Contents/track.wav"), b"exact bytes").unwrap();
    fs::write(root.join("rekordbox/a.wav"), b"exact bytes").unwrap();
    fs::write(root.join("solo.wav"), b"exact bytes").unwrap();
    fs::hard_link(root.join("solo.wav"), root.join("z.wav")).unwrap();
    let (scanner, id) = scan(root);
    let lease = scanner.reserve_trash(id).unwrap();
    let plans = TrashPlans::default();
    for (row, reason) in [
        (0, TrashError::ProtectedPath),
        (1, TrashError::ProtectedPath),
        (2, TrashError::Hardlinked),
    ] {
        assert!(matches!(plans.preview(&lease, vec![row]), Err(error) if error == reason));
    }
}

#[test]
fn blocks_new_scans_and_audio_until_guard_releases_even_on_early_exit() {
    let (_temp, scanner, id) = fixture();
    let catalog = scanner.tracks(id).unwrap();
    let mut lease = scanner.reserve_trash(id).unwrap();
    assert!(matches!(
        scanner.reserve_picker(),
        Err(crate::domain::scanner::ScanError::Busy)
    ));
    assert!(matches!(scanner.reserve_trash(id), Err(TrashError::Busy)));
    lease.suspend_audio();
    assert_eq!(catalog.label(0), Err(PlaybackError::Busy));
    drop(lease);
    assert!(catalog.label(0).is_ok());
    assert!(scanner.reserve_picker().is_ok());
}
