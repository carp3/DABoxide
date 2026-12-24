//! Talks to a running server like a browser does.

use daboxide_core::{Command, Engine, Options, Paths, WebPreferences, WebStatus};
use daboxide_testgen::Multiplex;
use daboxide_web::{Config, Server, follow};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

struct Setup {
    dir: PathBuf,
    engine: Engine,
}

impl Setup {
    fn new(name: &str) -> Self {
        Self::with_sound(name, false)
    }

    fn with_sound(name: &str, sound: bool) -> Self {
        let dir = std::env::temp_dir().join(format!("daboxide-web-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let engine = Engine::start(Options {
            paths: Paths {
                data: dir.join("data"),
                helper: dir.join("missing"),
            },
            sound,
            files: Some(dir.clone()),
            fast: true,
        });
        Self { dir, engine }
    }

    fn server(&self, password: &str) -> (Server, u16) {
        let config = Config {
            address: ([127, 0, 0, 1], 0).into(),
            password: password.into(),
            host: None,
        };
        let server = Server::start(&self.engine, &config).unwrap();
        let port = server.url().rsplit(':').next().unwrap().parse().unwrap();
        (server, port)
    }
}

impl Drop for Setup {
    fn drop(&mut self) {
        self.engine.shutdown();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn open(port: u16, request: &str, headers: &str, body: &str) -> TcpStream {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .unwrap();
    let host = if headers.contains("Host:") {
        ""
    } else {
        "Host: localhost\r\n"
    };
    let text = format!(
        "{request} HTTP/1.1\r\n{host}{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(text.as_bytes()).unwrap();
    stream
}

/// Returns the status code and the whole reply.
fn ask(port: u16, request: &str, headers: &str, body: &str) -> (u16, String) {
    let mut reply = Vec::new();
    let _ = open(port, request, headers, body).read_to_end(&mut reply);
    let reply = String::from_utf8_lossy(&reply).into_owned();
    (reply[9..12].parse().unwrap(), reply)
}

const JSON: &str = "Content-Type: application/json\r\n";

fn wait(what: &str, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "waiting for {what}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn controls_and_plays_the_radio() {
    let setup = Setup::new("play");
    std::fs::write(setup.dir.join("7B.iq"), Multiplex::demo().samples(6.0)).unwrap();
    let (_server, port) = setup.server("");
    assert!(
        ask(port, "GET /", "", "")
            .1
            .contains("<title>DABoxide</title>")
    );
    let texts = ask(
        port,
        "GET /api/texts",
        "Accept-Language: de-AT,en;q=0.5\r\n",
        "",
    )
    .1;
    assert!(texts.contains("\"play\":\"Wiedergabe\""));

    assert_eq!(ask(port, "POST /api/command", JSON, "\"scan\"").0, 200);
    wait("stations", || setup.engine.state().stations.len() == 3);
    assert_eq!(
        ask(port, "POST /api/command", JSON, r#"{"play":4097}"#).0,
        200
    );
    wait("logos", || setup.engine.state().logos.contains_key(&0x1001));
    let logo = setup.engine.state().logos[&0x1001].id;
    let reply = ask(port, &format!("GET /api/logo/4097/{logo}"), "", "").1;
    assert!(reply.contains("image/png") && reply.contains("PNG"));

    // The event stream starts with the stations and the state.
    let mut events = open(port, "GET /api/events", "", "");
    let mut text = String::new();
    let mut part = [0; 4096];
    wait("events", || {
        let n = events.read(&mut part).unwrap();
        text.push_str(&String::from_utf8_lossy(&part[..n]));
        text.contains("event: state") && text.contains("Radio Oxide") && text.contains("\"phase\"")
    });

    // The sound is a stream of AAC packets.
    let mut sound = open(port, "GET /api/listen.aac", "", "");
    let mut data = Vec::new();
    wait("sound", || {
        let n = sound.read(&mut part).unwrap();
        data.extend_from_slice(&part[..n]);
        data.len() > 20_000
    });
    let packets = data.windows(2).filter(|w| w == &[0xFF, 0xF1]).count();
    assert!(packets > 10, "{packets}");
}

#[test]
fn refuses_strangers() {
    let setup = Setup::new("guard");
    let (_server, port) = setup.server("open sesame");
    let play = |headers: &str| ask(port, "POST /api/command", headers, "\"stop\"").0;
    assert_eq!(ask(port, "GET /", "", "").0, 200);
    assert_eq!(play(JSON), 401);
    assert_eq!(ask(port, "GET /api/listen.aac", "", "").0, 401);
    assert_eq!(
        ask(port, "POST /api/sign-in", JSON, r#"{"password":"x"}"#).0,
        403
    );
    let (status, reply) = ask(
        port,
        "POST /api/sign-in",
        JSON,
        r#"{"password":"open sesame"}"#,
    );
    assert_eq!(status, 200);
    let cookie = reply
        .split("daboxide=")
        .nth(1)
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let signed_in = format!("{JSON}Cookie: daboxide={cookie}\r\n");
    assert_eq!(play(&signed_in), 200);
    assert_eq!(
        play(&format!("{signed_in}Origin: http://localhost\r\n")),
        200
    );
    // Other websites, even with the cookie.
    assert_eq!(
        play(&format!("{signed_in}Origin: https://evil.example\r\n")),
        403
    );
    assert_eq!(
        play(&format!("{signed_in}Sec-Fetch-Site: cross-site\r\n")),
        403
    );
    assert_eq!(play(&format!("{signed_in}Host: evil.example\r\n")), 421);
    // A form cannot send JSON.
    let form = signed_in.replace("application/json", "text/plain");
    assert_eq!(play(&form), 415);
}

#[test]
fn follows_the_settings() {
    let setup = Setup::new("follow");
    follow(&setup.engine);
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let busy = taken.local_addr().unwrap().port();
    let set = |web: WebPreferences| {
        let mut preferences = setup.engine.state().preferences.clone();
        preferences.web = web;
        setup.engine.send(Command::Preferences(preferences));
    };
    let on = WebPreferences {
        enabled: true,
        port: busy,
        ..WebPreferences::default()
    };
    set(on.clone());
    wait("the port to be busy", || {
        setup.engine.state().web == WebStatus::PortBusy(busy)
    });
    drop(taken);
    set(WebPreferences {
        password: "changed".into(),
        ..on.clone()
    });
    wait("the server", || {
        matches!(setup.engine.state().web, WebStatus::Running(_))
    });
    assert_eq!(ask(busy, "GET /", "", "").0, 200);
    set(WebPreferences {
        enabled: false,
        ..on
    });
    wait("the server to stop", || {
        setup.engine.state().web == WebStatus::Off
    });
    assert!(TcpStream::connect(("127.0.0.1", busy)).is_err());
}

/// The radio must never be heard in two places at once.
#[test]
fn plays_in_one_place_only() {
    let setup = Setup::with_sound("place", true);
    // The computer that runs this test shall stay quiet.
    setup.engine.send(Command::Volume(0));
    std::fs::write(setup.dir.join("7B.iq"), Multiplex::demo().samples(4.0)).unwrap();
    let (_server, port) = setup.server("");
    setup.engine.send(Command::Scan);
    let state = || setup.engine.state();
    wait("stations", || state().stations.len() == 3);
    let listen = |name: &str| {
        let mut stream = open(port, &format!("GET /api/listen.aac?name={name}"), "", "");
        let mut data = vec![0; 12_000];
        stream.read_exact(&mut data).unwrap();
        stream
    };
    let ask = |body: &str| assert_eq!(ask(port, "POST /api/command", JSON, body).0, 200);

    setup.engine.send(Command::Play(Some(0x1001)));
    wait("the speakers", || state().is_here());

    // A browser takes the sound away from the speakers.
    ask(r#"{"play":4097}"#);
    wait("the browser", || state().in_browser && state().is_on());
    let mut first = listen("first");
    assert!(!state().is_here());

    // Play in the app brings it back, and ends the connection to the browser.
    setup.engine.send(Command::Toggle);
    wait("the speakers again", || state().is_here());
    let mut rest = Vec::new();
    first.read_to_end(&mut rest).unwrap();

    // Browsers may listen together. The radio stops with the last one.
    ask(r#"{"play":4097}"#);
    wait("the browser again", || state().in_browser);
    let (first, second) = (listen("first"), listen("second"));
    ask(r#"{"leave":"first"}"#);
    drop(first);
    assert!(state().is_on());
    drop(second);
    wait("the radio to stop by itself", || !state().is_on());
    assert!(!state().in_browser);
}
