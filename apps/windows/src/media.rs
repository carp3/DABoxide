//! Shows the station in the system's media controls, and reacts to media keys.

use daboxide_core::{Command, Engine, State};
use std::cell::RefCell;
use windows::Foundation::TypedEventHandler;
use windows::Media::Playback::MediaPlayer;
use windows::Media::{
    MediaPlaybackStatus, MediaPlaybackType, SystemMediaTransportControls,
    SystemMediaTransportControlsButton as Button,
    SystemMediaTransportControlsButtonPressedEventArgs as Pressed,
};
use windows::Storage::Streams::{
    DataWriter, InMemoryRandomAccessStream, RandomAccessStreamReference,
};
use windows::core::{HSTRING, Result};

pub struct Media {
    /// Plays nothing. Windows gives media controls to windows or players only, and our
    /// window comes and goes.
    _player: MediaPlayer,
    controls: SystemMediaTransportControls,
    shown: RefCell<String>,
}

impl Media {
    pub fn new(engine: &Engine) -> Result<Self> {
        let player = MediaPlayer::new()?;
        player.CommandManager()?.SetIsEnabled(false)?;
        let controls = player.SystemMediaTransportControls()?;
        controls.SetIsPlayEnabled(true)?;
        controls.SetIsPauseEnabled(true)?;
        controls.SetIsStopEnabled(true)?;
        controls.SetIsNextEnabled(true)?;
        controls.SetIsPreviousEnabled(true)?;
        let engine = engine.clone();
        controls.ButtonPressed(&TypedEventHandler::new(
            move |_, pressed: windows::core::Ref<'_, Pressed>| {
                let command = match pressed.ok()?.Button()? {
                    Button::Play => Command::Play(engine.state().station),
                    Button::Pause | Button::Stop => Command::Stop,
                    Button::Next => Command::Next,
                    Button::Previous => Command::Previous,
                    _ => return Ok(()),
                };
                engine.send(command);
                Ok(())
            },
        ))?;
        Ok(Self {
            _player: player,
            controls,
            shown: RefCell::default(),
        })
    }

    pub fn update(&self, state: &State) {
        let key = format!(
            "{:?} {} {:?} {:?} {:?}",
            state.station,
            state.is_here(),
            state.title,
            state.artist,
            state.artwork().map(|i| i.id)
        );
        if *self.shown.borrow() != key {
            *self.shown.borrow_mut() = key;
            let _ = self.show(state);
        }
    }

    fn show(&self, state: &State) -> Result<()> {
        let Some(station) = state.current() else {
            return self.controls.SetIsEnabled(false);
        };
        self.controls.SetIsEnabled(true)?;
        self.controls.SetPlaybackStatus(if state.is_here() {
            MediaPlaybackStatus::Playing
        } else {
            // "Stopped" would take the controls away.
            MediaPlaybackStatus::Paused
        })?;
        let title = state.title.as_ref().unwrap_or(&station.name);
        let artist = match (&state.title, &state.artist) {
            (Some(_), Some(artist)) => format!("{artist} · {}", station.name),
            (Some(_), None) => station.name.clone(),
            _ => station.ensemble.clone(),
        };
        let updater = self.controls.DisplayUpdater()?;
        updater.ClearAll()?;
        updater.SetType(MediaPlaybackType::Music)?;
        let music = updater.MusicProperties()?;
        music.SetTitle(&HSTRING::from(title))?;
        music.SetArtist(&HSTRING::from(artist))?;
        if let Some(image) = state.artwork() {
            let stream = InMemoryRandomAccessStream::new()?;
            let writer = DataWriter::CreateDataWriter(&stream)?;
            writer.WriteBytes(&image.data)?;
            // In memory, this is done at once.
            writer.StoreAsync()?;
            writer.DetachStream()?;
            updater.SetThumbnail(&RandomAccessStreamReference::CreateFromStream(&stream)?)?;
        }
        updater.Update()
    }
}
