//! Plays stations one after another and reports every change of phase.
//!
//! `cargo run --release -p daboxide-core --example soak -- SECONDS STATION...`

use daboxide_core::{Command, Engine, Options, Phase};
use std::time::{Duration, Instant};

fn main() {
    let mut args = std::env::args().skip(1);
    let seconds = args.next().and_then(|s| s.parse().ok()).unwrap_or(20);
    let engine = Engine::start(Options::default());
    for name in args {
        let state = engine.state();
        let Some(station) = state.stations.iter().find(|s| s.name == name) else {
            eprintln!("no station called {name}");
            continue;
        };
        engine.send(Command::Play(Some(station.id)));
        let started = Instant::now();
        let (mut phase, mut text) = (None, String::new());
        while started.elapsed() < Duration::from_secs(seconds) {
            std::thread::sleep(Duration::from_millis(20));
            let state = engine.state();
            if state.station != Some(station.id) {
                continue;
            }
            if phase != Some((state.phase, state.problem)) {
                phase = Some((state.phase, state.problem));
                println!(
                    "{:6.2} s  {name}: {phase:?}",
                    started.elapsed().as_secs_f32()
                );
            }
            if state.text != text {
                text.clone_from(&state.text);
                println!("{:6.2} s  {text}", started.elapsed().as_secs_f32());
            }
        }
        let state = engine.state();
        println!(
            "  {:?}, artwork {:?}, playing {}",
            state.signal,
            state.artwork(),
            state.phase == Phase::Playing
        );
    }
    engine.shutdown();
}
