//! Writes a station's sound, before the volume control, to a WAV file.
//!
//! `cargo run --release -p daboxide-core --example capture -- SECONDS STATION FILE`

use daboxide_core::{CHANNELS, Command, Engine, Options, RATE};
use std::io::Write;
use std::time::{Duration, Instant};

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [seconds, name, file] = &args[..] else {
        eprintln!("usage: capture SECONDS STATION FILE");
        return Ok(());
    };
    let engine = Engine::start(Options {
        sound: false,
        ..Options::default()
    });
    let id = engine
        .state()
        .stations
        .iter()
        .find(|s| s.name == *name)
        .map(|s| s.id);
    let sound = engine.listen();
    engine.send(Command::Play(id));
    let wanted = seconds.parse::<usize>().unwrap_or(10) * RATE as usize * usize::from(CHANNELS);
    let mut data = Vec::new();
    let started = Instant::now();
    while data.len() < wanted * 2 && started.elapsed() < Duration::from_secs(60) {
        if let Ok(samples) = sound.recv_timeout(Duration::from_secs(5)) {
            for s in samples.iter() {
                data.extend(((s * 32767.0).clamp(-32768.0, 32767.0) as i16).to_le_bytes());
            }
        }
    }
    let mut out = std::fs::File::create(file)?;
    let size = data.len() as u32;
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + size).to_le_bytes())?;
    out.write_all(b"WAVEfmt \x10\0\0\0\x01\0")?;
    out.write_all(&CHANNELS.to_le_bytes())?;
    out.write_all(&RATE.to_le_bytes())?;
    out.write_all(&(RATE * 4).to_le_bytes())?;
    out.write_all(b"\x04\0\x10\0data")?;
    out.write_all(&size.to_le_bytes())?;
    out.write_all(&data)?;
    engine.shutdown();
    Ok(())
}
