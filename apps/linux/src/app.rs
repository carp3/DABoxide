//! The application: connects the radio to the window, menus and media keys.

use crate::media::{self, Media};
use crate::settings::Settings;
use crate::tile;
use crate::window::MainView;
use adw::prelude::*;
use daboxide_core::{Appearance, Command, Engine, Options, Preferences, WebStatus};
use daboxide_i18n::Translator;
use daboxide_ui as ui;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

pub const ID: &str = "io.github.carp3.DABoxide";
const RESOURCES: &str = "/io/github/carp3/DABoxide";

pub struct App {
    pub engine: Engine,
    pub window: adw::ApplicationWindow,
    pub media: Media,
    app: adw::Application,
    texts: RefCell<Rc<Translator>>,
    main: RefCell<Option<Rc<MainView>>>,
    settings: RefCell<Option<Rc<Settings>>>,
    /// The preferences that are currently in effect.
    applied: RefCell<Option<Preferences>>,
    /// Keeps the app alive while its window is hidden.
    hold: RefCell<Option<gio::ApplicationHoldGuard>>,
    web_switch: gio::SimpleAction,
    web_open: gio::SimpleAction,
    quitting: Cell<bool>,
}

thread_local! {
    static APP: OnceCell<Rc<App>> = const { OnceCell::new() };
}

/// The application. Only for the main thread, after it was started.
pub fn app() -> Rc<App> {
    APP.with(|app| app.get().expect("the app has started").clone())
}

fn started() -> bool {
    APP.with(|app| app.get().is_some())
}

impl App {
    pub fn texts(&self) -> Rc<Translator> {
        self.texts.borrow().clone()
    }

    pub fn main(&self) -> Rc<MainView> {
        self.main.borrow().clone().expect("the main view exists")
    }

    pub fn change_preferences(&self, change: impl FnOnce(&mut Preferences)) {
        let mut preferences = self.engine.state().preferences.clone();
        change(&mut preferences);
        self.engine.send(Command::Preferences(preferences));
    }

    /// Brings everything on screen up to date.
    pub fn update(&self) {
        let state = self.engine.state();
        self.apply(&state.preferences);
        let texts = self.texts();
        self.main().update(&state, &texts);
        self.window.set_title(Some(&ui::summary(&state)));
        self.media.update(&state);
        self.web_switch
            .set_state(&state.preferences.web.enabled.to_variant());
        self.web_open
            .set_enabled(matches!(state.web, WebStatus::Running(_)));
        let settings = self.settings.borrow().clone();
        if let Some(settings) = settings {
            settings.update(&state, &texts);
        }
    }

    fn apply(&self, preferences: &Preferences) {
        let old = self.applied.replace(Some(preferences.clone()));
        if old.as_ref() == Some(preferences) {
            return;
        }
        adw::StyleManager::default().set_color_scheme(match preferences.appearance {
            Appearance::System => adw::ColorScheme::Default,
            Appearance::Light => adw::ColorScheme::ForceLight,
            Appearance::Dark => adw::ColorScheme::ForceDark,
        });
        if old.as_ref().map(|o| &o.language) != Some(&preferences.language) {
            *self.texts.borrow_mut() = Rc::new(Translator::new(preferences.language.as_deref()));
            self.rebuild();
        }
    }

    /// Creates the window's content again in the current language.
    fn rebuild(&self) {
        let texts = self.texts();
        gtk::Widget::set_default_direction(if texts.language().rtl {
            gtk::TextDirection::Rtl
        } else {
            gtk::TextDirection::Ltr
        });
        let tab = self
            .main
            .borrow()
            .as_ref()
            .map_or_else(|| "radio".into(), |m| m.tab());
        let main = Rc::new(MainView::new(&texts, &tab));
        self.window.set_content(Some(&main.root));
        *self.main.borrow_mut() = Some(main);
        let old = self.settings.take();
        if let Some(old) = old {
            // The old dialog is still handling the click that changed the language.
            glib::idle_add_local_once(move || {
                old.dialog.force_close();
                app().show_settings();
            });
        }
    }

    pub fn show_window(&self) {
        self.window.present();
        self.hold.take();
    }

    /// Hides the window if there is a reason to stay, and quits otherwise. Without a tray
    /// icon, nobody would notice a radio that is just waiting in the background.
    fn close(&self) {
        let state = self.engine.state();
        let busy = state.is_on() || state.scan.is_some() || state.preferences.web.enabled;
        if state.preferences.quit_on_close || !busy || self.quitting.get() {
            self.quit();
            return;
        }
        *self.hold.borrow_mut() = Some(self.app.hold());
        self.window.set_visible(false);
        if !state.preferences.background_hint_shown {
            let texts = self.texts();
            let note = gio::Notification::new(&texts.tr("background-title"));
            note.set_body(Some(&texts.tr("background-desktop")));
            self.app.send_notification(Some("background"), &note);
            self.change_preferences(|p| p.background_hint_shown = true);
        }
    }

    pub fn quit(&self) {
        self.quitting.set(true);
        self.app.quit();
    }

    pub fn show_settings(&self) {
        if self.settings.borrow().is_some() {
            return;
        }
        let texts = self.texts();
        let settings = Rc::new(Settings::new(&texts));
        settings.update(&self.engine.state(), &texts);
        settings.dialog.connect_closed(|closed| {
            let app = app();
            let current = app
                .settings
                .borrow()
                .as_ref()
                .is_some_and(|s| s.dialog == *closed);
            if current {
                app.settings.take();
            }
        });
        settings.dialog.present(Some(&self.window));
        *self.settings.borrow_mut() = Some(settings);
    }

    pub fn open_page(&self) {
        if let WebStatus::Running(address) = &self.engine.state().web {
            gtk::UriLauncher::new(address).launch(
                Some(&self.window),
                gio::Cancellable::NONE,
                |_| {},
            );
        }
    }

    fn about(&self) {
        let texts = self.texts();
        let about = adw::AboutDialog::builder()
            .application_name("DABoxide")
            .application_icon(ID)
            .version(env!("CARGO_PKG_VERSION"))
            .developer_name("carp3")
            .comments(texts.tr("about-text"))
            .website(ui::SOURCE_URL)
            .issue_url(ui::ISSUES_URL)
            .license_type(gtk::License::Mpl20)
            .build();
        // Installed beside the program, as bin/daboxide and share/doc/daboxide.
        let licences = std::env::current_exe()
            .ok()
            .and_then(|exe| {
                Some(
                    exe.parent()?
                        .parent()?
                        .join("share/doc/daboxide/licences.html"),
                )
            })
            .filter(|file| file.exists())
            .and_then(|file| glib::filename_to_uri(file, None).ok());
        if let Some(licences) = licences {
            about.add_link(&texts.tr("about-licences"), &licences);
        }
        about.present(Some(&self.window));
    }
}

/// Adds the actions behind menus and keyboard shortcuts.
fn add_actions(ns: &adw::Application) -> (gio::SimpleAction, gio::SimpleAction) {
    let add = |name: &str, keys: &[&str], run: fn(&App)| {
        let action = gio::SimpleAction::new(name, None);
        action.connect_activate(move |_, _| run(&app()));
        ns.add_action(&action);
        ns.set_accels_for_action(&format!("app.{name}"), keys);
        action
    };
    add("settings", &["<Ctrl>comma"], App::show_settings);
    add("about", &[], App::about);
    add("quit", &["<Ctrl>q"], App::quit);
    add("close", &["<Ctrl>w"], |app| app.window.close());
    add("find", &["<Ctrl>f"], |app| app.main().find());
    add("tab-radio", &["<Alt>1"], |app| app.main().show_tab("radio"));
    add("tab-stations", &["<Alt>2"], |app| {
        app.main().show_tab("stations");
    });
    add("tab-signal", &["<Alt>3"], |app| {
        app.main().show_tab("signal")
    });
    add("toggle", &[], |app| app.engine.send(Command::Toggle));
    add("next", &["<Ctrl>Right"], |app| {
        app.engine.send(Command::Next)
    });
    add("previous", &["<Ctrl>Left"], |app| {
        app.engine.send(Command::Previous);
    });
    let open = add("web-open", &[], App::open_page);
    let switch = gio::SimpleAction::new_stateful("web-server", None, &false.to_variant());
    switch.connect_activate(|_, _| {
        app().change_preferences(|p| p.web.enabled = !p.web.enabled);
    });
    ns.add_action(&switch);
    (switch, open)
}

/// Loads the styles that depend on nothing but the code.
fn add_styles() {
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let provider = gtk::CssProvider::new();
    provider.load_from_string(&tile::styles());
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn launch(ns: &adw::Application) {
    add_styles();
    let engine = Engine::start(Options::default());
    daboxide_web::follow(&engine);
    let window = adw::ApplicationWindow::builder()
        .application(ns)
        .default_width(900)
        .default_height(660)
        .icon_name(ID)
        .build();
    window.connect_close_request(|_| {
        app().close();
        glib::Propagation::Stop
    });
    // The space bar plays and stops, unless a button or text field uses it.
    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(|_, key, _, modifiers| {
        if key == gdk::Key::space && modifiers.is_empty() {
            app().engine.send(Command::Toggle);
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    window.add_controller(keys);

    let (web_switch, web_open) = add_actions(ns);
    let created = App {
        engine: engine.clone(),
        window,
        media: Media::default(),
        app: ns.clone(),
        texts: RefCell::new(Rc::new(Translator::new(None))),
        main: RefCell::default(),
        settings: RefCell::default(),
        applied: RefCell::default(),
        hold: RefCell::default(),
        web_switch,
        web_open,
        quitting: Cell::new(false),
    };
    APP.with(|app| app.set(Rc::new(created)).ok());
    app().update();
    Media::start();

    static PENDING: AtomicBool = AtomicBool::new(false);
    engine.on_change(|| {
        // Several changes in quick succession need only one update.
        if !PENDING.swap(true, Ordering::AcqRel) {
            glib::idle_add_once(|| {
                PENDING.store(false, Ordering::Release);
                app().update();
            });
        }
    });
}

pub fn run() -> glib::ExitCode {
    gio::resources_register_include!("daboxide.gresource").expect("the resources are intact");
    let application = adw::Application::builder()
        .application_id(ID)
        .resource_base_path(RESOURCES)
        .build();
    // Runs once. Opening the app again shows the window of the running one.
    application.connect_startup(launch);
    application.connect_activate(|_| app().show_window());
    application.connect_shutdown(|_| {
        if started() {
            app().engine.shutdown();
            media::clean_up();
        }
    });
    application.run()
}
