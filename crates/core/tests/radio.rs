//! Runs the whole radio on artificial signals.

use daboxide_core::{Codec, Command, Engine, Options, Paths, Phase, Problem, Quality, State};
use daboxide_testgen::Multiplex;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Setup {
    dir: PathBuf,
}

impl Setup {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("daboxide-{name}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("signals")).unwrap();
        std::fs::write(dir.join("signals/11D.iq"), Multiplex::demo().samples(8.0)).unwrap();
        Self { dir }
    }

    fn engine(&self) -> Engine {
        Engine::start(Options {
            paths: Paths {
                data: self.dir.join("data"),
                helper: self.dir.join("missing"),
            },
            sound: false,
            files: Some(self.dir.join("signals")),
            fast: true,
        })
    }
}

impl Drop for Setup {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn wait(engine: &Engine, what: &str, done: impl Fn(&State) -> bool) -> Arc<State> {
    let started = Instant::now();
    loop {
        let state = engine.state();
        if done(&state) {
            return state;
        }
        assert!(
            started.elapsed() < Duration::from_secs(40),
            "waiting for {what}: {state:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn scan_play_and_remember() {
    let setup = Setup::new("radio");
    let engine = setup.engine();
    engine.send(Command::Scan);
    wait(&engine, "scan to start", |s| s.phase == Phase::Scanning);
    let state = wait(&engine, "scan to end", |s| s.phase == Phase::Stopped);
    let names: Vec<_> = state.stations.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Café Zürich", "Classic Mono", "Radio Oxide"]);
    let mono = &state.stations[1];
    assert_eq!(
        (mono.codec, mono.bitrate, mono.channel.as_str()),
        (Codec::Dab, 64, "11D")
    );

    let sound = engine.listen();
    engine.send(Command::Play(Some(0x1001)));
    let state = wait(&engine, "programme", |s| {
        s.phase == Phase::Playing && s.title.is_some() && s.image.is_some() && s.logos.len() == 2
    });
    assert_eq!(state.artist.as_deref(), Some("The Carriers"));
    assert_eq!(state.signal.quality, Quality::Good);
    assert_eq!(state.image.as_ref().unwrap().mime, "image/png");
    assert!(
        sound
            .recv_timeout(Duration::from_secs(1))
            .is_ok_and(|s| s.len() == 3840)
    );

    engine.send(Command::Next);
    wait(&engine, "next station", |s| {
        s.station != Some(0x1001) && s.phase == Phase::Playing
    });
    engine.send(Command::Play(Some(0x1002)));
    engine.send(Command::Favourite(0x1003, true));
    engine.send(Command::Volume(40));
    engine.send(Command::Stop);
    let state = wait(&engine, "stop", |s| {
        s.phase == Phase::Stopped && s.volume == 40
    });
    assert!(state.title.is_none() && state.image.is_none());
    engine.shutdown();

    let state = setup.engine().state();
    assert_eq!(state.station, Some(0x1002));
    assert_eq!((state.stations.len(), state.volume), (3, 40));
    assert_eq!(*state.favourites, [0x1003]);
    assert_eq!(state.logos.len(), 2);
}

#[test]
fn explains_a_missing_helper() {
    let setup = Setup::new("missing");
    let engine = Engine::start(Options {
        paths: Paths {
            data: setup.dir.join("data"),
            helper: setup.dir.join("missing"),
        },
        sound: false,
        files: None,
        fast: false,
    });
    engine.send(Command::Scan);
    let state = wait(&engine, "problem", |s| {
        s.problem == Some(Problem::Installation)
    });
    assert!(state.scan.is_none());
}
