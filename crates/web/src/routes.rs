//! What the server answers.

use crate::Config;
use crate::guard::{Guard, check};
use crate::sound::Broadcast;
use axum::body::{Body, Bytes};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router, middleware};
use daboxide_core::{Command, Engine, Image, State as Radio, StationInfo};
use daboxide_i18n::{LANGUAGES, Translator};
use futures_util::stream::{self, Stream, StreamExt};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

/// Texts used by the page.
const TEXTS: &[&str] = &[
    "about-source",
    "automatic",
    "bitrate",
    "channel",
    "connecting",
    "favourite-add",
    "favourite-remove",
    "format",
    "frequency",
    "language",
    "mute",
    "nav-stations",
    "next-station",
    "no-signal",
    "no-station",
    "play",
    "previous-station",
    "problem-audio-output",
    "problem-audio-output-text",
    "problem-driver-missing",
    "problem-driver-missing-text",
    "problem-installation",
    "problem-installation-text",
    "problem-network-receiver",
    "problem-network-receiver-text",
    "problem-no-receiver",
    "problem-no-receiver-text",
    "problem-no-signal",
    "problem-no-signal-text",
    "problem-nothing-found",
    "problem-nothing-found-text",
    "problem-permission",
    "problem-permission-text",
    "problem-receiver-busy",
    "problem-receiver-busy-text",
    "recent-stations",
    "problem-receiver-lost",
    "problem-receiver-lost-text",
    "problem-unknown-tuner",
    "problem-unknown-tuner-text",
    "retry",
    "scan-again",
    "scan-cancel",
    "scan-channel",
    "scan-start",
    "search-empty",
    "search-stations",
    "signal-fair",
    "signal-good",
    "signal-none",
    "signal-poor",
    "station-artwork",
    "stop",
    "unmute",
    "volume",
    "web-disconnected",
    "web-password",
    "web-elsewhere",
    "web-on-computer",
    "web-sign-in",
    "web-wrong-password",
    "welcome-text",
    "welcome-title",
    "your-stations",
    "your-stations-empty",
];

type Weak = Arc<dyn Fn() -> Option<Engine> + Send + Sync>;

#[derive(Clone)]
struct App {
    engine: Weak,
    changes: watch::Receiver<()>,
    sound: Broadcast,
    guard: Arc<Guard>,
}

pub fn router(engine: &Engine, config: &Config) -> Router {
    let (sender, changes) = watch::channel(());
    engine.on_change(move || {
        sender.send_replace(());
    });
    let guard = Arc::new(Guard::new(&config.password, config.host.as_deref()));
    let app = App {
        engine: Arc::new(engine.downgrade()),
        changes,
        sound: Broadcast::new(),
        guard: guard.clone(),
    };
    let file = |kind: &'static str, data: &'static [u8]| {
        get(move || async move { ([(header::CONTENT_TYPE, kind)], data) })
    };
    Router::new()
        .route(
            "/",
            file(
                "text/html; charset=utf-8",
                include_bytes!("../page/index.html"),
            ),
        )
        .route(
            "/style.css",
            file("text/css", include_bytes!("../page/style.css")),
        )
        .route(
            "/app.js",
            file("text/javascript", include_bytes!("../page/app.js")),
        )
        .route(
            "/logo.svg",
            file(
                "image/svg+xml",
                include_bytes!("../../../packaging/icons/src/app.svg"),
            ),
        )
        .route(
            "/favicon.ico",
            file(
                "image/png",
                include_bytes!("../../../packaging/icons/favicon-32.png"),
            ),
        )
        .route(
            "/icon.png",
            file(
                "image/png",
                include_bytes!("../../../packaging/icons/web-192.png"),
            ),
        )
        .route(
            "/manifest.json",
            file(
                "application/manifest+json",
                include_bytes!("../page/manifest.json"),
            ),
        )
        .route("/api/texts", get(texts))
        .route("/api/sign-in", post(sign_in))
        .route("/api/events", get(events))
        .route("/api/command", post(command))
        .route("/api/image/{id}", get(image))
        .route("/api/logo/{station}/{id}", get(logo))
        .route("/api/listen.aac", get(listen))
        .layer(middleware::from_fn_with_state(guard, check))
        .with_state(app)
}

/// Lets handlers end with an error status by using `?`.
type Reply = Result<Response, StatusCode>;

impl App {
    fn engine(&self) -> Result<Engine, StatusCode> {
        (self.engine)().ok_or(StatusCode::SERVICE_UNAVAILABLE)
    }
}

#[derive(Deserialize)]
struct Wanted {
    language: Option<String>,
}

/// All texts in the visitor's language.
async fn texts(Query(wanted): Query<Wanted>, headers: HeaderMap) -> Json<Value> {
    let accepted = headers
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let codes = accepted
        .split(',')
        .map(|part| part.split(';').next().unwrap_or(part).trim());
    let language = daboxide_i18n::negotiate(wanted.language.as_deref().into_iter().chain(codes));
    let translator = Translator::new(Some(language.code));
    let texts: BTreeMap<_, _> = TEXTS
        .iter()
        .filter_map(|&k| Some((k, translator.raw(k)?)))
        .collect();
    let languages: Vec<_> = LANGUAGES.iter().map(|l| (l.code, l.name)).collect();
    Json(json!({
        "language": language.code, "rtl": language.rtl, "texts": texts, "languages": languages,
    }))
}

#[derive(Deserialize)]
struct SignIn {
    password: String,
}

async fn sign_in(State(app): State<App>, Json(body): Json<SignIn>) -> Response {
    match app.guard.sign_in(&body.password) {
        Some(cookie) => ([(header::SET_COOKIE, cookie)], Json(json!({}))).into_response(),
        None => {
            // Slows down guessing.
            tokio::time::sleep(Duration::from_secs(1)).await;
            StatusCode::FORBIDDEN.into_response()
        }
    }
}

fn state_json(state: &Radio) -> Value {
    let mut value = serde_json::to_value(state).unwrap_or_default();
    if let Value::Object(map) = &mut value {
        map.remove("stations");
        map.insert(
            "image".into(),
            json!(state.image.as_ref().map(|i| i.id.to_string())),
        );
    }
    value
}

fn stations_json(state: &Radio) -> Value {
    let describe = |s: &StationInfo| {
        let tile = s.tile();
        let [r, g, b] = tile.colour;
        json!({
            "id": s.id, "name": s.name, "channel": s.channel, "ensemble": s.ensemble,
            "format": s.codec.label(), "bitrate": s.bitrate, "frequency": s.frequency(),
            "initials": tile.initials, "colour": format!("#{r:02x}{g:02x}{b:02x}"),
            "logo": state.logos.get(&s.id).map(|i| i.id.to_string()),
        })
    };
    state.stations.iter().map(describe).collect()
}

/// Sends the state now and after each change. The station list only when it changed.
async fn events(State(app): State<App>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let mut changes = app.changes.clone();
    changes.mark_changed();
    let start = (app.engine, changes, None::<Arc<Radio>>);
    let events = stream::unfold(start, |(engine, mut changes, last)| async move {
        changes.changed().await.ok()?;
        let state = engine()?.state();
        let mut events = Vec::new();
        let same = last.is_some_and(|l| {
            Arc::ptr_eq(&l.stations, &state.stations) && Arc::ptr_eq(&l.logos, &state.logos)
        });
        if !same {
            events.push(
                Event::default()
                    .event("stations")
                    .data(stations_json(&state).to_string()),
            );
        }
        events.push(
            Event::default()
                .event("state")
                .data(state_json(&state).to_string()),
        );
        Some((
            stream::iter(events.into_iter().map(Ok)),
            (engine, changes, Some(state)),
        ))
    });
    Sse::new(events.flatten()).keep_alive(KeepAlive::default())
}

/// What the page may ask for. Settings are deliberately not included. The volume belongs
/// to each browser.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Request {
    Play(Option<u32>),
    /// This listener has had enough. The radio stops when it was the last one.
    Leave(String),
    Stop,
    Next,
    Previous,
    Favourite(u32, bool),
    Scan,
    CancelScan,
    Retry,
}

async fn command(State(app): State<App>, Json(request): Json<Request>) -> Reply {
    let command = match request {
        Request::Play(station) => Command::Play(station),
        Request::Leave(name) => {
            if !app.sound.leave(&name) {
                return Ok(Json(json!({})).into_response());
            }
            Command::Stop
        }
        Request::Stop => Command::Stop,
        Request::Next => Command::Next,
        Request::Previous => Command::Previous,
        Request::Favourite(id, on) => Command::Favourite(id, on),
        Request::Scan => Command::Scan,
        Request::CancelScan => Command::CancelScan,
        Request::Retry => Command::Retry,
    };
    app.engine()?.send_from_browser(command);
    Ok(Json(json!({})).into_response())
}

fn picture(image: Option<&Arc<Image>>, id: &str) -> Reply {
    let image = image
        .filter(|i| i.id.to_string() == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    // The address changes with the content.
    let headers = [
        (header::CONTENT_TYPE, image.mime),
        (header::CACHE_CONTROL, "private, max-age=604800, immutable"),
    ];
    Ok((headers, image.data.clone()).into_response())
}

async fn image(State(app): State<App>, Path(id): Path<String>) -> Reply {
    picture(app.engine()?.state().image.as_ref(), &id)
}

async fn logo(State(app): State<App>, Path((station, id)): Path<(u32, String)>) -> Reply {
    picture(app.engine()?.state().logos.get(&station), &id)
}

#[derive(Deserialize)]
struct Who {
    #[serde(default)]
    name: String,
}

async fn listen(State(app): State<App>, Query(who): Query<Who>) -> Reply {
    let (recent, listener) = app.sound.join(&app.engine()?, who.name);
    let live = stream::unfold(listener, |mut listener| async move {
        // A listener who is too slow loses the connection, and reconnects.
        let data = listener.sound.recv().await.ok()?;
        Some((data, listener))
    });
    let sound = stream::iter(recent)
        .chain(live)
        .map(Ok::<Bytes, Infallible>);
    let headers = [
        (header::CONTENT_TYPE, "audio/aac"),
        (header::CACHE_CONTROL, "no-store"),
    ];
    Ok((headers, Body::from_stream(sound)).into_response())
}
