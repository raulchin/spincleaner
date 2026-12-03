use std::{
    sync::{
        Arc,
        mpsc::{Receiver, RecvTimeoutError},
    },
    time::{Duration, Instant},
};

use tauri::ipc::Channel;

use crate::{
    domain::playback::{Control, PlaybackError, PlaybackPhase, PlaybackState, TrackId},
    infrastructure::{
        duplicates::AuthorizedTracks,
        playback::{Prepared, Stream},
    },
};

use super::Request;

const TICK: Duration = Duration::from_millis(125);

#[cfg(test)]
mod tests;

pub(super) fn run(receiver: &Receiver<Request>) {
    let mut actor = Actor::default();
    let mut last_tick = Instant::now();
    loop {
        if last_tick.elapsed() >= TICK {
            actor.tick();
            last_tick = Instant::now();
        }
        match receiver.recv_timeout(TICK.saturating_sub(last_tick.elapsed())) {
            Ok(request) => actor.handle(request),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

#[derive(Default)]
struct Actor {
    state: PlaybackState,
    last_id: u32,
    tracks: Option<Arc<AuthorizedTracks>>,
    output: Option<Stream>,
    watcher: Option<Channel<PlaybackState>>,
}

impl Actor {
    fn handle(&mut self, request: Request) {
        let (reply, result) = match request {
            Request::Watch(channel, reply) => {
                self.watcher = Some(channel);
                self.publish();
                (reply, Ok(()))
            }
            Request::Load(track, files, reply) => (reply, self.load(track, files)),
            Request::Control(id, action, reply) => (reply, self.control(id, action)),
            Request::Quiesce(reply) => {
                // Responder únicamente después de soltar el stream y el descriptor.
                self.output = None;
                self.tracks = None;
                self.state = PlaybackState {
                    volume: self.state.volume,
                    ..PlaybackState::default()
                };
                self.publish();
                (reply, Ok(()))
            }
        };
        let _ = reply.try_send(result.map(|()| self.state.clone()));
    }

    fn load(&mut self, track: TrackId, files: Arc<AuthorizedTracks>) -> Result<(), PlaybackError> {
        let label = files.label(track.file_id)?.to_owned();
        self.last_id = self.last_id.checked_add(1).ok_or(PlaybackError::Internal)?;
        self.output = None;
        self.tracks = Some(files);
        self.state = PlaybackState {
            volume: self.state.volume,
            session_id: Some(self.last_id),
            track: Some(track),
            label: Some(label),
            ..PlaybackState::default()
        };
        self.open(0, false);
        Ok(())
    }

    fn control(&mut self, id: u32, action: Control) -> Result<(), PlaybackError> {
        if self.tracks.as_ref().is_some_and(|files| !files.valid()) {
            self.tick();
        }
        if self.state.session_id != Some(id) {
            return Err(PlaybackError::StaleSession);
        }
        match action {
            Control::Play => self.play(),
            Control::Pause => self.pause(),
            Control::Stop => self.stop(),
            Control::Seek(position) => self.seek(position)?,
            Control::Volume(volume) => self.volume(volume)?,
        }
        self.publish();
        Ok(())
    }

    fn play(&mut self) {
        if let Some(output) = &self.output {
            output.play();
            self.state.phase = PlaybackPhase::Playing;
        } else {
            self.open(0, false);
        }
    }

    fn pause(&mut self) {
        if let Some(output) = &self.output {
            output.pause();
            self.state.position_ms = output.position();
            self.state.phase = PlaybackPhase::Paused;
        }
    }

    fn stop(&mut self) {
        self.output = None;
        self.state.phase = PlaybackPhase::Stopped;
        self.state.position_ms = 0;
        self.state.error = None;
    }

    fn volume(&mut self, volume: u8) -> Result<(), PlaybackError> {
        if volume > 100 {
            return Err(PlaybackError::InvalidControl);
        }
        self.state.volume = volume;
        if let Some(output) = &self.output {
            output.set_volume(volume);
        }
        Ok(())
    }

    fn seek(&mut self, position: u64) -> Result<(), PlaybackError> {
        let duration = self
            .state
            .duration_ms
            .filter(|_| self.state.seekable)
            .ok_or(PlaybackError::SeekUnavailable)?;
        if position >= duration {
            self.output = None;
            self.state.phase = PlaybackPhase::Ended;
            self.state.position_ms = duration;
            self.state.error = None;
        } else {
            let paused = self.state.phase != PlaybackPhase::Playing;
            self.open(position, paused);
        }
        Ok(())
    }

    fn open(&mut self, position: u64, paused: bool) {
        self.output = None;
        self.state.phase = PlaybackPhase::Loading;
        self.state.error = None;
        self.publish();
        let result = self.prepare(position).and_then(|source| {
            self.state.duration_ms = source.duration_ms;
            self.state.seekable = source.seekable;
            Stream::start(source, position, paused, self.state.volume)
        });
        match result {
            Ok(output) => {
                self.output = Some(output);
                self.state.position_ms = position;
                self.state.phase = if paused {
                    PlaybackPhase::Paused
                } else {
                    PlaybackPhase::Playing
                };
            }
            Err(error) => self.fail(error),
        }
        self.publish();
    }

    fn prepare(&self, position: u64) -> Result<Prepared, PlaybackError> {
        let files = self.tracks.clone().ok_or(PlaybackError::UnknownTrack)?;
        let track = self.state.track.ok_or(PlaybackError::UnknownTrack)?;
        Prepared::open(files, track.file_id, position)
    }

    fn tick(&mut self) {
        let before = self.state.clone();
        self.refresh();
        if before != self.state {
            self.publish();
        }
    }

    fn refresh(&mut self) {
        if self.tracks.as_ref().is_some_and(|files| !files.valid()) {
            self.output = None;
            self.tracks = None;
            self.state = PlaybackState {
                volume: self.state.volume,
                ..PlaybackState::default()
            };
            return;
        }
        let Some(output) = &self.output else { return };
        if let Some(error) = output.error() {
            self.fail(error);
        } else if output.ended() {
            self.state.position_ms = self.state.duration_ms.unwrap_or_else(|| output.position());
            self.state.phase = PlaybackPhase::Ended;
            self.output = None;
        } else if self.state.phase == PlaybackPhase::Playing {
            self.state.position_ms = self
                .state
                .duration_ms
                .map_or_else(|| output.position(), |end| output.position().min(end));
        }
    }

    fn fail(&mut self, error: PlaybackError) {
        self.output = None;
        self.state.phase = PlaybackPhase::Failed;
        self.state.error = Some(error);
        self.state.seekable = false;
    }

    fn publish(&mut self) {
        if self
            .watcher
            .as_ref()
            .is_some_and(|channel| channel.send(self.state.clone()).is_err())
        {
            self.watcher = None;
        }
    }
}
