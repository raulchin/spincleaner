use std::{
    io::{self, BufReader, Read, Seek, SeekFrom},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use cap_std::fs::File;
use lofty::{file::FileType, probe::Probe};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source, decoder::DecoderError};

use super::duplicates::{AuthorizedTracks, TrackInput};
use crate::domain::playback::PlaybackError;

pub struct Prepared {
    decoder: Decoder<BufReader<TrackReader>>,
    pub duration_ms: Option<u64>,
    pub seekable: bool,
    read_failed: Arc<AtomicBool>,
}

impl Prepared {
    pub fn open(
        tracks: Arc<AuthorizedTracks>,
        id: u32,
        position: u64,
    ) -> Result<Self, PlaybackError> {
        let TrackInput {
            mut file,
            size,
            hint,
            duration_ms,
        } = tracks.open(id)?;
        let format = detect_format(&mut file);
        file.rewind().map_err(|_| PlaybackError::ReadFailed)?;
        let read_failed = Arc::new(AtomicBool::new(false));
        let reader = TrackReader {
            file,
            tracks,
            failed: Arc::clone(&read_failed),
        };
        let mut decoder = Decoder::builder()
            .with_data(BufReader::new(reader))
            .with_byte_len(size)
            .with_hint(&hint)
            .with_gapless(false)
            .build()
            .map_err(|error| decoder_error(error, format, read_failed.load(Ordering::Relaxed)))?;
        let duration_ms = decoder.total_duration().map(milliseconds).or(duration_ms);
        let seekable = can_seek(format) && duration_ms.is_some_and(|duration| duration > 0);
        if position > 0 {
            if !seekable {
                return Err(PlaybackError::SeekUnavailable);
            }
            decoder
                .try_seek(Duration::from_millis(position))
                .map_err(|_| PlaybackError::SeekUnavailable)?;
        }
        Ok(Self {
            decoder,
            duration_ms,
            seekable,
            read_failed,
        })
    }
}

fn detect_format(file: &mut File) -> Option<FileType> {
    Probe::new(BufReader::new(file))
        .guess_file_type()
        .ok()
        .and_then(|probe| probe.file_type())
}

fn can_seek(format: Option<FileType>) -> bool {
    matches!(
        format,
        Some(FileType::Aac | FileType::Flac | FileType::Mp4 | FileType::Vorbis | FileType::Wav)
    )
}

fn decoder_error(
    error: DecoderError,
    format: Option<FileType>,
    read_failed: bool,
) -> PlaybackError {
    if read_failed {
        return PlaybackError::ReadFailed;
    }
    match error {
        DecoderError::UnrecognizedFormat | DecoderError::NoStreams => {
            PlaybackError::UnsupportedFormat
        }
        DecoderError::IoError(_) if format.is_none() => PlaybackError::UnsupportedFormat,
        _ => PlaybackError::DecodeFailed,
    }
}

pub struct Stream {
    player: Player,
    _output: MixerDeviceSink,
    offset: u64,
    read_failed: Arc<AtomicBool>,
    output_failed: Arc<AtomicBool>,
}

impl Stream {
    pub fn start(
        source: Prepared,
        position: u64,
        paused: bool,
        volume: u8,
    ) -> Result<Self, PlaybackError> {
        let output_failed = Arc::new(AtomicBool::new(false));
        let failed = Arc::clone(&output_failed);
        let mut output = DeviceSinkBuilder::from_default_device()
            .and_then(|builder| {
                builder
                    .with_error_callback(move |_| failed.store(true, Ordering::Relaxed))
                    .open_stream()
            })
            .map_err(|_| PlaybackError::OutputUnavailable)?;
        output.log_on_drop(false);
        let player = Player::connect_new(output.mixer());
        player.set_volume(gain(volume));
        if paused {
            player.pause();
        }
        player.append(source.decoder);
        Ok(Self {
            player,
            _output: output,
            offset: position,
            read_failed: source.read_failed,
            output_failed,
        })
    }

    pub fn play(&self) {
        self.player.play();
    }
    pub fn pause(&self) {
        self.player.pause();
    }
    pub fn set_volume(&self, volume: u8) {
        self.player.set_volume(gain(volume));
    }
    pub fn ended(&self) -> bool {
        self.player.empty()
    }
    pub fn position(&self) -> u64 {
        self.offset
            .saturating_add(milliseconds(self.player.get_pos()))
    }

    pub fn error(&self) -> Option<PlaybackError> {
        if self.output_failed.load(Ordering::Relaxed) {
            Some(PlaybackError::OutputUnavailable)
        } else if self.read_failed.load(Ordering::Relaxed) {
            Some(PlaybackError::ReadFailed)
        } else {
            None
        }
    }
}

fn gain(volume: u8) -> f32 {
    f32::from(volume) / 100.0
}

fn milliseconds(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

struct TrackReader {
    file: File,
    tracks: Arc<AuthorizedTracks>,
    failed: Arc<AtomicBool>,
}

impl TrackReader {
    fn check(&self) -> io::Result<()> {
        if self.tracks.valid() {
            Ok(())
        } else {
            Err(io::ErrorKind::PermissionDenied.into())
        }
    }
}

impl Read for TrackReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.check()?;
        self.file.read(buffer).inspect_err(|error| {
            if error.kind() != io::ErrorKind::Interrupted {
                self.failed.store(true, Ordering::Relaxed);
            }
        })
    }
}

impl Seek for TrackReader {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        self.check()?;
        self.file.seek(position)
    }
}
