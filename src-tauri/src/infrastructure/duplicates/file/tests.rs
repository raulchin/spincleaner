use super::*;

#[test]
fn hash_reads_every_byte_including_the_last_chunk() {
    let bytes = vec![1; 130_000];
    let mut changed = bytes.clone();
    changed[129_999] = 2;
    let token = AtomicBool::new(false);
    assert_eq!(
        stream_hash(&mut bytes.as_slice(), 130_000, &token).unwrap(),
        blake3::hash(&bytes)
    );
    assert_ne!(
        stream_hash(&mut changed.as_slice(), 130_000, &token).unwrap(),
        blake3::hash(&bytes)
    );
}

#[test]
fn hashing_checks_cancellation_between_chunks() {
    struct StopAfterRead<'a>(&'a AtomicBool);
    impl Read for StopAfterRead<'_> {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            buffer.fill(0);
            self.0.store(true, Ordering::Relaxed);
            Ok(buffer.len())
        }
    }
    let token = AtomicBool::new(false);
    let error = stream_hash(&mut StopAfterRead(&token), 130_000, &token).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::Interrupted);
}

#[cfg(unix)]
#[test]
fn never_reads_a_file_or_parent_replaced_by_a_symlink() {
    use cap_std::ambient_authority;
    use std::{fs, os::unix::fs::symlink};
    use tempfile::tempdir;
    let tree = tempdir().unwrap();
    let outside = tempdir().unwrap();
    let root = Dir::open_ambient_dir(tree.path(), ambient_authority()).unwrap();
    let folder = tree.path().join("folder");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("track.mp3"), b"one").unwrap();
    fs::write(outside.path().join("track.mp3"), b"two").unwrap();
    let make_candidate = || Candidate {
        path: "folder/track.mp3".into(),
        fingerprint: Fingerprint::of(&root.symlink_metadata("folder/track.mp3").unwrap()),
        sample: None,
    };
    let token = AtomicBool::new(false);
    let candidate = make_candidate();
    assert!(inspect(&root, &candidate, true, &token).is_ok());
    fs::rename(&folder, tree.path().join("old")).unwrap();
    symlink(outside.path(), &folder).unwrap();
    assert!(inspect(&root, &candidate, true, &token).is_err());

    fs::remove_file(&folder).unwrap();
    fs::rename(tree.path().join("old"), &folder).unwrap();
    fs::remove_file(folder.join("track.mp3")).unwrap();
    symlink(outside.path().join("track.mp3"), folder.join("track.mp3")).unwrap();
    assert!(inspect(&root, &candidate, true, &token).is_err());
}

#[cfg(unix)]
#[test]
fn a_same_size_replacement_is_not_accepted_as_the_original_inode() {
    use cap_std::ambient_authority;
    use std::fs;
    use tempfile::tempdir;

    let tree = tempdir().unwrap();
    let root = Dir::open_ambient_dir(tree.path(), ambient_authority()).unwrap();
    fs::write(tree.path().join("demo.wav"), b"one").unwrap();
    let candidate = Candidate {
        path: "demo.wav".into(),
        fingerprint: Fingerprint::of(&root.symlink_metadata("demo.wav").unwrap()),
        sample: None,
    };
    fs::write(tree.path().join("replacement"), b"two").unwrap();
    fs::rename(
        tree.path().join("replacement"),
        tree.path().join("demo.wav"),
    )
    .unwrap();
    let error = inspect(&root, &candidate, true, &AtomicBool::new(false))
        .err()
        .unwrap();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}
