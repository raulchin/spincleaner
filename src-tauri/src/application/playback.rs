mod actor;

use std::{
    io,
    sync::{
        Arc,
        mpsc::{self, SyncSender, TrySendError},
    },
};

use tauri::{
    async_runtime::{self, Sender},
    ipc::Channel,
};

use crate::{
    domain::playback::{Control, PlaybackError, PlaybackState, TrackId},
    infrastructure::duplicates::AuthorizedTracks,
};

type Reply = Sender<Result<PlaybackState, PlaybackError>>;

enum Request {
    Watch(Channel<PlaybackState>, Reply),
    Load(TrackId, Arc<AuthorizedTracks>, Reply),
    Control(u32, Control, Reply),
    Quiesce(Reply),
}

pub struct Playback(SyncSender<Request>);

impl Playback {
    pub fn start() -> io::Result<Self> {
        let (send, receive) = mpsc::sync_channel(8);
        std::thread::Builder::new()
            .name("spincleaner-playback".into())
            .spawn(move || actor::run(&receive))?;
        Ok(Self(send))
    }

    pub async fn watch(
        &self,
        channel: Channel<PlaybackState>,
    ) -> Result<PlaybackState, PlaybackError> {
        self.request(|reply| Request::Watch(channel, reply)).await
    }

    pub async fn load(
        &self,
        track: TrackId,
        files: Arc<AuthorizedTracks>,
    ) -> Result<PlaybackState, PlaybackError> {
        self.request(|reply| Request::Load(track, files, reply))
            .await
    }

    pub async fn control(&self, id: u32, control: Control) -> Result<PlaybackState, PlaybackError> {
        self.request(|reply| Request::Control(id, control, reply))
            .await
    }

    pub async fn quiesce(&self) -> Result<(), PlaybackError> {
        self.request(Request::Quiesce).await.map(|_| ())
    }

    async fn request(
        &self,
        make: impl FnOnce(Reply) -> Request,
    ) -> Result<PlaybackState, PlaybackError> {
        let (send, mut receive) = async_runtime::channel(1);
        self.0.try_send(make(send)).map_err(|error| match error {
            TrySendError::Full(_) => PlaybackError::Busy,
            TrySendError::Disconnected(_) => PlaybackError::Internal,
        })?;
        receive.recv().await.ok_or(PlaybackError::Internal)?
    }
}
