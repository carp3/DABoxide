// SPDX-License-Identifier: GPL-2.0-or-later
//! Reads samples from an RTL-SDR stick and passes them on through standard output.
//!
//! This is a separate program because the stick driver is GPL-licensed while the
//! rest of DABoxide is MPL-2.0. The two only talk through pipes.
//!
//! ```text
//! daboxide-usb list
//! daboxide-usb watch
//! daboxide-usb stream [--serial S] [--freq HZ] [--gain auto|TENTHS_OF_DB] [--bias-tee]
//! daboxide-usb install-driver | check-driver      (Windows)
//! ```
//!
//! `stream` writes frames: one kind byte, a little-endian `u32` length, then the
//! payload. Kind 1 is unsigned 8-bit I/Q at 2.048 MS/s and kind 2 is a UTF-8 event:
//!
//! * `ready<TAB>tuner<TAB>name<TAB>gains` (gains in tenths of a dB, comma separated)
//! * `tuned<TAB>hz`, `gain<TAB>auto|tenths`, `overflow`
//! * `error<TAB>code<TAB>detail`
//!
//! It reads `freq HZ`, `gain auto|TENTHS` and `quit` lines from standard input, and
//! exits when that closes, so it never outlives the app.

#[cfg(windows)]
mod driver;
mod transfers;

use librtlsdr_rs::{RtlSdrDevice, RtlSdrError};
use std::io::{self, BufRead, Write};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};

const SAMPLE_RATE: u32 = 2_048_000;

pub enum Frame {
    Samples(Vec<u8>),
    Event(String),
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("list") => {
            print!("{}", list().replace('\x1e', "\n"));
            ExitCode::SUCCESS
        }
        Some("watch") => watch(),
        Some("stream") => stream(&args[1..]),
        #[cfg(windows)]
        Some(command @ ("install-driver" | "check-driver")) => {
            let done = if command == "install-driver" {
                driver::install()
            } else {
                driver::check_only()
            };
            if let Err(error) = done {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Some("--version") => {
            println!("daboxide-usb {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!(
                "usage: daboxide-usb list | watch\n       daboxide-usb stream [--serial S] [--freq HZ] \
                 [--gain auto|TENTHS] [--bias-tee]"
            );
            ExitCode::from(2)
        }
    }
}

fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let i = args.iter().position(|a| a == name)?;
    args.get(i + 1).map(String::as_str)
}

fn stream(args: &[String]) -> ExitCode {
    // About one second of samples: enough to ride out a busy moment in the app.
    let (tx, rx) = sync_channel::<Frame>(128);
    let writer = std::thread::spawn(move || {
        let mut out = io::stdout().lock();
        for frame in rx {
            let (kind, data) = match &frame {
                Frame::Samples(v) => (1u8, v.as_slice()),
                Frame::Event(s) => (2u8, s.as_bytes()),
            };
            let mut head = [kind, 0, 0, 0, 0];
            head[1..].copy_from_slice(&(data.len() as u32).to_le_bytes());
            if out
                .write_all(&head)
                .and_then(|()| out.write_all(data))
                .is_err()
            {
                // The app has gone away.
                std::process::exit(0);
            }
            if matches!(frame, Frame::Event(_)) {
                let _ = out.flush();
            }
        }
        let _ = out.flush();
    });

    let result = run(args, &tx);
    let code = match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = tx.send(Frame::Event(format!("error\t{}\t{e}", code_for(&e))));
            ExitCode::FAILURE
        }
    };
    drop(tx);
    let _ = writer.join();
    code
}

/// All connected sticks: tab separated fields, each stick ended by a record separator.
fn list() -> String {
    librtlsdr_rs::list_devices()
        .iter()
        .map(|d| {
            format!(
                "{}\t{}\t{}\t{}\x1e",
                d.serial, d.name, d.manufacturer, d.product
            )
        })
        .collect()
}

/// Prints the list of sticks on one line now and whenever it changes, until standard
/// input closes.
fn watch() -> ExitCode {
    std::thread::spawn(|| {
        let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());
        std::process::exit(0);
    });
    let mut last = None;
    loop {
        let now = list();
        if last.as_ref() != Some(&now) {
            if writeln!(io::stdout(), "{now}").is_err() {
                return ExitCode::SUCCESS;
            }
            last = Some(now);
        }
        std::thread::sleep(std::time::Duration::from_millis(1500));
    }
}

fn code_for(e: &RtlSdrError) -> &'static str {
    match e {
        RtlSdrError::DeviceNotFound { .. } => "no-device",
        RtlSdrError::DeviceBusy | RtlSdrError::Usb(rusb::Error::Busy) => "busy",
        // On macOS and Windows an "access" failure means another program has it open.
        RtlSdrError::Usb(rusb::Error::Access) if cfg!(target_os = "linux") => "permission",
        RtlSdrError::Usb(rusb::Error::Access) => "busy",
        RtlSdrError::Usb(rusb::Error::NotSupported | rusb::Error::NotFound) => "driver",
        RtlSdrError::NoTuner => "no-tuner",
        RtlSdrError::DeviceLost | RtlSdrError::Usb(rusb::Error::NoDevice) => "lost",
        _ => "other",
    }
}

fn set_gain(dev: &mut RtlSdrDevice, value: &str) -> Result<String, RtlSdrError> {
    match value.parse::<i32>() {
        Ok(wanted) => {
            let gain = dev.closest_gain(wanted).unwrap_or(wanted);
            dev.set_tuner_gain_mode(true)?;
            dev.set_tuner_gain(gain)?;
            Ok(format!("gain\t{gain}"))
        }
        Err(_) => {
            dev.set_tuner_gain_mode(false)?;
            Ok("gain\tauto".into())
        }
    }
}

fn run(args: &[String], tx: &SyncSender<Frame>) -> Result<(), RtlSdrError> {
    let index = match option(args, "--serial") {
        Some(serial) => librtlsdr_rs::get_index_by_serial(serial).unwrap_or(0),
        None => 0,
    };
    let mut dev = RtlSdrDevice::open(index)?;
    dev.set_sample_rate(SAMPLE_RATE)?;
    if args.iter().any(|a| a == "--bias-tee") {
        dev.set_bias_tee(true)?;
    }
    let event = |s: String| {
        let _ = tx.send(Frame::Event(s));
    };
    let gains: Vec<String> = dev.tuner_gains().iter().map(ToString::to_string).collect();
    event(format!(
        "ready\t{:?}\t{} {}\t{}",
        dev.tuner_type(),
        dev.manufacturer(),
        dev.product(),
        gains.join(",")
    ));
    event(set_gain(
        &mut dev,
        option(args, "--gain").unwrap_or("auto"),
    )?);
    if let Some(hz) = option(args, "--freq").and_then(|f| f.parse().ok()) {
        dev.set_center_freq(hz)?;
        event(format!("tuned\t{hz}"));
    }
    dev.reset_buffer()?;

    let stop = Arc::new(AtomicBool::new(false));
    let reader = {
        let (handle, stop, tx) = (dev.usb_handle(), stop.clone(), tx.clone());
        std::thread::spawn(move || {
            let ended = transfers::run(&handle, &tx, &stop);
            if let Err(e) = ended {
                let e = RtlSdrError::from(e);
                let _ = tx.send(Frame::Event(format!("error\t{}\t{e}", code_for(&e))));
                // The command loop is blocked on standard input, so leave from here,
                // giving the writer a moment to pass the message on.
                std::thread::sleep(std::time::Duration::from_millis(200));
                std::process::exit(1);
            }
        })
    };

    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let mut words = line.split_whitespace();
        let done = match (words.next(), words.next()) {
            (Some("freq"), Some(hz)) => match hz.parse() {
                Ok(hz) => dev.set_center_freq(hz).map(|()| format!("tuned\t{hz}")),
                Err(_) => continue,
            },
            (Some("gain"), Some(value)) => set_gain(&mut dev, value),
            (Some("quit"), _) => break,
            _ => continue,
        };
        match done {
            Ok(s) => event(s),
            Err(e) => event(format!("error\t{}\t{e}", code_for(&e))),
        }
    }
    stop.store(true, Ordering::Relaxed);
    // If nobody reads our output any more, the reader may be stuck. Leave anyway.
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(1));
        std::process::exit(0);
    });
    let _ = reader.join();
    Ok(())
}
