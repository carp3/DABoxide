//! Shows the station in the desktop's media controls, and reacts to media keys (MPRIS).

use crate::app::{ID, app};
use daboxide_core::{Command, State};
use gtk::glib;
use mpris_server::{Metadata, PlaybackStatus, Player, Volume};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Default)]
pub struct Media {
    player: RefCell<Option<Rc<Player>>>,
    shown: RefCell<String>,
}

impl Media {
    /// Announces the player to the desktop. Without a session bus there is nothing to do.
    pub fn start() {
        glib::spawn_future_local(async {
            let player = Player::builder(ID)
                .identity("DABoxide")
                .desktop_entry(ID)
                .can_play(true)
                .can_pause(true)
                .can_control(true)
                .can_go_next(true)
                .can_go_previous(true)
                .can_raise(true)
                .can_quit(true)
                .build()
                .await;
            let Ok(player) = player else { return };
            let send = |command: Command| app().engine.send(command);
            player.connect_play(move |_| send(Command::Play(app().engine.state().station)));
            player.connect_pause(move |_| send(Command::Stop));
            player.connect_stop(move |_| send(Command::Stop));
            player.connect_play_pause(move |_| send(Command::Toggle));
            player.connect_next(move |_| send(Command::Next));
            player.connect_previous(move |_| send(Command::Previous));
            player.connect_set_volume(move |_, volume| {
                send(Command::Volume(
                    (volume.clamp(0.0, 1.0) * 100.0).round() as u8
                ));
            });
            player.connect_raise(|_| app().show_window());
            player.connect_quit(|_| app().quit());
            let player = Rc::new(player);
            glib::spawn_future_local(player.run());
            *app().media.player.borrow_mut() = Some(player);
            app().update();
        });
    }

    pub fn update(&self, state: &State) {
        let Some(player) = self.player.borrow().clone() else {
            return;
        };
        let image = state.artwork().cloned();
        let key = format!(
            "{:?} {:?} {:?} {:?} {:?} {} {}",
            state.station,
            state.is_here(),
            state.title,
            state.artist,
            image.as_ref().map(|i| i.id),
            state.volume,
            state.muted,
        );
        if *self.shown.borrow() == key {
            return;
        }
        *self.shown.borrow_mut() = key;

        let mut metadata = Metadata::builder();
        if let Some(station) = state.current() {
            metadata = metadata
                .title(state.title.as_ref().unwrap_or(&station.name))
                .album(&station.name);
            metadata = match (&state.title, &state.artist) {
                (Some(_), Some(artist)) => metadata.artist([artist]),
                (Some(_), None) => metadata.artist([&station.name]),
                _ => metadata.artist([&station.ensemble]),
            };
        }
        // The desktop reads the picture from a file.
        let picture = image.and_then(|image| {
            let file = folder().join(format!("cover-{:016x}", image.id));
            if !file.exists() {
                std::fs::create_dir_all(folder()).ok()?;
                clean_up();
                std::fs::write(&file, &image.data).ok()?;
            }
            glib::filename_to_uri(&file, None).ok()
        });
        if let Some(address) = picture {
            metadata = metadata.art_url(address);
        }
        let metadata = metadata.build();
        let status = if state.is_here() {
            PlaybackStatus::Playing
        } else if state.current().is_some() {
            PlaybackStatus::Paused
        } else {
            PlaybackStatus::Stopped
        };
        let volume: Volume = if state.muted {
            0.0
        } else {
            f64::from(state.volume) / 100.0
        };
        glib::spawn_future_local(async move {
            // If the desktop does not listen, nobody misses it.
            let _ = player.set_metadata(metadata).await;
            let _ = player.set_playback_status(status).await;
            let _ = player.set_volume(volume).await;
        });
    }
}

fn folder() -> PathBuf {
    glib::user_runtime_dir().join("daboxide")
}

/// Removes earlier pictures.
pub fn clean_up() {
    for file in std::fs::read_dir(folder()).into_iter().flatten().flatten() {
        if file.file_name().to_string_lossy().starts_with("cover-") {
            let _ = std::fs::remove_file(file.path());
        }
    }
}
