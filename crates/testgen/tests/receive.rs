//! Sends artificial signals through the real decoder.

use daboxide_dab::{AudioFrame, AudioKind, Decoder, DynamicLabel, Event};
use daboxide_testgen::{Codec, Multiplex, Station, picture};

fn receive(multiplex: &Multiplex, seconds: f32, station: u32) -> (Decoder, Vec<Event>) {
    let samples = multiplex.samples(seconds);
    let mut decoder = Decoder::new();
    decoder.select(Some(station));
    // An odd chunk size, as a pipe may deliver.
    let events = samples
        .chunks(100_002)
        .flat_map(|c| decoder.push(c))
        .collect();
    (decoder, events)
}

fn audio(events: &[Event]) -> (usize, usize) {
    let frames = events.iter().filter_map(|e| match e {
        Event::Audio(AudioFrame::Aac { data, .. } | AudioFrame::Mp2 { data }) => {
            Some(data.is_some())
        }
        _ => None,
    });
    frames.fold((0, 0), |(good, bad), ok| {
        (good + usize::from(ok), bad + usize::from(!ok))
    })
}

#[test]
fn station_list() {
    let (decoder, _) = receive(&Multiplex::demo(), 1.5, 0);
    let ensemble = decoder.ensemble();
    assert_eq!(ensemble.id, Some(0x10FF));
    assert_eq!(ensemble.name, "DABoxide Test");
    let found: Vec<_> = ensemble
        .stations()
        .map(|s| {
            (
                s.id,
                s.name.as_str(),
                s.audio().map(|a| a.1),
                s.programme_type.map(|p| p.0),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            (0x1001, "Radio Oxide", Some(AudioKind::Aac), Some(10)),
            (0x1002, "Café Zürich", Some(AudioKind::Aac), Some(10)),
            (0x1003, "Classic Mono", Some(AudioKind::Mp2), Some(10)),
        ]
    );
}

#[test]
fn text_image_and_logos() {
    let demo = Multiplex::demo();
    let (_, events) = receive(&demo, 7.0, 0x1001);
    let label = events.iter().rev().find_map(|e| match e {
        Event::Label(l) => Some(l.clone()),
        _ => None,
    });
    assert_eq!(
        label,
        Some(DynamicLabel {
            text: "The Carriers - Band III Blues".into(),
            title: Some("Band III Blues".into()),
            artist: Some("The Carriers".into()),
        })
    );
    let image = events.iter().find_map(|e| match e {
        Event::Image { image, .. } => Some(image),
        _ => None,
    });
    let image = image.expect("slideshow image");
    assert_eq!(image.name, "cover.png");
    assert_eq!(Some(&image.data), demo.stations[0].image.as_ref());
    for station in demo.stations.iter().filter(|s| s.logo.is_some()) {
        let logo = events.iter().find_map(|e| match e {
            Event::Logo {
                service,
                data,
                width: 128,
                height: 128,
                ..
            } if *service == u32::from(station.id) => Some(data),
            _ => None,
        });
        assert_eq!(logo, station.logo.as_ref(), "{}", station.name);
    }
}

#[test]
fn original_dab() {
    let (decoder, events) = receive(&Multiplex::demo(), 3.0, 0x1003);
    let (good, bad) = audio(&events);
    assert!(good > 90 && bad == 0, "{good} good, {bad} bad");
    assert_eq!(decoder.bitrate(), Some(64));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Label(l) if l.title.as_deref() == Some("Layer Two")))
    );
}

#[test]
fn audio_survives_noise() {
    for snr in [25.0, 12.0, 8.0] {
        let (_, events) = receive(
            &Multiplex {
                snr,
                ..Multiplex::demo()
            },
            3.0,
            0x1002,
        );
        let (good, bad) = audio(&events);
        assert!(good > 50 && bad == 0, "{snr} dB: {good} good, {bad} bad");
    }
}

#[test]
fn tuning_errors_are_corrected() {
    for offset in [-41_300.0, -500.0, 0.0, 499.0, 27_800.0] {
        let (_, events) = receive(
            &Multiplex {
                offset,
                ..Multiplex::demo()
            },
            2.0,
            0x1001,
        );
        let (good, bad) = audio(&events);
        assert!(good > 30 && bad == 0, "{offset} Hz: {good} good, {bad} bad");
        let measured = events.iter().rev().find_map(|e| match e {
            Event::Signal(s) => Some(s.offset),
            _ => None,
        });
        assert!(
            (measured.unwrap() - offset).abs() < 20.0,
            "{offset} Hz: {measured:?}"
        );
    }
}

#[test]
fn noise_alone_is_not_a_station() {
    let quiet = Multiplex {
        snr: -40.0,
        ..Multiplex::demo()
    };
    let (decoder, events) = receive(&quiet, 2.0, 0x1001);
    assert_eq!(decoder.ensemble().stations().count(), 0);
    assert!(
        events
            .iter()
            .all(|e| matches!(e, Event::Signal(s) if !s.locked))
    );
}

#[test]
fn recovers_after_an_interruption() {
    let demo = Multiplex::demo();
    let mut samples = demo.samples(2.0);
    // A quarter of a second is lost, then the signal carries on somewhere else in the frame.
    samples.extend(vec![127; 1_000_000]);
    samples.extend(&demo.samples(3.0)[70_000..]);
    let mut decoder = Decoder::new();
    decoder.select(Some(0x1001));
    let events: Vec<_> = samples
        .chunks(65_536)
        .flat_map(|c| decoder.push(c))
        .collect();
    let broken = |e: &Event| matches!(e, Event::Audio(AudioFrame::Aac { data: None, .. }));
    let last = events.iter().rposition(broken).unwrap_or(0);
    let lost = events.iter().filter(|e| broken(e)).count();
    let (good, _) = audio(&events[last..]);
    assert!(
        good > 40 && lost < 15,
        "{good} good after the gap, {lost} lost"
    );
}

#[test]
fn many_stations() {
    let stations = (0..12)
        .map(|n| Station {
            image: Some(picture(64, 64, [n * 20, 90, 120])),
            ..Station::new(0x2000 + u16::from(n), &format!("Station {n}"), Codec::Aac)
        })
        .collect();
    let (decoder, events) = receive(
        &Multiplex {
            stations,
            ..Multiplex::demo()
        },
        3.0,
        0x200B,
    );
    assert_eq!(decoder.ensemble().stations().count(), 12);
    assert!(audio(&events).0 > 50);
}
