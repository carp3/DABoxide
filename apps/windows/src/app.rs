//! The application: connects the radio to the window, the taskbar icon and media keys.

use crate::main_view::{self, Main};
use crate::media::Media;
use crate::system::{self, Wake};
use crate::{identity, pictures, style};
use daboxide_core::{Command, Engine, Options, Preferences, State, WebStatus};
use daboxide_i18n::Translator;
use daboxide_ui::{self as ui, TrayItem};
use std::cell::{Cell, OnceCell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use windows_reactor::*;

/// What the interface needs everywhere. Only for the interface's thread.
pub struct Radio {
    pub engine: Engine,
    data: PathBuf,
    /// The program that talks to the stick.
    pub helper: PathBuf,
    texts: RefCell<Rc<Translator>>,
    media: Option<Media>,
    /// Reaches the main window while it is open.
    pub main: RefCell<Option<LocalSender<main_view::Message>>>,
    pub window: Cell<isize>,
    /// Outlives the window.
    pub tab: Cell<usize>,
    messages: LocalSender<Message>,
}

thread_local! {
    static RADIO: OnceCell<Rc<Radio>> = const { OnceCell::new() };
}

pub fn radio() -> Rc<Radio> {
    RADIO.with(|radio| radio.get().expect("the app has started").clone())
}

impl Radio {
    pub fn texts(&self) -> Rc<Translator> {
        self.texts.borrow().clone()
    }

    pub fn change_preferences(&self, change: impl FnOnce(&mut Preferences)) {
        let mut preferences = self.engine.state().preferences.clone();
        change(&mut preferences);
        self.engine.send(Command::Preferences(preferences));
    }

    pub fn open_page(&self) {
        if let WebStatus::Running(address) = &self.engine.state().web {
            system::open(address);
        }
    }

    /// Asks for a picture and uses it for a station.
    pub fn choose_picture(&self, station: u32) {
        let title = self.texts().tr("picture-choose");
        let file = system::choose_picture(self.window.get(), title.trim_end_matches('…'));
        if let Some(picture) = file.and_then(|f| pictures::shrink(&f)) {
            self.engine.send(Command::Picture(station, Some(picture)));
        }
    }

    /// The window is there.
    pub fn opened(&self, main: LocalSender<main_view::Message>) {
        *self.main.borrow_mut() = Some(main);
        let _ = self.messages.send(Message::Opened);
    }

    /// The window is gone.
    pub fn closed(&self) {
        self.main.take();
        self.window.set(0);
        let _ = self.messages.send(Message::Closed);
    }

    fn close_window(&self) {
        if let Some(main) = &*self.main.borrow() {
            let _ = main.send(main_view::Message::Close);
        }
    }

    /// Where the window was, from left to right: position, size, maximised.
    fn place_file(&self) -> PathBuf {
        self.data.join("window.txt")
    }

    pub fn place(&self) -> Option<WindowPlacement> {
        let text = std::fs::read_to_string(self.place_file()).ok()?;
        let numbers: Vec<i32> = text
            .split(' ')
            .filter_map(|n| n.trim().parse().ok())
            .collect();
        let [x, y, width, height, maximized] = numbers[..] else {
            return None;
        };
        // A screen may have been taken away.
        let good = width > 0 && height > 0 && system::on_screen(x, y, width, height);
        good.then_some(WindowPlacement {
            x,
            y,
            width,
            height,
            maximized: maximized != 0,
        })
    }

    pub fn save_place(&self, p: WindowPlacement) {
        let maximized = i32::from(p.maximized);
        let text = format!("{} {} {} {} {maximized}", p.x, p.y, p.width, p.height);
        let _ = std::fs::write(self.place_file(), text);
    }
}

#[derive(Clone)]
pub enum Message {
    Wake(Wake),
    /// A click on the taskbar icon.
    Toggle,
    Menu(Key),
    /// Only changes the menu.
    Opened,
    Closed,
}

struct App {
    icons: [PathBuf; 2],
    light: bool,
    state: Arc<State>,
    language: Option<String>,
    /// Open the window again after it has closed, to use the new direction.
    reopen: bool,
}

impl Application for App {
    type Input = ();
    type Message = Message;

    fn create((): &(), context: &ApplicationContext<Self>) -> Self {
        let options = Options::default();
        let data = options.paths.data.clone();
        let helper = options.paths.helper.clone();
        let engine = Engine::start(options);
        daboxide_web::follow(&engine);
        daboxide_radiodns::follow(&engine);
        let state = engine.state();
        let language = state.preferences.language.clone();
        let texts = Rc::new(Translator::new(language.as_deref()));
        // Without it, the app only has the system's colours.
        let _ = style::install(texts.language().rtl);

        identity::introduce(&system::unpack(
            &data,
            "icon.png",
            include_bytes!("../../../packaging/icons/DABoxide-256.png"),
        ));
        let media = Media::new(&engine).ok();
        let radio = Rc::new(Radio {
            engine: engine.clone(),
            data: data.clone(),
            helper,
            texts: RefCell::new(texts),
            media,
            main: RefCell::default(),
            window: Cell::default(),
            tab: Cell::default(),
            messages: context.sender(),
        });
        RADIO.with(|cell| cell.set(radio).ok());

        static PENDING: AtomicBool = AtomicBool::new(false);
        let messages = context.sender();
        let waking = system::on_wake(move |wake| {
            if wake == Wake::Changed {
                PENDING.store(false, Ordering::Release);
            }
            let _ = messages.send(Message::Wake(wake));
        });
        if waking.is_ok() {
            engine.on_change(|| {
                // Several changes in quick succession need only one update.
                if !PENDING.swap(true, Ordering::AcqRel) {
                    system::wake(Wake::Changed);
                }
            });
        }
        context.show_window("main");
        Self {
            icons: [
                system::unpack(
                    &data,
                    "tray-white.ico",
                    include_bytes!("../../../packaging/icons/tray-white.ico"),
                ),
                system::unpack(
                    &data,
                    "tray-black.ico",
                    include_bytes!("../../../packaging/icons/tray-black.ico"),
                ),
            ],
            light: system::light_taskbar(),
            state,
            language,
            reopen: false,
        }
    }

    fn update(&mut self, message: Message, context: &ApplicationContext<Self>) {
        let radio = radio();
        match message {
            Message::Wake(Wake::Changed) => {
                self.state = radio.engine.state();
                if let Some(media) = &radio.media {
                    media.update(&self.state);
                }
                self.follow_language(&radio);
            }
            Message::Wake(Wake::Show) => context.show_window("main"),
            Message::Wake(Wake::Theme) => self.light = system::light_taskbar(),
            Message::Wake(Wake::DriverReady) => {
                // Go on with what the missing driver prevented.
                let first = self.state.stations.is_empty();
                radio
                    .engine
                    .send(if first { Command::Scan } else { Command::Retry });
            }
            Message::Wake(Wake::DriverFailed) => {
                if let Some(main) = &*radio.main.borrow() {
                    let _ = main.send(main_view::Message::Guide(true));
                }
            }
            Message::Wake(Wake::Quit) => quit(&radio, context),
            Message::Toggle => self.toggle(&radio, context),
            Message::Closed if self.reopen => {
                self.reopen = false;
                context.show_window("main");
            }
            Message::Closed if self.state.preferences.quit_on_close => quit(&radio, context),
            Message::Closed if !self.state.preferences.background_hint_shown => {
                let texts = radio.texts();
                let title = texts.tr("background-title");
                if identity::notify(&title, &texts.tr("background-taskbar")).is_ok() {
                    radio.change_preferences(|p| p.background_hint_shown = true);
                }
            }
            Message::Opened | Message::Closed => {}
            Message::Menu(key) => {
                let key = key.as_str().unwrap_or_default();
                match key.split_once(' ') {
                    Some(("play", id)) => radio.engine.send(Command::Play(id.parse().ok())),
                    _ => match key {
                        "window" => self.toggle(&radio, context),
                        "toggle" => radio.engine.send(Command::Toggle),
                        "web" => radio.change_preferences(|p| p.web.enabled = !p.web.enabled),
                        "page" => radio.open_page(),
                        "quit" => quit(&radio, context),
                        _ => {}
                    },
                }
            }
        }
    }

    fn view(&self, (): &(), context: &ApplicationViewContext<Self>) -> ApplicationView {
        let radio = radio();
        let texts = radio.texts();
        let open = radio.main.borrow().is_some();
        let mut separators = 0;
        let items = ui::tray_menu(&self.state, &texts, open).into_iter();
        let items = items.map(|item| match item {
            TrayItem::Window(label) => MenuItem::item("window", label),
            TrayItem::Text(label) => MenuItem::disabled("text", label),
            TrayItem::Send {
                label,
                command,
                checked,
            } => match command {
                Command::Play(Some(id)) => {
                    MenuItem::item(format!("play {id}"), mark(&label, checked))
                }
                _ => MenuItem::item("toggle", label),
            },
            TrayItem::WebServer { label, on } => MenuItem::item("web", mark(&label, on)),
            TrayItem::OpenPage { label, .. } => MenuItem::item("page", label),
            TrayItem::Separator => {
                separators += 1;
                MenuItem::separator(format!("line {separators}"))
            }
            TrayItem::Quit(label) => MenuItem::item("quit", label),
        });
        let menu = Menu::new(items.collect::<Vec<_>>(), context.callback(Message::Menu));
        // Windows allows 127 characters.
        let summary: String = ui::summary(&self.state).chars().take(60).collect();
        ApplicationView::new()
            .window::<Main>(
                "main",
                main_view::Shown {
                    state: self.state.clone(),
                    texts,
                },
            )
            .notify_icon(
                "tray",
                NotifyIcon::new(&self.icons[usize::from(self.light)])
                    .tooltip(summary)
                    .on_activate(context.callback(|_| Message::Toggle))
                    .menu(menu),
            )
    }
}

/// The toolkit's menus have no check marks of their own.
fn mark(label: &str, on: bool) -> String {
    if on {
        format!("✓  {label}")
    } else {
        label.into()
    }
}

fn quit(radio: &Radio, context: &ApplicationContext<App>) {
    radio.engine.shutdown();
    identity::leave();
    context.exit();
}

impl App {
    fn toggle(&self, radio: &Radio, context: &ApplicationContext<Self>) {
        let window = radio.window.get();
        if window == 0 || system::is_minimised(window) {
            context.show_window("main");
        } else {
            radio.close_window();
        }
    }

    fn follow_language(&mut self, radio: &Radio) {
        let language = &self.state.preferences.language;
        if *language == self.language {
            return;
        }
        self.language.clone_from(language);
        let texts = Rc::new(Translator::new(language.as_deref()));
        let rtl = texts.language().rtl;
        let turned = rtl != radio.texts().language().rtl;
        *radio.texts.borrow_mut() = texts;
        if turned && style::install(rtl).is_ok() && radio.main.borrow().is_some() {
            self.reopen = true;
            radio.close_window();
        }
    }
}

pub fn run() {
    if !system::first() {
        return;
    }
    if let Err(error) = windows_reactor::App::run_application::<App>(()) {
        eprintln!("{error:?}");
        std::process::exit(1);
    }
}
