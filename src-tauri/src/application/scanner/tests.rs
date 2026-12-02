use super::*;

#[test]
fn drop_releases_picker_without_creating_a_session() {
    let scanner = Scanner::default();
    let selection = scanner.reserve_picker().unwrap();
    assert!(matches!(scanner.reserve_picker(), Err(ScanError::Busy)));
    drop(selection);
    assert!(matches!(scanner.status(1), Err(ScanError::UnknownSession)));
    assert!(scanner.reserve_picker().is_ok());
}

#[test]
fn one_active_scan_with_monotonic_ids_and_partial_cancelled_report() {
    let scanner = Scanner::default();
    let (first, token) = scanner
        .reserve_picker()
        .unwrap()
        .begin("/synthetic".into(), true)
        .unwrap();
    assert!(matches!(scanner.reserve_picker(), Err(ScanError::Busy)));
    assert!(matches!(
        scanner.cancel(first.id + 1),
        Err(ScanError::UnknownSession)
    ));
    assert!(!token.load(Ordering::Relaxed));

    let partial = ScanReport {
        candidates: 3,
        ..ScanReport::default()
    };
    scanner.publish(first.id, &partial).unwrap();
    assert_eq!(scanner.status(first.id).unwrap().report.candidates, 3);
    assert_eq!(
        scanner.cancel(first.id).unwrap().phase,
        ScanPhase::Cancelling
    );
    assert!(token.load(Ordering::Relaxed));
    assert!(matches!(scanner.reserve_picker(), Err(ScanError::Busy)));

    scanner.finish(first.id, Ok(partial)).unwrap();
    let finished = scanner.status(first.id).unwrap();
    assert_eq!(
        (finished.phase, finished.report.candidates),
        (ScanPhase::Cancelled, 3)
    );
    let (next, _) = scanner
        .reserve_picker()
        .unwrap()
        .begin("/synthetic".into(), false)
        .unwrap();
    assert!(next.id > first.id);
    assert!(matches!(
        scanner.status(first.id),
        Err(ScanError::UnknownSession)
    ));
}

#[test]
fn worker_error_finishes_session_and_completed_scan_cannot_be_cancelled() {
    let scanner = Scanner::default();
    let (first, _) = scanner
        .reserve_picker()
        .unwrap()
        .begin("/synthetic".into(), true)
        .unwrap();
    scanner
        .finish(first.id, Err(ScanError::FolderUnreadable))
        .unwrap();
    let failed = scanner.status(first.id).unwrap();
    assert_eq!(failed.phase, ScanPhase::Failed);
    assert_eq!(failed.error, Some(ScanError::FolderUnreadable));

    let (next, stop) = scanner
        .reserve_picker()
        .unwrap()
        .begin("/synthetic".into(), false)
        .unwrap();
    scanner.finish(next.id, Ok(ScanReport::default())).unwrap();
    assert_eq!(scanner.cancel(next.id).unwrap().phase, ScanPhase::Completed);
    assert!(!stop.load(Ordering::Relaxed));
}
