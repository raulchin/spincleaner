use std::{fs, sync::atomic::AtomicBool};

use tempfile::tempdir;

use super::*;
use crate::infrastructure::scanner::{AuthorizedRoot, scan_with_tracks};

fn tracks(path: &std::path::Path) -> Arc<AuthorizedTracks> {
    let (_, files) = scan_with_tracks(
        AuthorizedRoot::open(path).unwrap(),
        true,
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    Arc::new(files)
}

fn track(file_id: u32) -> TrackId {
    TrackId {
        scan_id: 5,
        file_id,
    }
}

fn wave(ms: u32) -> Vec<u8> {
    let bytes = ms * 16;
    let mut data = b"RIFF".to_vec();
    data.extend((36 + bytes).to_le_bytes());
    data.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    data.extend(8000_u32.to_le_bytes());
    data.extend(16000_u32.to_le_bytes());
    data.extend(b"\x02\0\x10\0data");
    data.extend(bytes.to_le_bytes());
    data.resize(44 + bytes as usize, 0);
    data
}

#[test]
fn rejects_an_unknown_track_and_a_revoked_catalog() {
    let tree = tempdir().unwrap();
    let files = tracks(tree.path());
    let mut actor = Actor::default();
    assert_eq!(
        actor.load(track(0), files.clone()),
        Err(PlaybackError::UnknownTrack)
    );
    files.revoke();
    assert_eq!(
        actor.load(track(0), files),
        Err(PlaybackError::StaleSession)
    );
    assert_eq!(
        actor.control(1, Control::Stop),
        Err(PlaybackError::StaleSession)
    );
    assert_eq!(actor.state.phase, PlaybackPhase::Idle);
}

#[test]
fn reports_an_unsupported_file_then_rejects_previous_session_commands() {
    let tree = tempdir().unwrap();
    for file in ["a.wav", "b.wav"] {
        fs::write(tree.path().join(file), b"unknown data").unwrap();
    }
    let files = tracks(tree.path());
    let mut actor = Actor::default();
    actor.load(track(0), files.clone()).unwrap();
    assert_eq!(actor.state.error, Some(PlaybackError::UnsupportedFormat));
    let first = actor.state.session_id.unwrap();
    actor.load(track(1), files).unwrap();
    let second = actor.state.session_id.unwrap();
    assert_ne!(first, second);
    assert_eq!(actor.state.track, Some(track(1)));
    assert_eq!(
        actor.control(first, Control::Pause),
        Err(PlaybackError::StaleSession)
    );
    assert_eq!(
        actor.control(second, Control::Volume(101)),
        Err(PlaybackError::InvalidControl)
    );
    assert_eq!(
        actor.control(second, Control::Seek(0)),
        Err(PlaybackError::SeekUnavailable)
    );
}

#[test]
fn moved_or_replaced_paths_are_rejected_before_decoding() {
    let tree = tempdir().unwrap();
    let folder = tree.path().join("original");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("demo.wav"), wave(200)).unwrap();
    let files = tracks(&folder);
    fs::rename(&folder, tree.path().join("old")).unwrap();
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("demo.wav"), wave(200)).unwrap();
    let result = files.open(0);
    assert!(matches!(result, Err(PlaybackError::ChangedFile)));
}

#[test]
fn opened_decoder_can_seek_without_an_audio_device() {
    let tree = tempdir().unwrap();
    fs::write(tree.path().join("demo.wav"), wave(1000)).unwrap();
    let prepared = Prepared::open(tracks(tree.path()), 0, 500).ok().unwrap();
    assert!(prepared.seekable);
    assert_eq!(prepared.duration_ms, Some(1000));
}

#[test]
#[ignore = "requiere las muestras de scripts/audio-fixtures.sh"]
fn opens_codec_fixtures_with_the_production_seek_policy() {
    let folder = std::env::var_os("SPINCLEANER_PLAYBACK_FIXTURES").unwrap();
    let files = tracks(std::path::Path::new(&folder));
    for (id, extension) in ["aac", "flac", "m4a", "mp3", "ogg", "wav"]
        .into_iter()
        .enumerate()
    {
        let id = id as u32;
        assert_eq!(files.label(id).unwrap(), format!("fixture.{extension}"));
        let source = Prepared::open(files.clone(), id, 0).ok().unwrap();
        assert_eq!(source.seekable, extension != "mp3", "{extension}");
        assert!(
            source
                .duration_ms
                .is_some_and(|ms| (3900..=4200).contains(&ms))
        );
        if extension == "mp3" {
            assert!(matches!(
                Prepared::open(files.clone(), id, 2000),
                Err(PlaybackError::SeekUnavailable)
            ));
        } else {
            assert!(
                Prepared::open(files.clone(), id, 2000).is_ok(),
                "{extension}"
            );
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requiere salida ALSA disponible; reproduce únicamente silencio sintético"]
fn linux_audio_controls_switch_and_release_file_handles() {
    let tree = tempdir().unwrap();
    let first = tree.path().join("a.wav");
    let second = tree.path().join("b.wav");
    fs::write(&first, wave(4000)).unwrap();
    fs::write(&second, wave(2000)).unwrap();
    let files = tracks(tree.path());
    let mut actor = Actor::default();
    actor.load(track(0), files.clone()).unwrap();
    let id = actor.state.session_id.unwrap();
    assert_eq!(
        actor.state.phase,
        PlaybackPhase::Playing,
        "{:?}",
        actor.state
    );
    wait_for(&mut actor, |state| state.position_ms > 50);
    actor.control(id, Control::Pause).unwrap();
    assert_eq!(actor.state.phase, PlaybackPhase::Paused);
    let paused = actor.state.position_ms;
    std::thread::sleep(Duration::from_millis(100));
    actor.tick();
    assert_eq!(actor.state.position_ms, paused);
    actor.control(id, Control::Seek(1700)).unwrap();
    assert_eq!(
        (actor.state.phase, actor.state.position_ms),
        (PlaybackPhase::Paused, 1700)
    );
    actor.control(id, Control::Volume(0)).unwrap();
    actor.control(id, Control::Play).unwrap();
    wait_for(&mut actor, |state| state.position_ms > 1750);

    actor.load(track(1), files.clone()).unwrap();
    assert_eq!(actor.state.volume, 0);
    assert!(!open_fd(&first));
    let next = actor.state.session_id.unwrap();
    wait_for(&mut actor, |state| state.phase == PlaybackPhase::Ended);
    assert!(!open_fd(&second));

    actor.control(next, Control::Play).unwrap();
    assert_eq!(actor.state.phase, PlaybackPhase::Playing);
    actor.control(next, Control::Stop).unwrap();
    assert_eq!(actor.state.position_ms, 0);
    assert!(!open_fd(&second));

    actor.control(next, Control::Play).unwrap();
    files.revoke();
    actor.tick();
    assert_eq!(actor.state.phase, PlaybackPhase::Idle);
    assert!(!open_fd(&second));
}

#[cfg(target_os = "linux")]
fn wait_for(actor: &mut Actor, condition: impl Fn(&PlaybackState) -> bool) {
    let limit = Instant::now() + Duration::from_secs(5);
    while !condition(&actor.state) && Instant::now() < limit {
        std::thread::sleep(Duration::from_millis(10));
        actor.tick();
    }
    assert!(condition(&actor.state), "{:?}", actor.state);
}

#[cfg(target_os = "linux")]
fn open_fd(path: &std::path::Path) -> bool {
    fs::read_dir("/proc/self/fd")
        .unwrap()
        .flatten()
        .any(|entry| entry.path().read_link().is_ok_and(|target| target == path))
}
