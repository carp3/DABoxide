//! Decodes a raw recording and prints what it contains.
//!
//! `cargo run --release -p daboxide-dab --example recording -- FILE [STATION] [OUT_DIR]`

use daboxide_dab::{AudioFrame, Decoder, Event};
use std::time::Instant;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let data = std::fs::read(&args[0])?;
    let want = args.get(1).map(|s| s.to_lowercase());
    let mut decoder = Decoder::new();
    let (mut good, mut bad, mut frames, mut idle, mut snr, mut fibs) = (0, 0, 0, 0, 0.0, 0.0);
    let started = Instant::now();
    // Play the file twice when a station is named: once to learn the station list.
    if let Some(want) = &want {
        for chunk in data.chunks(1 << 17) {
            decoder.push(chunk);
        }
        let id = decoder
            .ensemble()
            .stations()
            .find(|s| s.name.to_lowercase().contains(want))
            .map(|s| s.id);
        decoder.reset();
        decoder.select(id);
    }
    for chunk in data.chunks(1 << 16) {
        for event in decoder.push(chunk) {
            match event {
                Event::Signal(s) if s.locked => {
                    frames += 1;
                    snr += s.snr;
                    fibs += s.intact;
                }
                Event::Signal(_) => idle += 1,
                Event::Audio(AudioFrame::Aac { data, .. } | AudioFrame::Mp2 { data }) => {
                    if data.is_some() { good += 1 } else { bad += 1 }
                }
                Event::Label(l) => println!("label: {l:?}"),
                Event::Image { kind, image } => {
                    println!(
                        "image: {kind:?} {} {} bytes {:?}",
                        image.name,
                        image.data.len(),
                        image.link
                    );
                    if let Some(dir) = args.get(2) {
                        std::fs::write(format!("{dir}/slide-{}", image.id), &image.data)?;
                    }
                }
                Event::Logo {
                    service,
                    width,
                    height,
                    kind,
                    data,
                } => {
                    println!(
                        "logo: {service:04X} {width}x{height} {kind:?} {} bytes",
                        data.len()
                    );
                    if let Some(dir) = args.get(2) {
                        std::fs::write(
                            format!("{dir}/logo-{service:04X}-{width}x{height}"),
                            &data,
                        )?;
                    }
                }
                Event::Ensemble(_) => {}
            }
        }
    }
    let e = decoder.ensemble();
    println!(
        "{} ({:04X?}): {frames} frames, {idle} idle, SNR {:.1} dB, FIBs {:.1} %, {:.2} s",
        e.name,
        e.id,
        snr / frames.max(1) as f32,
        100.0 * fibs / frames.max(1) as f32,
        started.elapsed().as_secs_f32()
    );
    if want.is_some() {
        println!(
            "audio: {good} good, {bad} damaged, {:?} kbit/s",
            decoder.bitrate()
        );
    } else {
        for s in e.services.values() {
            let sub = s
                .audio()
                .and_then(|(sub, kind)| Some((kind, e.subchannels.get(&sub)?)));
            println!(
                "  {:04X} {:<16} {:<8} {:?} {}",
                s.id,
                s.name,
                s.short_name,
                s.programme_type.map(|p| p.0),
                sub.map_or_else(
                    || format!("{:?}", s.components),
                    |(k, s)| format!("{k:?} {} CU {}", s.size, s.protection)
                )
            );
        }
    }
    Ok(())
}
