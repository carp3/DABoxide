//! Test mode: walks through the app and photographs it. Not part of normal builds.
//!
//! Reads one instruction per line from standard input: `tab N`, `settings`, `about`,
//! `close`, `tray`, `menu`, `space`, `language CODE`, `look light|dark`, `play NAME`,
//! `picture NAME=FILE`, `wait MS`, `state`, `side`, `shot FILE` (all visible windows) and `quit`.

use crate::app::app;
use crate::kit::ns;
use daboxide_core::{Appearance, Command};
use dispatch2::DispatchQueue;
use objc2_app_kit::*;
use objc2_foundation::{NSDictionary, NSPoint};
use std::io::BufRead;
use std::time::Duration;

pub fn start() {
    std::thread::spawn(|| {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if let Some(ms) = line.strip_prefix("wait ") {
                std::thread::sleep(Duration::from_millis(ms.parse().unwrap_or(0)));
                continue;
            }
            DispatchQueue::main().exec_async(move || run(&line));
            std::thread::sleep(Duration::from_millis(60));
        }
    });
}

fn run(line: &str) {
    let app = app();
    let ns_app = NSApplication::sharedApplication(app.mtm);
    let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
    match word {
        "tab" => app.main().show_tab(rest.parse().unwrap_or(0)),
        "settings" => crate::settings::show(),
        "about" => crate::app::about(),
        "close" => app.window.performClose(None),
        "tray" => app.toggle_window(),
        "menu" => {
            let menu = crate::menus::tray_menu(&app, false);
            for item in menu.itemArray() {
                println!("menu: [{}] {}", item.state(), item.title());
            }
        }
        "space" => {
            let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
                NSEventType::KeyDown, NSPoint::ZERO, NSEventModifierFlags::empty(), 0.0,
                app.window.windowNumber(), None, &ns(" "), &ns(" "), false, 49,
            );
            if let Some(event) = event {
                ns_app.sendEvent(&event);
            }
        }
        "language" => {
            let code = (rest != "auto").then(|| rest.to_owned());
            app.change_preferences(|p| p.language = code);
        }
        "look" => app.change_preferences(|p| {
            p.appearance = if rest == "dark" {
                Appearance::Dark
            } else {
                Appearance::Light
            };
        }),
        "play" => {
            let state = app.engine.state();
            let station = state.stations.iter().find(|s| s.name == rest).map(|s| s.id);
            app.engine.send(Command::Play(station));
        }
        "picture" => {
            // `picture NAME=FILE`, or nothing after the sign to remove it.
            let (name, file) = rest.split_once('=').unwrap_or((rest, ""));
            let data = std::fs::read(file).ok();
            let image = data.and_then(|d| crate::kit::picture(&d));
            let image = image.and_then(|i| crate::pictures::shrink(&i));
            println!("picture: {image:?}");
            let state = app.engine.state();
            if let Some(station) = state.stations.iter().find(|s| s.name == name) {
                app.engine.send(Command::Picture(station.id, image));
                for item in crate::pictures::station_menu(station.id).itemArray() {
                    println!("station menu: {}", item.title());
                }
            }
        }
        "state" => {
            let s = app.engine.state();
            println!(
                "state: {:?} {:?} {:?} window {}",
                s.phase,
                s.problem,
                s.title,
                app.window.isVisible()
            );
        }
        "side" => println!("side: {}", app.main().side_report()),
        "shot" => {
            for (n, window) in ns_app
                .windows()
                .iter()
                .filter(|w| w.isVisible())
                .enumerate()
            {
                let Some(frame) = window.contentView().and_then(|v| unsafe { v.superview() })
                else {
                    continue;
                };
                let Some(image) = frame.bitmapImageRepForCachingDisplayInRect(frame.bounds())
                else {
                    continue;
                };
                frame.cacheDisplayInRect_toBitmapImageRep(frame.bounds(), &image);
                let data = unsafe {
                    image.representationUsingType_properties(
                        NSBitmapImageFileType::PNG,
                        &NSDictionary::new(),
                    )
                };
                if let Some(data) = data.filter(|_| frame.bounds().size.width > 60.0) {
                    data.writeToFile_atomically(&ns(&format!("{rest}-{n}.png")), true);
                }
            }
        }
        "quit" => ns_app.terminate(None),
        _ => eprintln!("unknown instruction: {line}"),
    }
}
