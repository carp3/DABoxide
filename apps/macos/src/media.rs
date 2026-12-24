//! Shows the station in Control Centre, and reacts to media keys and headphones.

use crate::app::app;
use crate::kit::{ns, picture};
use crate::tile;
use block2::RcBlock;
use daboxide_core::{Command, State};
use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::NSImage;
use objc2_foundation::{NSMutableDictionary, NSNumber, NSSize, NSString};
use objc2_media_player::*;
use std::cell::RefCell;
use std::ptr::NonNull;

#[derive(Default)]
pub struct Media {
    shown: RefCell<String>,
}

impl Media {
    /// Starts listening to the media keys.
    pub fn new() -> Self {
        let center = unsafe { MPRemoteCommandCenter::sharedCommandCenter() };
        let on = |command: Retained<MPRemoteCommand>, action: fn(&State) -> Option<Command>| {
            let handler = RcBlock::new(move |_: NonNull<MPRemoteCommandEvent>| {
                let engine = &app().engine;
                match action(&engine.state()) {
                    Some(command) => {
                        engine.send(command);
                        MPRemoteCommandHandlerStatus::Success
                    }
                    None => MPRemoteCommandHandlerStatus::CommandFailed,
                }
            });
            unsafe { command.addTargetWithHandler(&handler) };
        };
        unsafe {
            on(center.playCommand(), |s| Some(Command::Play(s.station)));
            on(center.pauseCommand(), |_| Some(Command::Stop));
            on(center.stopCommand(), |_| Some(Command::Stop));
            on(center.togglePlayPauseCommand(), |_| Some(Command::Toggle));
            on(center.nextTrackCommand(), |_| Some(Command::Next));
            on(center.previousTrackCommand(), |_| Some(Command::Previous));
        }
        Self::default()
    }

    pub fn update(&self, state: &State) {
        let Some(station) = state.current() else {
            return;
        };
        let picture_id = state.artwork().map(|i| i.id);
        let key = format!(
            "{} {} {:?} {:?} {picture_id:?}",
            station.id,
            state.is_here(),
            state.title,
            state.artist
        );
        if *self.shown.borrow() == key {
            return;
        }
        *self.shown.borrow_mut() = key;

        let image = state
            .artwork()
            .and_then(|i| picture(&i.data))
            .unwrap_or_else(|| tile::station(state, station, 300.0));
        let title = state.title.as_ref().unwrap_or(&station.name);
        let artist = match (&state.title, &state.artist) {
            (Some(_), Some(artist)) => format!("{artist} · {}", station.name),
            (Some(_), None) => station.name.clone(),
            _ => station.ensemble.clone(),
        };
        let info = NSMutableDictionary::<NSString, AnyObject>::new();
        unsafe {
            info.insert(MPMediaItemPropertyTitle, &*ns(title));
            info.insert(MPMediaItemPropertyArtist, &*ns(&artist));
            info.insert(
                MPNowPlayingInfoPropertyIsLiveStream,
                &*NSNumber::new_bool(true),
            );
            info.insert(MPMediaItemPropertyArtwork, &*artwork(image));
            let center = MPNowPlayingInfoCenter::defaultCenter();
            center.setNowPlayingInfo(Some(&info));
            center.setPlaybackState(if state.is_here() {
                MPNowPlayingPlaybackState::Playing
            } else {
                MPNowPlayingPlaybackState::Stopped
            });
        }
    }
}

fn artwork(image: Retained<NSImage>) -> Retained<MPMediaItemArtwork> {
    let size = image.size();
    let provide = RcBlock::new(move |_: NSSize| NonNull::from(&*image));
    unsafe {
        MPMediaItemArtwork::initWithBoundsSize_requestHandler(
            MPMediaItemArtwork::alloc(),
            size,
            &provide,
        )
    }
}
