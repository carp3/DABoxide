//! Runs the whole radio on artificial signals.

use daboxide_core::{
    Codec, Command, Engine, Options, Paths, Phase, Preferences, Problem, Quality, ReceiverChoice,
    State,
};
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
    // The last slide is there again at once, but it is no logo.
    let slide = state.image.as_ref().map(|i| i.id);
    engine.send(Command::Play(Some(0x1001)));
    let state = wait(&engine, "first station", |s| {
        s.station == Some(0x1001) && s.phase == Phase::Playing
    });
    assert_eq!(state.image.as_ref().map(|i| i.id), slide);
    assert_ne!(state.logos.get(&0x1001).map(|i| i.id), slide);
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
    let mut recent = state.recent.to_vec();
    recent.sort_unstable();
    assert_eq!(recent, [0x1001, 0x1002]);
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

#[test]
fn plays_in_the_middle_of_a_scan() {
    let setup = Setup::new("interrupt");
    let engine = setup.engine();
    engine.send(Command::Scan);
    wait(&engine, "scan to start", |s| s.phase == Phase::Scanning);
    wait(&engine, "scan to end", |s| s.phase == Phase::Stopped);
    // Before, on and after the channel of the station, which is number 27.
    for done in [2, 27, 29] {
        engine.send(Command::Scan);
        wait(&engine, "the channel", |s| {
            s.scan.as_ref().is_some_and(|s| s.done >= done)
        });
        engine.send(Command::Play(Some(0x1003)));
        let state = wait(&engine, "sound", |s| s.phase == Phase::Playing);
        assert!(state.scan.is_none());
        assert_eq!(state.stations.len(), 3);
    }
}

#[test]
fn scans_from_the_channel_that_is_playing() {
    let setup = Setup::new("same");
    // The first channel of a scan.
    let signals = setup.dir.join("signals");
    std::fs::rename(signals.join("11D.iq"), signals.join("5A.iq")).unwrap();
    let engine = setup.engine();
    for _ in 0..2 {
        engine.send(Command::Scan);
        wait(&engine, "scan to start", |s| s.phase == Phase::Scanning);
        let state = wait(&engine, "scan to end", |s| s.phase == Phase::Stopped);
        assert_eq!(state.stations.len(), 3);
        engine.send(Command::Play(Some(0x1003)));
        wait(&engine, "sound", |s| s.phase == Phase::Playing);
    }
}

/// A stick without a driver is listed all the time, which must not hide the problem.
#[cfg(unix)]
#[test]
fn missing_driver_stays_visible() {
    use std::os::unix::fs::PermissionsExt;
    let setup = Setup::new("driver");
    let helper = setup.dir.join("helper");
    let ready = setup.dir.join("ready");
    let script = format!(
        "#!/bin/sh\n\
         if [ \"$1\" = watch ]; then\n\
         printf '\\tStick\\t\\t\\036\\n'\n\
         while [ ! -e '{0}' ]; do sleep 0.05; done\n\
         printf '0001\\tStick\\tMaker\\tRadio\\036\\n'\n\
         exec cat >/dev/null\n\
         fi\n\
         printf '\\002\\021\\000\\000\\000error\\tdriver\\tnone'\n",
        ready.display()
    );
    std::fs::write(&helper, script).unwrap();
    std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o755)).unwrap();
    let engine = Engine::start(Options {
        paths: Paths {
            data: setup.dir.join("data"),
            helper,
        },
        sound: false,
        files: None,
        fast: true,
    });
    wait(&engine, "the stick", |s| s.receiver.connected);
    engine.send(Command::Scan);
    let missing = |s: &State| s.problem == Some(Problem::DriverMissing);
    wait(&engine, "the problem", missing);
    // The list of sticks arrives again now.
    std::thread::sleep(Duration::from_millis(400));
    assert!(missing(&engine.state()));

    std::fs::write(ready, "").unwrap();
    wait(&engine, "the driver", |s| s.problem.is_none());
}

/// A receiver on another computer that is still busy with somebody else: it takes the
/// connection, but says hello only later, like `rtl_tcp`.
fn busy_receiver(samples: Vec<u8>, busy: Duration) -> String {
    use std::io::{Read, Write};
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = server.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        let (mut stream, _) = server.accept().unwrap();
        std::thread::sleep(busy);
        stream.write_all(b"RTL0\0\0\0\x02\0\0\0\x05").unwrap();
        // It has to be told the frequency, although that was chosen before it answered.
        let mut command = [0; 5];
        while command[0] != 1 {
            stream.read_exact(&mut command).unwrap();
        }
        assert_eq!(command[1..], 222_064_000_u32.to_be_bytes());
        let started = Instant::now();
        for (i, block) in samples.chunks(65_536).cycle().enumerate() {
            let due = Duration::from_secs_f64(i as f64 * 65_536.0 / 4_096_000.0);
            std::thread::sleep(due.saturating_sub(started.elapsed()));
            if stream.write_all(block).is_err() {
                return;
            }
        }
    });
    address
}

#[test]
fn waits_for_a_busy_network_receiver() {
    let setup = Setup::new("network");
    let engine = setup.engine();
    engine.send(Command::Scan);
    wait(&engine, "scan to start", |s| s.phase == Phase::Scanning);
    let state = wait(&engine, "scan to end", |s| s.phase == Phase::Stopped);
    let station = state.stations[0].id;
    engine.shutdown();

    let address = busy_receiver(Multiplex::demo().samples(8.0), Duration::from_secs(6));
    let engine = Engine::start(Options {
        paths: Paths {
            data: setup.dir.join("data"),
            helper: setup.dir.join("missing"),
        },
        sound: false,
        files: None,
        fast: false,
    });
    engine.send(Command::Preferences(Preferences {
        receiver: ReceiverChoice::Network(address),
        ..engine.state().preferences.clone()
    }));
    let _sound = engine.listen();
    engine.send(Command::Play(Some(station)));
    wait(&engine, "connecting", |s| s.phase == Phase::Connecting);

    // Meanwhile, everything else goes on.
    let asked = Instant::now();
    engine.send(Command::Volume(33));
    wait(&engine, "volume", |s| s.volume == 33);
    assert!(asked.elapsed() < Duration::from_secs(1));
    let state = wait(&engine, "sound", |s| {
        assert_ne!(s.phase, Phase::NoSignal, "gave up too early: {s:?}");
        s.phase == Phase::Playing
    });
    assert_eq!(state.problem, None);
    assert_eq!(state.receiver.tuner, "FC0012");
}
