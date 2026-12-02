use std::{
    io::{self, BufReader, Read, Seek, SeekFrom},
    sync::atomic::AtomicBool,
};

use lofty::{
    config::{GlobalOptions, ParseOptions, apply_global_options},
    file::{AudioFile, TaggedFileExt},
    probe::Probe,
    tag::Accessor,
};

use super::file::check_cancelled;
use crate::domain::duplicates::AudioMetadata;

const READ_BUDGET: usize = 16 * 1024 * 1024;
const SEEK_LIMIT: usize = 100_000;

pub(super) fn read(file: &mut (impl Read + Seek), cancelled: &AtomicBool) -> Option<AudioMetadata> {
    apply_global_options(GlobalOptions::new().allocation_limit(4 * 1024 * 1024));
    let reader = Budget {
        inner: file,
        bytes: READ_BUDGET,
        seeks: SEEK_LIMIT,
        cancelled,
    };
    let options = ParseOptions::new().read_cover_art(false);
    let audio = Probe::new(BufReader::new(reader))
        .options(options)
        .guess_file_type()
        .ok()?
        .read()
        .ok()?;
    let tag = audio.primary_tag().or_else(|| audio.first_tag());
    let props = audio.properties();
    Some(AudioMetadata {
        title: tag
            .and_then(Accessor::title)
            .and_then(|tag| bounded_tag(&tag)),
        artist: tag
            .and_then(Accessor::artist)
            .and_then(|tag| bounded_tag(&tag)),
        duration_ms: u64::try_from(props.duration().as_millis())
            .ok()
            .filter(|value| *value > 0),
        bitrate_kbps: props.audio_bitrate().filter(|value| *value > 0),
        sample_rate_hz: props.sample_rate().filter(|value| *value > 0),
        channels: props.channels().filter(|value| *value > 0),
    })
}

fn bounded_tag(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty() && text.len() <= 1024).then(|| text.to_owned())
}

struct Budget<'a, T> {
    inner: T,
    bytes: usize,
    seeks: usize,
    cancelled: &'a AtomicBool,
}

impl<T: Read> Read for Budget<'_, T> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        budget(self.cancelled, self.bytes)?;
        let limit = out.len().min(self.bytes).min(64 * 1024);
        let read = self.inner.read(&mut out[..limit])?;
        self.bytes -= read;
        Ok(read)
    }
}

impl<T: Seek> Seek for Budget<'_, T> {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        budget(self.cancelled, self.seeks)?;
        self.seeks -= 1;
        self.inner.seek(position)
    }
}

fn budget(cancelled: &AtomicBool, remaining: usize) -> io::Result<()> {
    // Interrupted haría que read_exact reintentase indefinidamente.
    if check_cancelled(cancelled).is_err() || remaining == 0 {
        return Err(io::Error::other("Lectura de metadatos limitada"));
    }
    Ok(())
}
