//! The application: connects the radio to the windows, menus and media keys.

use crate::kit::*;
use crate::media::Media;
use crate::menus::{self, Tray};
use crate::settings::Settings;
use crate::window::{self, MainView};
use block2::RcBlock;
use daboxide_core::{Appearance, Engine, Options, Preferences};
use daboxide_i18n::Translator;
use daboxide_ui as ui;
use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, ClassType, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::*;
use objc2_foundation::{
    NSAttributedString, NSBundle, NSDictionary, NSMutableAttributedString, NSNotification, NSString,
};
use std::cell::{OnceCell, RefCell};
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct App {
    pub mtm: MainThreadMarker,
    pub engine: Engine,
    pub window: Retained<NSWindow>,
    pub tray: Tray,
    media: Media,
    texts: RefCell<Rc<Translator>>,
    main: RefCell<Option<Rc<MainView>>>,
    menu: RefCell<Option<Retained<NSMenu>>>,
    settings: RefCell<Option<Rc<Settings>>>,
    /// The preferences that are currently in effect.
    applied: RefCell<Option<Preferences>>,
}

thread_local! {
    static APP: OnceCell<Rc<App>> = const { OnceCell::new() };
}

/// The application. Only for the main thread, after it was launched.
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

    pub fn settings(&self) -> Rc<Settings> {
        let mut settings = self.settings.borrow_mut();
        settings
            .get_or_insert_with(|| Rc::new(Settings::new(self.mtm, &self.texts())))
            .clone()
    }

    pub fn change_preferences(&self, change: impl FnOnce(&mut Preferences)) {
        let mut preferences = self.engine.state().preferences.clone();
        change(&mut preferences);
        self.engine
            .send(daboxide_core::Command::Preferences(preferences));
    }

    /// Brings everything on screen up to date.
    pub fn update(&self) {
        let state = self.engine.state();
        self.apply(&state.preferences);
        let texts = self.texts();
        self.main().update(&state, &texts);
        if let Some(menu) = &*self.menu.borrow() {
            menus::update_main_menu(menu, state.is_here(), &texts);
        }
        self.tray.set_tooltip(self.mtm, &ui::summary(&state));
        self.media.update(&state);
        let settings = self.settings.borrow().clone();
        if let Some(settings) = settings.filter(|s| s.is_visible()) {
            settings.update(&state, &texts);
        }
    }

    fn apply(&self, preferences: &Preferences) {
        let old = self.applied.replace(Some(preferences.clone()));
        if old.as_ref() == Some(preferences) {
            return;
        }
        let ns_app = NSApplication::sharedApplication(self.mtm);
        if old.as_ref().map(|o| o.appearance) != Some(preferences.appearance) {
            let name = unsafe {
                match preferences.appearance {
                    Appearance::System => None,
                    Appearance::Light => Some(NSAppearanceNameAqua),
                    Appearance::Dark => Some(NSAppearanceNameDarkAqua),
                }
            };
            ns_app.setAppearance(name.and_then(NSAppearance::appearanceNamed).as_deref());
        }
        if old.as_ref().map(|o| &o.language) != Some(&preferences.language) {
            *self.texts.borrow_mut() = Rc::new(Translator::new(preferences.language.as_deref()));
            self.rebuild(&ns_app);
        }
    }

    /// Creates all views and menus again in the current language.
    fn rebuild(&self, ns_app: &NSApplication) {
        let texts = self.texts();
        let tab = self.main.borrow().as_ref().map_or(0, |m| m.tab());
        let main = Rc::new(MainView::new(self.mtm, &texts, tab));
        main.install(&self.window);
        *self.main.borrow_mut() = Some(main);
        let menu = menus::main_menu(self.mtm, &texts);
        ns_app.setMainMenu(Some(&menu));
        *self.menu.borrow_mut() = Some(menu);
        let settings = self.settings.borrow_mut().take();
        if let Some(old) = settings.filter(|s| s.is_visible()) {
            // The old window is still handling the click that changed the language.
            DispatchQueue::main().exec_async(|| app().settings().show());
            old.close();
        }
    }

    pub fn activate(&self) {
        #[allow(deprecated)]
        NSApplication::sharedApplication(self.mtm).activateIgnoringOtherApps(true);
    }

    pub fn show_window(&self) {
        self.window.makeKeyAndOrderFront(None);
        self.activate();
    }

    /// Hides the window if it is in front, and shows it otherwise.
    pub fn toggle_window(&self) {
        if self.window.isVisible() && self.window.isOnActiveSpace() && !self.window.isMiniaturized()
        {
            self.window.orderOut(None);
        } else {
            self.show_window();
        }
    }
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DABoxideDelegate"]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn launched(&self, _: &NSNotification) {
            launch(self);
        }

        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn reopen(&self, _: &NSApplication, _: bool) -> bool {
            app().show_window();
            false
        }

        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn stay(&self, _: &NSApplication) -> bool {
            false
        }

        #[unsafe(method(applicationSupportsSecureRestorableState:))]
        fn secure(&self, _: &NSApplication) -> bool {
            true
        }

        #[unsafe(method_id(applicationDockMenu:))]
        fn dock_menu(&self, _: &NSApplication) -> Option<Retained<NSMenu>> {
            started().then(|| menus::tray_menu(&app(), true))
        }

        #[unsafe(method(applicationWillTerminate:))]
        fn quit(&self, _: &NSNotification) {
            if started() {
                app().engine.shutdown();
            }
        }
    }

    unsafe impl NSWindowDelegate for Delegate {
        #[unsafe(method(windowShouldClose:))]
        fn should_close(&self, window: &NSWindow) -> bool {
            close(window);
            false
        }
    }
);

/// Hides the window instead of closing it, unless the listener wants to quit.
fn close(window: &NSWindow) {
    let app = app();
    let preferences = app.engine.state().preferences.clone();
    if preferences.quit_on_close {
        NSApplication::sharedApplication(app.mtm).terminate(None);
        return;
    }
    window.orderOut(None);
    if !preferences.background_hint_shown {
        app.tray.explain(app.mtm, &app.texts());
        app.change_preferences(|p| p.background_hint_shown = true);
    }
}

fn launch(delegate: &Delegate) {
    let mtm = delegate.mtm();
    let engine = Engine::start(Options::default());
    daboxide_web::follow(&engine);
    let window = window::create(mtm);
    window.setDelegate(Some(ProtocolObject::from_ref(delegate)));
    let created = App {
        mtm,
        engine: engine.clone(),
        window: window.clone(),
        tray: Tray::new(mtm),
        media: Media::new(),
        texts: RefCell::new(Rc::new(Translator::new(None))),
        main: RefCell::default(),
        menu: RefCell::default(),
        settings: RefCell::default(),
        applied: RefCell::default(),
    };
    APP.with(|app| app.set(Rc::new(created)).ok());

    // The language may be "automatic", which equals the initial value.
    app().rebuild(&NSApplication::sharedApplication(mtm));
    app().update();
    window.center();
    window.setFrameAutosaveName(&ns("main"));
    app().show_window();

    watch_space_bar(mtm);
    #[cfg(feature = "tour")]
    crate::tour::start();

    static PENDING: AtomicBool = AtomicBool::new(false);
    engine.on_change(|| {
        // Several changes in quick succession need only one update.
        if !PENDING.swap(true, Ordering::AcqRel) {
            DispatchQueue::main().exec_async(|| {
                PENDING.store(false, Ordering::Release);
                app().update();
            });
        }
    });
}

/// Makes the space bar play and stop. The menu shows this shortcut, but the station list
/// would swallow it. Text fields and focused buttons keep their own use of the key.
fn watch_space_bar(mtm: MainThreadMarker) {
    const SPACE: u16 = 49;
    let handler = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        let pressed = unsafe { event.as_ref() };
        let plain =
            (pressed.modifierFlags() & NSEventModifierFlags::DeviceIndependentFlagsMask).is_empty();
        let window = &app().window;
        let in_list = window.firstResponder().is_none_or(|r| {
            r.isKindOfClass(NSTableView::class()) || r.isKindOfClass(NSWindow::class())
        });
        let ours = pressed.window(mtm).is_some_and(|w| &w == window);
        if pressed.keyCode() == SPACE && plain && ours && in_list {
            if !pressed.isARepeat() {
                app().engine.send(daboxide_core::Command::Toggle);
            }
            return std::ptr::null_mut();
        }
        event.as_ptr()
    });
    let monitor = unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &handler)
    };
    // It is needed for as long as the app runs.
    std::mem::forget(monitor);
}

/// Shows the standard "About" window with links.
pub fn about() {
    let app = app();
    let texts = app.texts();
    let font = NSFont::systemFontOfSize(NSFont::smallSystemFontSize());
    let colour = NSColor::labelColor();
    let paragraph = NSMutableParagraphStyle::new();
    paragraph.setAlignment(NSTextAlignment::Center);
    paragraph.setParagraphSpacing(4.0);
    let credits = NSMutableAttributedString::new();
    let add = |text: &str, link: Option<&str>| {
        let link = link.map(ns);
        let mut keys = unsafe {
            vec![
                NSFontAttributeName,
                NSForegroundColorAttributeName,
                NSParagraphStyleAttributeName,
            ]
        };
        let mut values: Vec<&AnyObject> = vec![&font, &colour, &paragraph];
        if let Some(link) = &link {
            keys.push(unsafe { NSLinkAttributeName });
            values.push(link);
        }
        let attributes = NSDictionary::<NSString, AnyObject>::from_slices(&keys, &values);
        let part = unsafe {
            NSAttributedString::initWithString_attributes(
                NSAttributedString::alloc(),
                &ns(text),
                Some(&attributes),
            )
        };
        credits.appendAttributedString(&part);
    };
    add(
        &format!(
            "{}\n{}\n",
            texts.tr("about-text"),
            texts.tr("about-licence")
        ),
        None,
    );
    add(
        &format!("{}\n", texts.tr("about-source")),
        Some(ui::SOURCE_URL),
    );
    add(
        &format!("{}\n", texts.tr("about-report")),
        Some(ui::ISSUES_URL),
    );
    let licences = NSBundle::mainBundle()
        .URLForResource_withExtension(Some(&ns("licences")), Some(&ns("html")))
        .and_then(|url| url.absoluteString());
    if let Some(licences) = licences {
        add(&texts.tr("about-licences"), Some(&licences.to_string()));
    }
    let options = unsafe {
        NSDictionary::<NSString, AnyObject>::from_slices(
            &[NSAboutPanelOptionCredits],
            &[&*credits as &AnyObject],
        )
    };
    unsafe {
        NSApplication::sharedApplication(app.mtm).orderFrontStandardAboutPanelWithOptions(&options);
    }
    app.activate();
}

pub fn run() {
    let mtm = MainThreadMarker::new().expect("main runs on the main thread");
    let ns_app = NSApplication::sharedApplication(mtm);
    ns_app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(mtm), init] };
    ns_app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    ns_app.run();
}
