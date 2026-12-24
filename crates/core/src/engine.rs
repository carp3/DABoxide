//! The radio itself: reacts to commands and samples, and publishes the state.

use crate::audio;
use crate::gain::{self, Search, Step};
use crate::leveller::Leveller;
use crate::output::{Output, RATE};
use crate::paths::Paths;
use crate::pictures::{PictureSource, Pictures};
use crate::scan::{self, Scan};
use crate::source::{Backlog, Device, Source, SourceEvent, Watcher};
use crate::state::{
    Image, Phase, Preferences, Problem, Quality, ReceiverChoice, ScanProgress, State, WebStatus,
};
use crate::store::{Saved, Store};
use daboxide_dab::{AudioFrame, Decoder, Event, ImageKind, channels};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{
    Receiver, RecvTimeoutError, Sender, SyncSender, TrySendError, channel, sync_channel,
};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Audio frames used to judge reception, about ten seconds.
const HISTORY: usize = 250;
/// How long the receiver stays on after stopping, so that starting again is quick.
const LINGER: Duration = Duration::from_secs(8);
/// How long the radio goes on for browsers after the last one stopped listening. Phones
/// may need a moment to come back after changing networks.
const DESERTED: Duration = Duration::from_secs(10);
/// Without intact audio for this long, playback counts as having no signal.
const PATIENCE: Duration = Duration::from_secs(4);
/// Reception this many dB below the best seen makes a new gain search worthwhile.
const FADED: f32 = 4.0;

/// How many stations count as recent.
const RECENT: usize = 5;
/// How long to wait before looking up a station again that was not found online.
const LOOKUP_AGAIN: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// Something an interface wants done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Plays a station, or the last one again.
    Play(Option<u32>),
    Stop,
    /// Plays or stops.
    Toggle,
    Next,
    Previous,
    Favourite(u32, bool),
    /// 0 to 100.
    Volume(u8),
    Mute(bool),
    Scan,
    CancelScan,
    Preferences(Preferences),
    /// Reported by the web server.
    WebStatus(WebStatus),
    /// Tries again after a problem.
    Retry,
    /// Sets or removes the listener's own picture for a station.
    Picture(u32, Option<Image>),
    /// The result of looking up a station's logo online.
    OnlineLogo(u32, Option<Image>),
}

/// Where a command comes from. The radio plays in one place only: the computer's
/// speakers or web browsers, depending on where someone last asked for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    Computer,
    Browser,
}

/// How to run the engine.
#[derive(Debug, Clone)]
pub struct Options {
    pub paths: Paths,
    /// Play sound on this computer. Off for a pure web server.
    pub sound: bool,
    /// Take samples from files instead of a receiver, for development and tests. Set by
    /// `DABOXIDE_SOURCE`.
    pub files: Option<PathBuf>,
    /// Read files faster than real time.
    pub fast: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            paths: Paths::find(),
            sound: true,
            files: std::env::var_os("DABOXIDE_SOURCE").map(PathBuf::from),
            fast: false,
        }
    }
}

enum Message {
    Command(Command, Origin),
    Source(u64, SourceEvent),
    Devices(Vec<Device>),
    Quit,
}

type Listener = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct Shared {
    state: Mutex<Arc<State>>,
    listeners: Mutex<Vec<Listener>>,
    taps: Mutex<Vec<SyncSender<Arc<[f32]>>>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Handle to the running radio. Clones refer to the same radio, which stops and saves
/// its settings when [`Engine::shutdown`] is called or the last handle is dropped.
#[derive(Clone)]
pub struct Engine {
    inner: Arc<Inner>,
}

struct Inner {
    sender: Sender<Message>,
    shared: Arc<Shared>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Engine {
    /// Starts the radio on its own thread. It does not play until told to.
    #[must_use]
    pub fn start(options: Options) -> Self {
        let (sender, receiver) = channel();
        let shared = Arc::new(Shared::default());
        let mut radio = Radio::new(options, sender.clone(), shared.clone());
        radio.publish();
        let thread = std::thread::Builder::new()
            .name("radio".into())
            .spawn(move || radio.run(&receiver))
            .ok();
        Self {
            inner: Arc::new(Inner {
                sender,
                shared,
                thread: Mutex::new(thread),
            }),
        }
    }

    pub fn send(&self, command: Command) {
        let message = Message::Command(command, Origin::Computer);
        let _ = self.inner.sender.send(message);
    }

    /// Like [`Engine::send`], but whatever this plays is heard in web browsers, and no
    /// longer from the computer's speakers.
    pub fn send_from_browser(&self, command: Command) {
        let message = Message::Command(command, Origin::Browser);
        let _ = self.inner.sender.send(message);
    }

    /// The current state. Cheap, so call it whenever something needs drawing.
    #[must_use]
    pub fn state(&self) -> Arc<State> {
        lock(&self.inner.shared.state).clone()
    }

    /// Calls `listener` now, and from the radio's thread after every change.
    pub fn on_change(&self, listener: impl Fn() + Send + Sync + 'static) {
        let listener: Listener = Arc::new(listener);
        lock(&self.inner.shared.listeners).push(listener.clone());
        // Something may have changed since the caller last looked.
        listener();
    }

    /// Receives the sound as interleaved stereo at 48 kHz, regardless of volume, while it
    /// is meant for browsers. The connection ends when the computer's speakers take over.
    /// Empty blocks mean nothing. A listener that falls behind misses some of the sound.
    #[must_use]
    pub fn listen(&self) -> Receiver<Arc<[f32]>> {
        let (sender, receiver) = sync_channel(64);
        lock(&self.inner.shared.taps).push(sender);
        receiver
    }

    /// A handle that does not keep the radio running.
    pub fn downgrade(&self) -> impl Fn() -> Option<Engine> + Send + Sync + 'static {
        let weak: Weak<Inner> = Arc::downgrade(&self.inner);
        move || {
            Some(Engine {
                inner: weak.upgrade()?,
            })
        }
    }

    /// Releases the receiver and saves the settings before returning.
    pub fn shutdown(&self) {
        self.inner.stop();
    }
}

impl Inner {
    fn stop(&self) {
        let _ = self.sender.send(Message::Quit);
        if let Some(thread) = lock(&self.thread).take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        self.stop();
    }
}

struct Radio {
    options: Options,
    sender: Sender<Message>,
    shared: Arc<Shared>,
    state: State,
    store: Store,
    saved: Saved,
    unsaved: Option<Instant>,
    pictures: Pictures,

    source: Option<Source>,
    /// Tells events of the current source from those of an earlier one.
    generation: u64,
    /// A network receiver was asked, but has not answered yet.
    awaited: bool,
    backlog: Backlog,
    watcher: Option<Watcher>,
    gains: Vec<i32>,
    channel: Option<&'static str>,
    /// Samples of the wanted channel are arriving.
    tuned: bool,
    idle: Option<Instant>,

    decoder: Decoder,
    audio: audio::Decoder,
    leveller: Leveller,
    output: Output,
    scan: Option<Scan>,
    search: Option<Search>,
    /// The gain was chosen for this channel by a search.
    searched: bool,
    best_snr: f32,
    faded: u32,
    snr: f32,
    history: VecDeque<bool>,
    heard: Instant,
    /// Since when nobody has been listening in a browser.
    deserted: Option<Instant>,
    changed: bool,
    published: Instant,
}

impl Radio {
    fn new(options: Options, sender: Sender<Message>, shared: Arc<Shared>) -> Self {
        let (store, saved) = Store::open(&options.paths.data);
        let state = State {
            station: saved.station,
            stations: Arc::new(saved.stations.clone()),
            favourites: Arc::new(saved.favourites.clone()),
            recent: Arc::new(saved.recent.clone()),
            volume: saved.volume,
            muted: saved.muted,
            in_browser: !options.sound,
            preferences: saved.preferences.clone(),
            ..State::default()
        };
        let pictures = Pictures::load(&options.paths.data);
        let output = Output::new(options.sound);
        output.set_volume(state.volume, state.muted);
        let mut radio = Self {
            options,
            sender,
            shared,
            state,
            store,
            saved,
            unsaved: None,
            pictures,
            source: None,
            generation: 0,
            awaited: false,
            backlog: Backlog::default(),
            watcher: None,
            gains: Vec::new(),
            channel: None,
            tuned: false,
            idle: None,
            decoder: Decoder::new(),
            audio: audio::Decoder::default(),
            leveller: Leveller::default(),
            output,
            scan: None,
            search: None,
            searched: false,
            best_snr: 0.0,
            faded: 0,
            snr: 0.0,
            history: VecDeque::new(),
            heard: Instant::now(),
            deserted: None,
            changed: true,
            published: Instant::now(),
        };
        radio.show_pictures();
        radio
    }

    fn run(&mut self, messages: &Receiver<Message>) {
        self.watch();
        loop {
            match messages.recv_timeout(Duration::from_millis(200)) {
                Ok(Message::Command(command, origin)) => self.command(command, origin),
                Ok(Message::Source(generation, event)) => {
                    if let SourceEvent::Samples(_) = event {
                        self.backlog_done(generation);
                    }
                    if generation == self.generation {
                        self.source_event(event);
                    }
                }
                Ok(Message::Devices(devices)) => self.devices(devices),
                Ok(Message::Quit) | Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.tick();
        }
        self.close_source();
        self.watcher = None;
        self.output.close();
        self.save();
    }

    fn backlog_done(&self, generation: u64) {
        if generation == self.generation {
            self.backlog.done();
        }
    }

    fn tick(&mut self) {
        if self.idle.is_some_and(|t| t.elapsed() > LINGER) {
            self.idle = None;
            self.close_source();
            self.output.close();
            self.watch();
        }
        if self.state.is_on() && self.state.in_browser {
            self.look_for_listeners();
        }
        if self.state.is_on() {
            let working = self.state.in_browser || self.output.keep_open();
            if !working && self.state.problem.is_none() {
                self.problem(Some(Problem::AudioOutput));
            } else if working && self.state.problem == Some(Problem::AudioOutput) {
                self.problem(None);
            }
            self.update_phase();
        }
        if self
            .unsaved
            .is_some_and(|t| t.elapsed() > Duration::from_millis(500))
        {
            self.save();
        }
        // Several changes at once are published together.
        if self.changed && self.published.elapsed() > Duration::from_millis(30) {
            self.publish();
        }
    }

    fn publish(&mut self) {
        self.changed = false;
        self.published = Instant::now();
        *lock(&self.shared.state) = Arc::new(self.state.clone());
        for listener in lock(&self.shared.listeners).iter() {
            listener();
        }
    }

    fn save(&mut self) {
        self.unsaved = None;
        self.saved.preferences = self.state.preferences.clone();
        self.saved.stations = self.state.stations.to_vec();
        self.saved.favourites = self.state.favourites.to_vec();
        self.saved.recent = self.state.recent.to_vec();
        self.saved.station = self.state.station;
        self.saved.volume = self.state.volume;
        self.saved.muted = self.state.muted;
        // Nothing useful can be done if the disk is full. The radio goes on.
        let _ = self.store.save(&self.saved);
    }

    fn touch(&mut self) {
        self.changed = true;
        self.unsaved.get_or_insert_with(Instant::now);
    }

    fn problem(&mut self, problem: Option<Problem>) {
        if self.state.problem != problem {
            self.state.problem = problem;
            self.changed = true;
        }
    }

    /// Stops the radio some time after the last browser went away.
    fn look_for_listeners(&mut self) {
        let mut taps = lock(&self.shared.taps);
        if self.heard.elapsed() > Duration::from_secs(1) {
            // Without sound, this is how to notice that a listener has left.
            let nothing: Arc<[f32]> = Arc::new([]);
            taps.retain(|tap| !gone(tap, &nothing));
        }
        let empty = taps.is_empty();
        drop(taps);
        if !empty {
            self.deserted = None;
        } else if self.deserted.get_or_insert_with(Instant::now).elapsed() > DESERTED {
            self.stop();
        }
    }

    /// Moves the sound to where the listener is.
    fn move_sound(&mut self, origin: Origin) {
        let in_browser = origin == Origin::Browser || !self.options.sound;
        if self.state.in_browser == in_browser {
            return;
        }
        self.state.in_browser = in_browser;
        self.deserted = None;
        self.changed = true;
        if in_browser {
            self.output.close();
            if self.state.problem == Some(Problem::AudioOutput) {
                self.problem(None);
            }
        } else {
            // This ends the connections of all browsers.
            lock(&self.shared.taps).clear();
        }
    }

    fn command(&mut self, command: Command, origin: Origin) {
        // A browser's sound does not count as playing on this computer, and vice versa.
        let elsewhere = match origin {
            Origin::Computer => self.state.in_browser && self.options.sound,
            Origin::Browser => !self.state.in_browser,
        };
        if matches!(
            command,
            Command::Play(_) | Command::Toggle | Command::Next | Command::Previous
        ) {
            self.move_sound(origin);
        }
        match command {
            Command::Play(station) => self.play(station.or(self.state.station)),
            Command::Stop => self.stop(),
            Command::Toggle if self.state.is_on() && !elsewhere => self.stop(),
            Command::Toggle => self.play(self.state.station),
            Command::Next => self.step(1),
            Command::Previous => self.step(-1),
            Command::Favourite(id, on) => {
                let mut list = self.state.favourites.to_vec();
                list.retain(|&f| f != id);
                if on {
                    list.push(id);
                }
                self.state.favourites = Arc::new(list);
                self.touch();
            }
            Command::Volume(v) => {
                self.state.volume = v.min(100);
                self.state.muted = false;
                self.output.set_volume(self.state.volume, false);
                self.touch();
            }
            Command::Mute(muted) => {
                self.state.muted = muted;
                self.output.set_volume(self.state.volume, muted);
                self.touch();
            }
            Command::Scan => self.start_scan(),
            Command::CancelScan => {
                if self.scan.take().is_some() {
                    self.state.scan = None;
                    self.state.phase = Phase::Stopped;
                    self.idle = Some(Instant::now());
                    self.changed = true;
                }
            }
            Command::Preferences(preferences) => {
                let receiver = preferences.receiver != self.state.preferences.receiver;
                if preferences.online_logos && !self.state.preferences.online_logos {
                    self.saved.lookups.clear();
                }
                self.state.preferences = preferences;
                self.want_logos();
                self.touch();
                if receiver {
                    let on = self.state.is_on();
                    self.stop();
                    self.close_source();
                    self.watch();
                    if on {
                        self.play(self.state.station);
                    }
                }
            }
            Command::Picture(id, image) => {
                self.pictures.set(id, PictureSource::Own, image);
                self.show_pictures();
            }
            Command::OnlineLogo(id, image) => {
                if image.is_none() {
                    self.saved.lookups.insert(id, now());
                } else {
                    self.pictures.set(id, PictureSource::Online, image);
                }
                self.touch();
                self.show_pictures();
            }
            Command::WebStatus(status) => {
                self.state.web = status;
                self.changed = true;
            }
            Command::Retry => {
                self.problem(None);
                if self.state.is_on() {
                    self.close_source();
                    self.play(self.state.station);
                }
            }
        }
    }

    /// Moves through the favourites, or through all stations when the current one is
    /// not a favourite.
    fn step(&mut self, by: isize) {
        let short: Vec<u32> = self.state.shortlist().iter().map(|s| s.id).collect();
        let current = self.state.station;
        let list = if current.is_none_or(|id| short.contains(&id)) {
            short
        } else {
            self.state.stations.iter().map(|s| s.id).collect()
        };
        if list.is_empty() {
            return;
        }
        let next = match list.iter().position(|&id| Some(id) == current) {
            Some(at) => (at as isize + by).rem_euclid(list.len() as isize) as usize,
            None => 0,
        };
        self.play(Some(list[next]));
    }

    fn play(&mut self, station: Option<u32>) {
        let Some(info) = station.and_then(|id| self.state.find(id)).cloned() else {
            return;
        };
        // Already playing: at most, the sound moves to another place.
        if self.state.station == Some(info.id)
            && matches!(self.state.phase, Phase::Playing | Phase::Connecting)
            && self.state.problem.is_none()
        {
            return;
        }
        self.scan = None;
        self.state.scan = None;
        self.idle = None;
        self.deserted = None;
        self.problem(None);
        self.state.station = Some(info.id);
        self.state.phase = Phase::Connecting;
        self.clear_programme();
        // Until the station sends its next one.
        self.state.image = self.pictures.slide(info.id).map(Arc::new);
        self.output.clear();
        self.audio = audio::Decoder::default();
        self.leveller = Leveller::default();
        self.history.clear();
        self.heard = Instant::now();
        self.touch();
        let Some(channel) = channels::by_name(&info.channel) else {
            return;
        };
        if self.source.is_none() || self.channel != Some(channel.name) {
            self.tune(channel);
        }
        self.decoder.select(Some(info.id));
    }

    fn stop(&mut self) {
        if self.scan.take().is_some() || self.state.is_on() {
            self.idle = Some(Instant::now());
        }
        self.state.scan = None;
        self.state.phase = Phase::Stopped;
        self.problem(None);
        self.state.signal = Default::default();
        self.state.in_browser = !self.options.sound;
        self.deserted = None;
        self.clear_programme();
        self.decoder.select(None);
        self.output.clear();
        self.changed = true;
    }

    fn clear_programme(&mut self) {
        self.state.text.clear();
        self.state.title = None;
        self.state.artist = None;
        self.state.image = None;
    }

    fn start_scan(&mut self) {
        self.stop();
        self.idle = None;
        self.state.phase = Phase::Scanning;
        self.scan = Some(Scan::new());
        self.scan_channel();
    }

    /// Goes to the next channel of the scan, or ends it.
    fn scan_channel(&mut self) {
        let Some(scan) = &self.scan else { return };
        let (done, total, found) = scan.progress();
        if let Some(channel) = scan.channel() {
            self.state.scan = Some(ScanProgress {
                channel: channel.name.into(),
                done,
                total,
                found,
            });
            self.changed = true;
            self.tune(channel);
            return;
        }
        let Some(scan) = self.scan.take() else { return };
        let mut stations = scan.into_stations();
        self.state.scan = None;
        self.state.phase = Phase::Stopped;
        self.idle = Some(Instant::now());
        if stations.is_empty() {
            self.problem(Some(Problem::NothingFound));
            return;
        }
        // Favourites stay, even if they could not be received this time.
        for known in self.state.stations.iter() {
            let kept = self.state.is_favourite(known.id) || self.state.station == Some(known.id);
            if kept && stations.iter().all(|s| s.id != known.id) {
                stations.push(known.clone());
            }
        }
        scan::sort(&mut stations);
        if self.state.station.is_none() {
            self.state.station = stations.first().map(|s| s.id);
        }
        self.state.stations = Arc::new(stations);
        self.want_logos();
        self.touch();
    }

    /// Publishes the best pictures after a change.
    fn show_pictures(&mut self) {
        self.state.logos = Arc::new(self.pictures.best());
        self.state.logo_sources = Arc::new(self.pictures.sources());
        self.want_logos();
        self.changed = true;
    }

    /// Lists the stations to look up online, if the listener allows that.
    fn want_logos(&mut self) {
        let recently = now().saturating_sub(LOOKUP_AGAIN.as_secs());
        let wanted = |s: &&crate::StationInfo| {
            s.country != 0
                && s.ensemble_id != 0
                && !self.state.logo_sources.contains_key(&s.id)
                && self.saved.lookups.get(&s.id).is_none_or(|&t| t < recently)
        };
        let wanted: Vec<u32> = if self.state.preferences.online_logos {
            let stations = self.state.stations.iter();
            stations.filter(wanted).map(|s| s.id).collect()
        } else {
            Vec::new()
        };
        if *self.state.logos_wanted != wanted {
            self.state.logos_wanted = Arc::new(wanted);
            self.changed = true;
        }
    }

    fn tune(&mut self, channel: channels::Channel) {
        self.channel = Some(channel.name);
        self.tuned = false;
        self.search = None;
        self.searched = false;
        self.best_snr = 0.0;
        self.faded = 0;
        self.snr = 0.0;
        self.decoder.reset();
        self.state.signal = Default::default();
        if self.source.is_none() && !self.open_source() {
            return;
        }
        let gain = self.saved.gains.get(channel.name).copied();
        self.searched = gain.is_some();
        let gain = gain.or_else(|| gain::starting_point(&self.gains));
        if let Some(source) = &mut self.source {
            if let Some(gain) = gain {
                source.set_gain(gain);
                self.state.signal.gain = Some(gain);
            }
            source.tune(channel.hz);
        }
    }

    fn open_source(&mut self) -> bool {
        self.watcher = None;
        self.generation += 1;
        self.backlog = Backlog::default();
        let generation = self.generation;
        let sender = self.sender.clone();
        let emit = Arc::new(move |event| sender.send(Message::Source(generation, event)).is_ok());
        let backlog = self.backlog.clone();
        let opened = if let Some(path) = &self.options.files {
            Source::files(path.clone(), self.options.fast, backlog, emit)
                .map_err(|_| Problem::NoReceiver)
        } else {
            let helper = &self.options.paths.helper;
            match &self.state.preferences.receiver {
                ReceiverChoice::Automatic => Source::usb(helper, None, backlog, emit),
                ReceiverChoice::Usb(serial) => Source::usb(helper, Some(serial), backlog, emit),
                ReceiverChoice::Network(address) => Source::network(address, backlog, emit),
            }
            .map_err(|_| match self.state.preferences.receiver {
                ReceiverChoice::Network(_) => Problem::NetworkReceiver,
                _ => Problem::Installation,
            })
        };
        match opened {
            Ok(source) => {
                self.source = Some(source);
                self.awaited = self.options.files.is_none()
                    && matches!(self.state.preferences.receiver, ReceiverChoice::Network(_));
                true
            }
            Err(problem) => {
                self.failed(problem);
                false
            }
        }
    }

    fn close_source(&mut self) {
        self.source = None;
        self.awaited = false;
        self.generation += 1;
        self.channel = None;
        self.tuned = false;
        self.search = None;
    }

    /// Looks out for sticks while none is in use.
    fn watch(&mut self) {
        if self.source.is_some() || self.watcher.is_some() {
            return;
        }
        if self.options.files.is_some() {
            self.devices(vec![("test".into(), "Test signal".into())]);
            return;
        }
        let sender = self.sender.clone();
        self.watcher = Watcher::start(&self.options.paths.helper, move |devices| {
            let _ = sender.send(Message::Devices(devices));
        })
        .ok();
        if self.watcher.is_none() {
            self.problem(Some(Problem::Installation));
        }
    }

    fn devices(&mut self, devices: Vec<Device>) {
        let receiver = &mut self.state.receiver;
        let chosen = match &self.state.preferences.receiver {
            ReceiverChoice::Usb(serial) => devices.iter().find(|d| d.0 == *serial),
            _ => devices.first(),
        };
        let network = matches!(self.state.preferences.receiver, ReceiverChoice::Network(_));
        // A stick without a driver is there, but only shows its details once it has one.
        let usable = self.state.problem == Some(Problem::DriverMissing)
            && chosen.is_some()
            && receiver.available != devices;
        let appeared = usable || (chosen.is_some() && !receiver.connected);
        receiver.connected = chosen.is_some() || network;
        if let Some((_, name)) = chosen {
            receiver.name.clone_from(name);
        }
        receiver.available = devices;
        self.changed = true;
        if appeared && self.source.is_none() {
            // Carry on where a missing stick stopped us.
            let waiting = matches!(
                self.state.problem,
                Some(Problem::NoReceiver | Problem::ReceiverLost | Problem::DriverMissing)
            );
            if waiting && self.state.is_on() {
                self.play(self.state.station);
            } else if waiting {
                self.problem(None);
            }
        }
    }

    /// The receiver stopped working.
    fn failed(&mut self, problem: Problem) {
        self.close_source();
        self.output.clear();
        if self.scan.take().is_some() {
            self.state.scan = None;
            self.state.phase = Phase::Stopped;
        } else if self.state.is_on() {
            self.state.phase = Phase::NoSignal;
        }
        self.state.signal = Default::default();
        // With these, the stick is still there. Its presence must not hide the problem.
        self.state.receiver.connected = matches!(
            problem,
            Problem::ReceiverBusy
                | Problem::DriverMissing
                | Problem::Permission
                | Problem::UnknownTuner
        );
        self.problem(Some(problem));
        self.watch();
    }

    fn source_event(&mut self, event: SourceEvent) {
        match event {
            SourceEvent::Ready { tuner, name, gains } => {
                self.state.receiver.connected = true;
                self.state.receiver.tuner = tuner;
                self.state.receiver.name = name;
                self.gains = gains;
                self.changed = true;
                if std::mem::take(&mut self.awaited) {
                    self.heard = Instant::now();
                }
                if self.state.signal.gain.is_none()
                    && let Some(gain) = gain::starting_point(&self.gains)
                    && let Some(source) = &mut self.source
                {
                    source.set_gain(gain);
                }
            }
            SourceEvent::Tuned(hz) => {
                let wanted = self.channel.and_then(channels::by_name);
                self.tuned = wanted.is_some_and(|c| c.hz == hz);
                self.decoder.reset();
                if let Some(scan) = self.scan.as_mut().filter(|_| self.tuned) {
                    scan.tuned();
                }
            }
            SourceEvent::Gain(gain) => {
                self.state.signal.gain = Some(gain);
                if let Some(search) = &mut self.search {
                    search.applied(gain);
                }
            }
            SourceEvent::Failed(problem) => self.failed(problem),
            SourceEvent::Samples(samples) => {
                if !self.tuned {
                    return;
                }
                for event in self.decoder.push(&samples) {
                    self.decoded(event);
                    if !self.tuned {
                        return;
                    }
                }
            }
        }
    }

    fn decoded(&mut self, event: Event) {
        match event {
            Event::Signal(signal) => self.signal(&signal),
            Event::Ensemble(ensemble) => {
                if let Some(scan) = &mut self.scan {
                    scan.news();
                } else if let Some(channel) = self.channel {
                    self.refresh(&scan::stations(&ensemble, channel));
                }
            }
            Event::Audio(frame) => self.sound(&frame),
            Event::Label(label) => {
                self.state.text = label.text;
                self.state.title = label.title;
                self.state.artist = label.artist;
                self.changed = true;
            }
            Event::Image { kind, image } => {
                let slide = Image::new(mime(kind), image.data);
                if let Some(station) = self.state.station {
                    self.pictures.set_slide(station, &slide);
                }
                self.state.image = Some(Arc::new(slide));
                self.changed = true;
            }
            Event::Logo {
                service,
                kind,
                data,
                ..
            } => {
                let image = Image::new(mime(kind), data);
                let known = self.pictures.get(service, PictureSource::Logo);
                // Several sizes may be sent: keep the largest.
                if known.is_none_or(|k| k.id != image.id && k.data.len() <= image.data.len()) {
                    self.pictures.set(service, PictureSource::Logo, Some(image));
                    self.show_pictures();
                }
            }
        }
    }

    /// Takes over changes that a multiplex announces, such as a new station name.
    fn refresh(&mut self, current: &[crate::StationInfo]) {
        let changed = current.iter().any(|s| {
            self.state
                .stations
                .iter()
                .any(|k| k.id == s.id && k.channel == s.channel && k != s)
        });
        if !changed {
            return;
        }
        let stations = Arc::make_mut(&mut self.state.stations);
        for new in current {
            if let Some(known) = stations
                .iter_mut()
                .find(|k| k.id == new.id && k.channel == new.channel)
            {
                // Details arrive bit by bit, so do not forget what is not yet known.
                let genre = new.genre.or(known.genre);
                *known = crate::StationInfo {
                    genre,
                    ensemble_id: new.ensemble_id.max(known.ensemble_id),
                    country: new.country.max(known.country),
                    ..new.clone()
                };
            }
        }
        scan::sort(stations);
        self.want_logos();
        self.touch();
    }

    fn signal(&mut self, signal: &daboxide_dab::Signal) {
        let snr = signal.locked.then_some(signal.snr);
        self.snr = match snr {
            Some(new) if self.snr == 0.0 => new,
            Some(new) => self.snr + (new - self.snr) * 0.15,
            None => 0.0,
        };
        self.search_gain(snr);
        if !self.state.is_on() && self.scan.is_none() {
            return;
        }

        let shown = &mut self.state.signal;
        shown.snr = self.snr;
        shown.offset = signal.offset;
        shown.level = signal.level;
        let total = self.history.len().max(1) as f32;
        let good = self.history.iter().filter(|&&g| g).count() as f32;
        shown.intact = if self.history.is_empty() {
            signal.intact
        } else {
            good / total
        };
        shown.quality = match (snr, shown.intact) {
            (None, _) => Quality::None,
            (_, i) if i >= 0.995 && self.snr >= 8.5 => Quality::Good,
            (_, i) if i >= 0.95 && self.snr >= 6.0 => Quality::Fair,
            _ => Quality::Poor,
        };
        // 4 dB is hopeless, 18 dB is perfect.
        // Gaps in the sound count more than a strong signal.
        let most = match shown.quality {
            Quality::Good => 1.0,
            Quality::Fair => 0.66,
            Quality::Poor => 0.33,
            Quality::None => 0.0,
        };
        shown.meter = ((self.snr - 4.0) / 14.0).max(0.03).min(most);
        // Meters do not need all ten frames per second.
        self.changed |= self.published.elapsed() > Duration::from_millis(240);

        if let Some(scan) = &mut self.scan {
            scan.adjusting = self.search.is_some();
            if scan.frame(snr, self.decoder.ensemble()) {
                self.tuned = false;
                self.scan_channel();
            }
        }
    }

    /// Starts and runs the search for the best gain.
    fn search_gain(&mut self, snr: Option<f32>) {
        let mut wanted = None;
        if let Some(search) = &mut self.search {
            match search.frame(snr) {
                Step::Wait => {}
                Step::Try(gain) => wanted = Some(gain),
                Step::Done(gain) => {
                    wanted = Some(gain);
                    self.search = None;
                    self.searched = true;
                    self.best_snr = 0.0;
                    if let Some(channel) = self.channel {
                        self.saved.gains.insert(channel.into(), gain);
                        self.unsaved.get_or_insert_with(Instant::now);
                    }
                }
            }
        } else if snr.is_some() {
            self.best_snr = self.best_snr.max(self.snr);
            // Reception got a lot worse for ten seconds: the antenna probably moved.
            self.faded = if self.snr < self.best_snr - FADED && self.snr < 9.0 {
                self.faded + 1
            } else {
                0
            };
            if !self.searched || self.faded > 100 {
                self.faded = 0;
                self.searched = true;
                if let Some((search, first)) = Search::new(&self.gains) {
                    self.search = Some(search);
                    wanted = Some(first);
                }
            }
        }
        if let (Some(gain), Some(source)) = (wanted, &mut self.source) {
            source.set_gain(gain);
        }
    }

    fn sound(&mut self, frame: &AudioFrame) {
        if !self.state.is_on() {
            return;
        }
        let intact = !matches!(
            frame,
            AudioFrame::Aac { data: None, .. } | AudioFrame::Mp2 { data: None }
        );
        if self.history.len() == HISTORY {
            self.history.pop_front();
        }
        self.history.push_back(intact);
        if intact {
            self.heard = Instant::now();
        }
        let mut samples = self.audio.decode(frame);
        self.leveller.process(&mut samples);
        if self.state.in_browser {
            let samples: Arc<[f32]> = samples.into();
            lock(&self.shared.taps).retain(|tap| !gone(tap, &samples));
        } else {
            self.output.push(&samples);
        }
        self.update_phase();
    }

    fn update_phase(&mut self) {
        let broken = self
            .state
            .problem
            .is_some_and(|p| p != Problem::AudioOutput);
        let phase = if broken || !self.awaited && self.heard.elapsed() > PATIENCE {
            Phase::NoSignal
        } else if !self.history.is_empty() && (self.state.in_browser || self.output.is_running()) {
            Phase::Playing
        } else {
            Phase::Connecting
        };
        if phase != self.state.phase {
            self.state.phase = phase;
            self.changed = true;
            if phase == Phase::Playing {
                self.remember_station();
            }
        }
    }

    /// Puts the station on top of the recent ones, once it can really be heard.
    fn remember_station(&mut self) {
        let Some(id) = self.state.station else { return };
        if self.state.recent.first() == Some(&id) {
            return;
        }
        let mut recent = self.state.recent.to_vec();
        recent.retain(|&r| r != id);
        recent.insert(0, id);
        recent.truncate(RECENT);
        self.state.recent = Arc::new(recent);
        self.touch();
    }
}

/// Seconds since 1970.
fn now() -> u64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| d.as_secs())
}

/// Passes sound on to a listener. Returns true if it has left.
fn gone(tap: &SyncSender<Arc<[f32]>>, samples: &Arc<[f32]>) -> bool {
    matches!(
        tap.try_send(samples.clone()),
        Err(TrySendError::Disconnected(_))
    )
}

fn mime(kind: ImageKind) -> &'static str {
    match kind {
        ImageKind::Jpeg => "image/jpeg",
        ImageKind::Png => "image/png",
    }
}

const _: () = assert!(RATE == 48_000);
