//! What the native DABoxide apps show, independent of any toolkit.
//!
//! Each function turns the radio's state into finished texts and choices. The apps only
//! have to put them into their system's controls.

use daboxide_core::{
    Appearance, Command, Phase, PictureSource, Problem, Quality, ReceiverChoice, State,
    StationInfo, WebStatus,
};
use daboxide_i18n::Translator;

pub const AUTHOR: &str = "Pedram Azimaei";
pub const SOURCE_URL: &str = "https://github.com/carp3/DABoxide";
pub const ISSUES_URL: &str = "https://github.com/carp3/DABoxide/issues";
pub const ZADIG_URL: &str = "https://zadig.akeo.ie";

/// Something that takes the place of the player: a welcome, a search or a problem.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub symbol: Symbol,
    pub title: String,
    pub text: String,
    /// From 0 to 1, while searching.
    pub progress: Option<f64>,
    pub button: Option<(String, Action)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Symbol {
    Welcome,
    Search,
    Receiver,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Send(Command),
    /// Windows: set up the driver.
    InstallDriver,
    /// Linux: set up access to the stick.
    AllowAccess,
}

#[must_use]
pub fn notice(state: &State, texts: &Translator) -> Option<Notice> {
    if let Some(scan) = &state.scan {
        return Some(Notice {
            symbol: Symbol::Search,
            title: texts.tr_with("scan-channel", &[("channel", scan.channel.as_str().into())]),
            text: texts.tr_with("scan-found", &[("count", scan.found.into())]),
            progress: Some(scan.done as f64 / scan.total.max(1) as f64),
            button: Some((texts.tr("scan-cancel"), Action::Send(Command::CancelScan))),
        });
    }
    if let Some(problem) = state.problem.filter(|p| *p != Problem::AudioOutput) {
        let key = problem.key();
        let button = match problem {
            Problem::DriverMissing => Some((
                texts.tr("problem-driver-missing-action"),
                Action::InstallDriver,
            )),
            Problem::Permission => {
                Some((texts.tr("problem-permission-action"), Action::AllowAccess))
            }
            Problem::NothingFound => Some((texts.tr("scan-again"), Action::Send(Command::Scan))),
            Problem::Installation => None,
            _ => Some((texts.tr("retry"), Action::Send(Command::Retry))),
        };
        return Some(Notice {
            symbol: match problem {
                Problem::NothingFound => Symbol::Search,
                Problem::NoReceiver | Problem::ReceiverLost => Symbol::Receiver,
                _ => Symbol::Warning,
            },
            title: texts.tr(key),
            text: texts.tr(&format!("{key}-text")),
            progress: None,
            button,
        });
    }
    state.stations.is_empty().then(|| Notice {
        symbol: Symbol::Welcome,
        title: texts.tr("welcome-title"),
        text: texts.tr("welcome-text"),
        progress: None,
        button: Some((texts.tr("scan-start"), Action::Send(Command::Scan))),
    })
}

/// The stations beside the player: recent ones, then the listener's own.
#[must_use]
pub fn sidebar(state: &State) -> [Vec<StationInfo>; 2] {
    [&state.recent, &state.favourites].map(|list| {
        let known = list.iter().filter_map(|&id| state.find(id));
        known.cloned().collect()
    })
}

/// What can be done about a station's picture, as labels for a menu: choosing one, and
/// removing the listener's own. A logo that the station broadcasts always has priority, so
/// there is nothing to choose then.
#[must_use]
pub fn picture_menu(
    state: &State,
    station: u32,
    texts: &Translator,
) -> (Option<String>, Option<String>) {
    let source = state.logo_sources.get(&station);
    let choose = source != Some(&PictureSource::Logo);
    let remove = source == Some(&PictureSource::Own);
    (
        choose.then(|| texts.tr("picture-choose")),
        remove.then(|| texts.tr("picture-remove")),
    )
}

/// The technical details of a station on one line, for the list of all stations.
#[must_use]
pub fn facts(station: &StationInfo, texts: &Translator) -> String {
    let bitrate = texts.quantity(station.bitrate.into(), 0, "kbit/s");
    texts.ltr(format!(
        "{} · {bitrate} · {}",
        station.channel,
        station.codec.label()
    ))
}

/// The line above the list of all stations: how many were found, or how the scan is going.
#[must_use]
pub fn list_status(state: &State, found: usize, wanted: &str, texts: &Translator) -> String {
    if let Some(scan) = &state.scan {
        return texts.tr_with("scan-channel", &[("channel", scan.channel.clone().into())]);
    }
    if found == 0 && !wanted.is_empty() {
        return texts.tr("search-empty");
    }
    texts.tr_with("station-count", &[("count", found.into())])
}

/// The "now playing" view.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Player {
    pub name: String,
    pub title: String,
    pub subtitle: String,
    /// Playing on this computer or trying to, so the main button stops.
    pub on: bool,
    pub favourite: bool,
    /// Label and value pairs.
    pub details: Vec<(String, String)>,
}

#[must_use]
pub fn player(state: &State, texts: &Translator) -> Player {
    let Some(station) = state.current() else {
        return Player {
            name: texts.tr("no-station"),
            ..Player::default()
        };
    };
    let explain = |key: &str| (texts.tr(key), texts.tr(&format!("{key}-text")));
    let (title, subtitle) = if state.is_on() && state.in_browser {
        explain("in-browser")
    } else if state.is_on() && state.problem == Some(Problem::AudioOutput) {
        explain("problem-audio-output")
    } else {
        match (state.phase, &state.title) {
            (Phase::NoSignal, _) => explain("problem-no-signal"),
            (_, Some(title)) => (title.clone(), state.artist.clone().unwrap_or_default()),
            (Phase::Connecting, None) if state.text.is_empty() => {
                (texts.tr("connecting"), String::new())
            }
            (_, None) => (state.text.clone(), String::new()),
        }
    };
    Player {
        name: station.name.clone(),
        title,
        subtitle,
        on: state.is_here(),
        favourite: state.is_favourite(station.id),
        details: vec![
            (texts.tr("channel"), station.channel.clone()),
            (texts.tr("frequency"), frequency(station, texts)),
            (
                texts.tr("bitrate"),
                texts.quantity(station.bitrate.into(), 0, "kbit/s"),
            ),
            (texts.tr("format"), station.codec.label().into()),
        ],
    }
}

fn frequency(station: &StationInfo, texts: &Translator) -> String {
    let mhz = f64::from(station.frequency().unwrap_or_default()) / 1e6;
    texts.quantity(mhz, 3, "MHz")
}

/// The label of a button that adds or removes a favourite.
#[must_use]
pub fn favourite_label(favourite: bool, texts: &Translator) -> String {
    texts.tr(if favourite {
        "favourite-remove"
    } else {
        "favourite-add"
    })
}

/// Stations that match a search, by name, multiplex or channel.
#[must_use]
pub fn search<'a>(stations: &'a [StationInfo], wanted: &str) -> Vec<&'a StationInfo> {
    let wanted = wanted.trim().to_lowercase();
    let matches = |s: &&StationInfo| {
        [&s.name, &s.ensemble, &s.channel]
            .iter()
            .any(|t| t.to_lowercase().contains(&wanted))
    };
    stations.iter().filter(matches).collect()
}

/// The reception view.
#[derive(Debug, Clone, PartialEq)]
pub struct Reception {
    pub quality: Quality,
    /// From 0 to 1.
    pub meter: f64,
    pub title: String,
    pub text: String,
    pub details: Vec<(String, String)>,
}

#[must_use]
pub fn reception(state: &State, texts: &Translator) -> Reception {
    let signal = &state.signal;
    let received = state.is_on() && signal.quality != Quality::None;
    let text = match signal.quality {
        _ if !state.is_on() => "signal-idle-text",
        Quality::Good => "signal-good-text",
        Quality::Fair => "signal-fair-text",
        Quality::Poor | Quality::None => "signal-poor-text",
    };
    let db = |value: f32| texts.quantity(value.into(), 1, "dB");
    let when = |shown: bool, value: String| if shown { value } else { "–".into() };
    let station = state.current().filter(|_| state.is_on());
    let details = vec![
        ("signal-snr", when(received, db(signal.snr))),
        (
            "signal-intact",
            when(
                received,
                texts.quantity(f64::from(signal.intact) * 100.0, 1, "%"),
            ),
        ),
        ("signal-level", when(received, db(signal.level))),
        (
            "signal-gain",
            when(
                received,
                signal.gain.map_or("–".into(), |g| db(g as f32 / 10.0)),
            ),
        ),
        (
            "signal-offset",
            when(
                received,
                texts.quantity(f64::from(signal.offset) / 1000.0, 1, "kHz"),
            ),
        ),
        (
            "signal-multiplex",
            station.map_or("–".into(), |s| s.ensemble.clone()),
        ),
        (
            "signal-protection",
            station.map_or("–".into(), |s| s.protection.clone()),
        ),
        (
            "signal-tuner",
            when(
                !state.receiver.tuner.is_empty(),
                state.receiver.tuner.clone(),
            ),
        ),
    ];
    Reception {
        quality: if state.is_on() {
            signal.quality
        } else {
            Quality::None
        },
        meter: if state.is_on() {
            signal.meter.into()
        } else {
            0.0
        },
        title: texts.tr(if state.is_on() {
            signal.quality.key()
        } else {
            "nav-signal"
        }),
        text: texts.tr(text),
        details: details
            .into_iter()
            .map(|(key, value)| (texts.tr(key), value))
            .collect(),
    }
}

/// The line at the bottom of the window: receiver on one side, reception on the other.
#[must_use]
pub fn status_line(state: &State, texts: &Translator) -> (bool, String, String) {
    let connected = state.receiver.connected;
    let receiver = match &state.preferences.receiver {
        ReceiverChoice::Network(address) => {
            format!("{} · {address}", texts.tr("receiver-network"))
        }
        _ if connected => texts.tr("receiver-connected"),
        _ => texts.tr("receiver-disconnected"),
    };
    let reception = if state.is_on() && state.signal.quality != Quality::None {
        let snr = texts.quantity(state.signal.snr.into(), 1, "dB");
        format!("{} · {snr}", texts.tr(state.signal.quality.key()))
    } else {
        String::new()
    };
    (connected, receiver, reception)
}

/// An entry of the menu behind the tray icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayItem {
    /// Shows or hides the window.
    Window(String),
    /// Only informs.
    Text(String),
    Send {
        label: String,
        command: Command,
        checked: bool,
    },
    /// Turns the web server on or off.
    WebServer {
        label: String,
        on: bool,
    },
    OpenPage {
        label: String,
        address: String,
    },
    Separator,
    Quit(String),
}

#[must_use]
pub fn tray_menu(state: &State, texts: &Translator, window_visible: bool) -> Vec<TrayItem> {
    let window = if window_visible {
        "menu-hide"
    } else {
        "menu-show"
    };
    let mut menu = vec![TrayItem::Window(texts.tr(window)), TrayItem::Separator];
    if let Some(station) = state.current() {
        let mut playing = station.name.clone();
        if let (true, Some(title)) = (state.is_here(), &state.title) {
            playing = format!("{playing} · {title}");
        }
        menu.push(TrayItem::Text(shorten(&playing)));
        menu.push(TrayItem::Send {
            label: texts.tr(if state.is_here() { "stop" } else { "play" }),
            command: Command::Toggle,
            checked: false,
        });
        menu.push(TrayItem::Separator);
    }
    let favourites = state
        .favourites
        .iter()
        .filter_map(|&id| state.find(id))
        .take(10);
    let before = menu.len();
    menu.extend(favourites.map(|s| TrayItem::Send {
        label: s.name.clone(),
        command: Command::Play(Some(s.id)),
        checked: state.is_here() && state.station == Some(s.id),
    }));
    if menu.len() > before {
        menu.push(TrayItem::Separator);
    }
    menu.push(TrayItem::WebServer {
        label: texts.tr("web-server"),
        on: state.preferences.web.enabled,
    });
    if let WebStatus::Running(address) = &state.web {
        menu.push(TrayItem::OpenPage {
            label: texts.tr("web-open"),
            address: address.clone(),
        });
    }
    menu.push(TrayItem::Separator);
    menu.push(TrayItem::Quit(texts.tr("menu-quit")));
    menu
}

fn shorten(text: &str) -> String {
    const MOST: usize = 48;
    if text.chars().count() <= MOST {
        return text.into();
    }
    let short: String = text.chars().take(MOST - 1).collect();
    format!("{}…", short.trim_end())
}

/// Text for the tray icon and similar places: what is playing.
#[must_use]
pub fn summary(state: &State) -> String {
    match state.current().filter(|_| state.is_here()) {
        Some(station) => format!("DABoxide · {}", station.name),
        None => "DABoxide".into(),
    }
}

/// What the web server is doing, and whether that is a problem.
#[must_use]
pub fn web_status(state: &State, texts: &Translator) -> (String, bool) {
    let port = |key, port: u16| texts.tr_with(key, &[("port", port.to_string().into())]);
    match &state.web {
        WebStatus::Off => (texts.tr("web-text"), false),
        WebStatus::Running(address) => {
            let running = texts.tr_with("web-running", &[("address", address.as_str().into())]);
            let web = &state.preferences.web;
            if web.network && web.password.is_empty() {
                (
                    format!("{running}\n{}", texts.tr("web-open-warning")),
                    false,
                )
            } else {
                (running, false)
            }
        }
        WebStatus::PortBusy(p) => (port("web-port-busy", *p), true),
        WebStatus::PortReserved(p) => (port("web-port-reserved", *p), true),
        WebStatus::Failed => (texts.tr("web-failed"), true),
    }
}

/// Choices for the receiver, each with its label. The network receiver comes last.
#[must_use]
pub fn receivers(state: &State, texts: &Translator) -> Vec<(ReceiverChoice, String)> {
    let mut choices = vec![(ReceiverChoice::Automatic, texts.tr("automatic"))];
    for (serial, name) in &state.receiver.available {
        choices.push((
            ReceiverChoice::Usb(serial.clone()),
            format!("{name} ({serial})"),
        ));
    }
    let chosen = &state.preferences.receiver;
    if let ReceiverChoice::Usb(serial) = chosen
        && choices.iter().all(|c| c.0 != *chosen)
    {
        choices.push((chosen.clone(), serial.clone()));
    }
    let address = match chosen {
        ReceiverChoice::Network(address) => address.clone(),
        _ => String::new(),
    };
    choices.push((
        ReceiverChoice::Network(address),
        texts.tr("receiver-network"),
    ));
    choices
}

/// Choices for the language: automatic first, then every language in its own name.
#[must_use]
pub fn languages(texts: &Translator) -> Vec<(Option<&'static str>, String)> {
    std::iter::once((None, texts.tr("automatic")))
        .chain(
            daboxide_i18n::LANGUAGES
                .iter()
                .map(|l| (Some(l.code), l.name.into())),
        )
        .collect()
}

#[must_use]
pub fn appearances(texts: &Translator) -> [(Appearance, String); 3] {
    [
        (Appearance::System, texts.tr("automatic")),
        (Appearance::Light, texts.tr("appearance-light")),
        (Appearance::Dark, texts.tr("appearance-dark")),
    ]
}

/// Names the author, for the "About" window.
#[must_use]
pub fn author(texts: &Translator) -> String {
    texts.tr_with("about-author", &[("name", AUTHOR.into())])
}

/// Steps for installing the Windows driver by hand, should [`Action::InstallDriver`] fail.
#[must_use]
pub fn driver_steps(texts: &Translator) -> [String; 4] {
    [
        "driver-step-download",
        "driver-step-list",
        "driver-step-choose",
        "driver-step-install",
    ]
    .map(|key| texts.tr(key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use daboxide_core::{Codec, ScanProgress};
    use std::sync::Arc;

    fn state() -> State {
        let station = |id, name: &str| StationInfo {
            id,
            name: name.into(),
            short_name: String::new(),
            channel: "11D".into(),
            ensemble: "Bayern".into(),
            codec: Codec::DabPlus,
            bitrate: 96,
            genre: None,
            protection: "EEP 3-A".into(),
            ensemble_id: 0,
            country: 0,
        };
        State {
            stations: Arc::new(vec![station(1, "BAYERN 3"), station(2, "egoFM")]),
            favourites: Arc::new(vec![2]),
            station: Some(1),
            ..State::default()
        }
    }

    fn english() -> Translator {
        Translator::new(Some("en"))
    }

    #[test]
    fn notices_come_in_order_of_importance() {
        let texts = english();
        let title = |s: &State| notice(s, &texts).map(|n| n.title);
        assert_eq!(title(&State::default()).unwrap(), "Welcome to DABoxide");
        let mut s = state();
        assert_eq!(title(&s), None);
        s.problem = Some(Problem::ReceiverBusy);
        assert_eq!(title(&s).unwrap(), "The radio stick is in use");
        s.scan = Some(ScanProgress {
            channel: "5C".into(),
            done: 1,
            total: 4,
            found: 1,
        });
        let shown = notice(&s, &texts).unwrap();
        assert_eq!(
            (shown.title.as_str(), shown.text.as_str()),
            ("Searching channel 5C…", "1 station found")
        );
        assert_eq!(shown.progress, Some(0.25));
        s.scan = None;
        // No sound output is shown in the player instead.
        s.problem = Some(Problem::AudioOutput);
        assert_eq!(title(&s), None);
        s.phase = Phase::Connecting;
        assert_eq!(player(&s, &texts).title, "No sound output");
    }

    #[test]
    fn player_shows_what_is_known() {
        let mut s = state();
        let shown = player(&s, &Translator::new(Some("de")));
        assert_eq!(shown.name, "BAYERN 3");
        assert_eq!(shown.details[1], ("Frequenz".into(), "222,064 MHz".into()));
        assert!(!shown.on && !shown.favourite);
        s.phase = Phase::Connecting;
        assert_eq!(player(&s, &english()).title, "Connecting…");
        s.phase = Phase::Playing;
        s.text = "The Carriers - Band III Blues".into();
        assert_eq!(player(&s, &english()).title, s.text);
        s.title = Some("Band III Blues".into());
        s.artist = Some("The Carriers".into());
        assert_eq!(player(&s, &english()).subtitle, "The Carriers");
        // Pressing play brings the sound back from a browser.
        s.in_browser = true;
        let shown = player(&s, &english());
        assert_eq!(
            (shown.title.as_str(), shown.on),
            ("Playing in a web browser", false)
        );
    }

    #[test]
    fn tray_menu_follows_the_state() {
        let mut s = state();
        s.preferences.web.enabled = true;
        s.web = WebStatus::Running("http://127.0.0.1:8642".into());
        let menu = tray_menu(&s, &english(), true);
        assert_eq!(menu[0], TrayItem::Window("Hide DABoxide".into()));
        assert!(menu.contains(&TrayItem::Text("BAYERN 3".into())));
        assert!(menu.contains(&TrayItem::WebServer {
            label: "Web server".into(),
            on: true
        }));
        assert!(menu.iter().any(|i| matches!(i, TrayItem::OpenPage { .. })));
        assert_eq!(shorten(&"long ".repeat(20)).chars().count(), 48);
    }

    #[test]
    fn searches_names_and_channels() {
        let s = state();
        assert_eq!(search(&s.stations, " EGO ").len(), 1);
        assert_eq!(search(&s.stations, "11d").len(), 2);
        assert_eq!(search(&s.stations, "").len(), 2);
        assert!(search(&s.stations, "xyz").is_empty());
    }
}
