//! DAB+ radio for the command line.

use clap::{Parser, Subcommand};
use daboxide_core::{Command, Engine, Options, Phase, Problem, State, StationInfo};
use daboxide_i18n::Translator;
use daboxide_web::{Config, Server};
use std::io::{ErrorKind, IsTerminal, Write};
use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

#[derive(Parser)]
#[command(name = "daboxide-cli", version, about, arg_required_else_help = true)]
struct Arguments {
    /// Folder for stations and settings [default: the same as the app]
    #[arg(long, global = true, value_name = "FOLDER")]
    data: Option<PathBuf>,
    /// Language of messages, such as en or de [default: the system's]
    #[arg(long, global = true, value_name = "CODE")]
    language: Option<String>,
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Search all channels for stations
    Scan,
    /// List the stations found by the last search
    List {
        /// Print JSON instead of a table
        #[arg(long)]
        json: bool,
    },
    /// Play a station
    Play {
        /// Name, part of a name, or number from the list [default: the last one]
        station: Option<String>,
        /// Loudness from 0 to 100
        #[arg(long, value_name = "PERCENT", value_parser = clap::value_parser!(u8).range(0..=100))]
        volume: Option<u8>,
    },
    /// Run the web server, for listening and control in a browser
    Serve {
        /// Port to use [default: the one from the app's settings, or 8642]
        #[arg(long)]
        port: Option<u16>,
        /// Address to listen on: "local", "network" or an IP address
        /// [default: as in the app's settings, or local]
        #[arg(long, value_name = "ADDRESS", value_parser = parse_bind)]
        bind: Option<IpAddr>,
        /// Password for the page. Better set through DABOXIDE_PASSWORD, because other
        /// users of this computer can see command lines.
        #[arg(long, env = "DABOXIDE_PASSWORD", hide_env_values = true)]
        password: Option<String>,
        /// Host name under which a proxy makes the page available
        #[arg(long, value_name = "NAME")]
        host_name: Option<String>,
    },
    /// List connected radio sticks
    Devices,
}

fn parse_bind(text: &str) -> Result<IpAddr, String> {
    match text {
        "local" => Ok(Ipv4Addr::LOCALHOST.into()),
        "network" => Ok(Ipv4Addr::UNSPECIFIED.into()),
        _ => text
            .parse()
            .map_err(|_| "expected local, network or an IP address".into()),
    }
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    let mut options = Options::default();
    if let Some(data) = arguments.data {
        options.paths.data = data;
    }
    // The web server plays in browsers only, and needs no sound device.
    options.sound = !matches!(arguments.action, Action::Serve { .. });
    let radio = Radio::new(options, arguments.language.as_deref());
    let result = match arguments.action {
        Action::Scan => radio.scan(),
        Action::List { json } => radio.list(json),
        Action::Play { station, volume } => radio.play(station.as_deref(), volume),
        Action::Serve {
            port,
            bind,
            password,
            host_name,
        } => radio.serve(port, bind, password, host_name),
        Action::Devices => radio.devices(),
    };
    radio.engine.shutdown();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

struct Radio {
    engine: Engine,
    changes: Receiver<()>,
    texts: Translator,
}

impl Radio {
    fn new(options: Options, language: Option<&str>) -> Self {
        let engine = Engine::start(options);
        let (sender, changes) = channel();
        engine.on_change(move || {
            let _ = sender.send(());
        });
        let saved = engine.state().preferences.language.clone();
        let texts = Translator::new(language.or(saved.as_deref()));
        Self {
            engine,
            changes,
            texts,
        }
    }

    /// Waits for news, and returns the latest state.
    fn next(&self) -> Arc<State> {
        let _ = self.changes.recv_timeout(Duration::from_secs(1));
        while self.changes.try_recv().is_ok() {}
        self.engine.state()
    }

    fn explain(&self, problem: Problem) -> String {
        let key = problem.key();
        format!(
            "{}\n{}",
            self.texts.tr(key),
            self.texts.tr(&format!("{key}-text"))
        )
    }

    fn scan(&self) -> Result<(), String> {
        self.engine.send(Command::Scan);
        let mut line = Line::default();
        let mut started = false;
        loop {
            let state = self.next();
            if let Some(problem) = state.problem {
                line.end();
                return Err(self.explain(problem));
            }
            if let Some(scan) = &state.scan {
                started = true;
                let channel = self
                    .texts
                    .tr_with("scan-channel", &[("channel", scan.channel.as_str().into())]);
                let found = self
                    .texts
                    .tr_with("scan-found", &[("count", scan.found.into())]);
                line.show(&format!(
                    "{:3} %  {channel}  {found}",
                    100 * scan.done / scan.total
                ));
            } else if started && state.phase == Phase::Stopped {
                line.end();
                print_table(&state.stations);
                println!(
                    "{}",
                    self.texts
                        .tr_with("scan-found", &[("count", state.stations.len().into())])
                );
                return Ok(());
            }
        }
    }

    fn stations(&self) -> Result<Arc<Vec<StationInfo>>, String> {
        let stations = self.engine.state().stations.clone();
        if stations.is_empty() {
            return Err(self.texts.tr("cli-no-stations"));
        }
        Ok(stations)
    }

    fn list(&self, json: bool) -> Result<(), String> {
        let stations = self.stations()?;
        if json {
            let text = serde_json::to_string_pretty(&*stations).map_err(|e| e.to_string())?;
            println!("{text}");
        } else {
            print_table(&stations);
        }
        Ok(())
    }

    fn play(&self, wanted: Option<&str>, volume: Option<u8>) -> Result<(), String> {
        let stations = self.stations()?;
        let station = match wanted {
            Some(name) => find(&stations, name).ok_or_else(|| {
                self.texts
                    .tr_with("cli-unknown-station", &[("name", name.into())])
            })?,
            None => self
                .engine
                .state()
                .current()
                .cloned()
                .unwrap_or_else(|| stations[0].clone()),
        };
        if let Some(volume) = volume {
            self.engine.send(Command::Volume(volume));
        }
        println!(
            "{} · {} · {} {} kbit/s",
            station.name,
            station.channel,
            station.codec.label(),
            station.bitrate
        );
        println!("{}\n", self.texts.tr("cli-stop-hint"));
        self.engine.send(Command::Play(Some(station.id)));

        let mut line = Line::default();
        let (mut text, mut problem) = (String::new(), None);
        loop {
            let state = self.next();
            if state.problem != problem {
                problem = state.problem;
                if let Some(problem) = problem {
                    line.end();
                    eprintln!("{}", self.explain(problem));
                    if matches!(problem, Problem::Installation | Problem::UnknownTuner) {
                        return Err(String::new());
                    }
                }
            }
            if !state.text.is_empty() && state.text != text {
                text.clone_from(&state.text);
                line.end();
                println!("♪ {text}");
            }
            line.show(&match state.phase {
                Phase::Playing => format!(
                    "{} · {} dB",
                    self.texts.tr(state.signal.quality.key()),
                    self.texts.decimal(state.signal.snr.into(), 1)
                ),
                Phase::NoSignal => self.texts.tr("no-signal"),
                _ => self.texts.tr("connecting"),
            });
        }
    }

    fn serve(
        &self,
        port: Option<u16>,
        bind: Option<IpAddr>,
        password: Option<String>,
        host: Option<String>,
    ) -> Result<(), String> {
        let saved = self.engine.state().preferences.web.clone();
        let mut config = Config {
            host,
            ..Config::from(&saved)
        };
        config.address.set_port(port.unwrap_or(saved.port));
        if let Some(ip) = bind {
            config.address.set_ip(ip);
        }
        if let Some(password) = password {
            config.password = password;
        }
        let port = config.address.port();
        let server = Server::start(&self.engine, &config).map_err(|e| {
            let with_port = |key| {
                self.texts
                    .tr_with(key, &[("port", port.to_string().into())])
            };
            match e.kind() {
                ErrorKind::AddrInUse => with_port("web-port-busy"),
                ErrorKind::PermissionDenied => with_port("web-port-reserved"),
                _ => format!("{}\n{e}", self.texts.tr("web-failed")),
            }
        })?;
        println!(
            "{}",
            self.texts
                .tr_with("web-running", &[("address", server.url().into())])
        );
        if !config.address.ip().is_loopback() && config.password.is_empty() {
            println!("{}", self.texts.tr("web-open-warning"));
        }
        daboxide_radiodns::follow(&self.engine);
        println!("{}", self.texts.tr("cli-stop-hint"));
        loop {
            std::thread::park();
        }
    }

    fn devices(&self) -> Result<(), String> {
        let started = Instant::now();
        loop {
            let state = self.next();
            for (serial, name) in &state.receiver.available {
                println!("{serial}\t{name}");
            }
            if !state.receiver.available.is_empty() {
                return Ok(());
            }
            if let Some(problem) = state.problem {
                return Err(self.explain(problem));
            }
            if started.elapsed() > Duration::from_secs(2) {
                return Err(self.explain(Problem::NoReceiver));
            }
        }
    }
}

/// Finds a station by number, exact name, beginning or part of its name.
fn find(stations: &[StationInfo], wanted: &str) -> Option<StationInfo> {
    let number = wanted
        .parse::<usize>()
        .ok()
        .and_then(|n| stations.get(n.checked_sub(1)?));
    let wanted = wanted.to_lowercase();
    let name = |s: &&StationInfo| s.name.to_lowercase();
    stations
        .iter()
        .find(|s| name(s) == wanted)
        .or(number)
        .or_else(|| stations.iter().find(|s| name(s).starts_with(&wanted)))
        .or_else(|| stations.iter().find(|s| name(s).contains(&wanted)))
        .cloned()
}

fn print_table(stations: &[StationInfo]) {
    for (n, s) in stations.iter().enumerate() {
        println!(
            "{:3}  {:16}  {:>3}  {:4}  {:3} kbit/s",
            n + 1,
            s.name,
            s.channel,
            s.codec.label(),
            s.bitrate
        );
    }
}

/// A line that is updated in place. Shows nothing when the output is not a terminal.
#[derive(Default)]
struct Line {
    shown: String,
}

impl Line {
    fn show(&mut self, text: &str) {
        if text != self.shown && std::io::stdout().is_terminal() {
            print!("\r\x1b[K{text}");
            let _ = std::io::stdout().flush();
            text.clone_into(&mut self.shown);
        }
    }

    fn end(&mut self) {
        if !self.shown.is_empty() {
            print!("\r\x1b[K");
            self.shown.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daboxide_core::Codec;

    #[test]
    fn finds_stations_by_what_people_type() {
        let stations: Vec<StationInfo> = ["80s80s", "Bayern 2", "BAYERN 3", "egoFM"]
            .iter()
            .zip(1..)
            .map(|(name, id)| StationInfo {
                id,
                name: (*name).into(),
                short_name: String::new(),
                channel: "11D".into(),
                ensemble: String::new(),
                codec: Codec::DabPlus,
                bitrate: 88,
                genre: None,
                protection: String::new(),
                ensemble_id: 0,
                country: 0,
            })
            .collect();
        let id = |wanted| find(&stations, wanted).map(|s| s.id);
        assert_eq!(id("bayern 3"), Some(3));
        assert_eq!(id("bay"), Some(2));
        assert_eq!(id("fm"), Some(4));
        assert_eq!(id("1"), Some(1));
        assert_eq!(id("99"), None);
        assert_eq!(id("jazz"), None);
    }
}
