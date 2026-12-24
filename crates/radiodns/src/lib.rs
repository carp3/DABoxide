//! Looks up missing station logos through RadioDNS (ETSI TS 103 270), the broadcasters'
//! own directory.
//!
//! This is the only part of DABoxide that uses the internet. It does nothing unless the
//! listener has allowed it in the settings, and only for stations that neither send a
//! logo over the air nor were given a picture.

mod directory;

use daboxide_core::{Command, Engine, Image, StationInfo};
use directory::{Address, Directory};
use std::collections::HashMap;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

/// How long to wait after a network problem before trying again.
const LATER: Duration = Duration::from_secs(15 * 60);

/// Looks up logos whenever the engine wants some, for as long as the engine lives.
pub fn follow(engine: &Engine) {
    let (sender, changes) = channel();
    engine.on_change(move || {
        let _ = sender.send(());
    });
    let engine = engine.downgrade();
    let work = move || {
        let mut offline: Option<Instant> = None;
        while changes.recv().is_ok() {
            // Changes are frequent, and logos are not urgent.
            thread::sleep(Duration::from_millis(500));
            while changes.try_recv().is_ok() {}
            let Some(running) = engine() else { return };
            let state = running.state();
            drop(running);
            if !state.preferences.online_logos {
                offline = None;
            }
            if state.logos_wanted.is_empty() || offline.is_some_and(|t| t.elapsed() < LATER) {
                continue;
            }
            let wanted = state.logos_wanted.iter();
            let stations: Vec<StationInfo> =
                wanted.filter_map(|&id| state.find(id).cloned()).collect();
            offline = (!look_up(&engine, &stations)).then(Instant::now);
        }
    };
    let _ = thread::Builder::new().name("radiodns".into()).spawn(work);
}

/// Returns false when the internet cannot be reached.
fn look_up(engine: &dyn Fn() -> Option<Engine>, stations: &[StationInfo]) -> bool {
    let Some(mut directory) = Directory::new() else {
        return false;
    };
    // Many stations share one directory entry.
    let mut logos: HashMap<String, Option<Image>> = HashMap::new();
    for station in stations {
        let Some(address) = Address::of(station) else {
            continue;
        };
        let Ok(url) = directory.logo(&address) else {
            return false;
        };
        let logo = url.and_then(|url| {
            let known = logos.entry(url.to_string());
            known.or_insert_with(|| directory.image(&url)).clone()
        });
        let Some(engine) = engine() else { return true };
        // The listener may have changed their mind.
        if !engine.state().preferences.online_logos {
            return true;
        }
        engine.send(Command::OnlineLogo(station.id, logo));
    }
    true
}
