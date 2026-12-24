//! The main window: a list of stations beside the player, all stations, the reception or
//! the settings.

use crate::app::app;
use crate::kit::*;
use crate::list::{Entry, StationList};
use crate::settings::{self, Settings};
use crate::{pictures, tile};
use daboxide_core::{Command, PictureSource, Quality, State, StationInfo};
use daboxide_i18n::Translator;
use daboxide_ui::{self as ui, Action, Symbol};
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::*;
use objc2_foundation::{NSArray, NSSize, NSString};
use std::cell::{Cell, RefCell};
use std::sync::Arc;

const TABS: &str = "tabs";
const SETTINGS: &str = "settings";
const ARTWORK: f64 = 240.0;
/// The page that has no tab.
pub const SETTINGS_PAGE: isize = 3;
const MINI_HEIGHT: f64 = 100.0;

fn toolbar_items() -> Retained<NSArray<NSString>> {
    let space = unsafe { NSToolbarFlexibleSpaceItemIdentifier };
    let divider = unsafe { NSToolbarSidebarTrackingSeparatorItemIdentifier };
    NSArray::from_slice(&[divider, space, &ns(TABS), space, &ns(SETTINGS)])
}

struct Items {
    tabs: Retained<NSSegmentedControl>,
    settings: String,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DABoxideToolbar"]
    #[ivars = Items]
    struct ToolbarItems;

    unsafe impl NSObjectProtocol for ToolbarItems {}

    unsafe impl NSToolbarDelegate for ToolbarItems {
        #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
        fn item(
            &self,
            _: &NSToolbar,
            identifier: &NSString,
            _: bool,
        ) -> Option<Retained<NSToolbarItem>> {
            let item =
                NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
            if identifier.to_string() == TABS {
                item.setView(Some(&self.ivars().tabs));
            } else {
                let button = NSButton::new(self.mtm());
                button.setBezelStyle(NSBezelStyle::Toolbar);
                button.setTitle(&ns(""));
                button.setImage(symbol("gearshape", 15.0).as_deref());
                on_action(&button, settings::show);
                describe(&button, &self.ivars().settings);
                item.setView(Some(&button));
                item.setLabel(&ns(&self.ivars().settings));
            }
            Some(item)
        }

        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn standard(&self, _: &NSToolbar) -> Retained<NSArray<NSString>> {
            toolbar_items()
        }

        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        fn allowed(&self, _: &NSToolbar) -> Retained<NSArray<NSString>> {
            toolbar_items()
        }
    }
);

pub struct MainView {
    toolbar: Retained<ToolbarItems>,
    split: Retained<NSSplitViewController>,
    tab: Cell<isize>,
    favourites: StationList,
    pages: [Retained<NSView>; 4],
    mini: MiniPlayer,
    /// Where the list beside the pages ends, to make room for the mini player.
    list_end: Retained<NSLayoutConstraint>,
    pub settings: Settings,
    player: PlayerView,
    notice: NoticeView,
    stations: StationList,
    search: Retained<NSSearchField>,
    count: Retained<NSTextField>,
    scan: Retained<NSButton>,
    signal: SignalView,
    dot: Retained<NSImageView>,
    receiver: Retained<NSTextField>,
    reception: Retained<NSTextField>,
}

pub fn create(mtm: MainThreadMarker) -> Retained<NSWindow> {
    let style = NSWindowStyleMask::Titled
        | NSWindowStyleMask::Closable
        | NSWindowStyleMask::Miniaturizable
        | NSWindowStyleMask::Resizable
        | NSWindowStyleMask::FullSizeContentView;
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            rect(900.0, 620.0),
            style,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { window.setReleasedWhenClosed(false) };
    window.setTitle(&ns("DABoxide"));
    window.setTitleVisibility(NSWindowTitleVisibility::Hidden);
    window.setToolbarStyle(NSWindowToolbarStyle::Unified);
    window.setContentMinSize(NSSize::new(760.0, 560.0));
    window
}

impl MainView {
    pub fn new(mtm: MainThreadMarker, texts: &Translator, tab: isize) -> Self {
        // Favourites
        let favourites = StationList::new(mtm, true);
        let side = NSView::new(mtm);
        let mini = MiniPlayer::new(mtm, texts);
        for view in [&*favourites.view as &NSView, &mini.view] {
            view.setTranslatesAutoresizingMaskIntoConstraints(false);
            side.addSubview(view);
            NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
                view.leadingAnchor()
                    .constraintEqualToAnchor(&side.leadingAnchor()),
                view.trailingAnchor()
                    .constraintEqualToAnchor(&side.trailingAnchor()),
            ]));
        }
        let list_end = side
            .bottomAnchor()
            .constraintEqualToAnchor(&favourites.view.bottomAnchor());
        NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
            favourites
                .view
                .topAnchor()
                .constraintEqualToAnchor(&side.topAnchor()),
            list_end.clone(),
            mini.view
                .bottomAnchor()
                .constraintEqualToAnchor(&side.bottomAnchor()),
        ]));
        set_height(&mini.view, MINI_HEIGHT);

        // Radio
        let player = PlayerView::new(mtm, texts);
        let notice = NoticeView::new(mtm);
        let radio = NSView::new(mtm);
        center(&radio, &player.view);
        center(&radio, &notice.view);

        // Stations
        let stations = StationList::new(mtm, false);
        let search = NSSearchField::new(mtm);
        search.setPlaceholderString(Some(&ns(&texts.tr("search-stations"))));
        search.setSendsSearchStringImmediately(true);
        on_action(&search, || app().update());
        search
            .widthAnchor()
            .constraintGreaterThanOrEqualToConstant(180.0)
            .setActive(true);
        let count = label(mtm, "");
        secondary(&count);
        let scan = text_button(mtm, &texts.tr("scan-again"), || {
            app().engine.send(Command::Scan)
        });
        let bar = row(mtm, &[&search, &spacer(mtm), &count, &scan], 12.0);
        let all = NSView::new(mtm);
        fill(&all, &stations.view, [48.0, 8.0, 0.0]);
        bar.setTranslatesAutoresizingMaskIntoConstraints(false);
        all.addSubview(&bar);
        let guide = all.safeAreaLayoutGuide();
        NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
            bar.topAnchor()
                .constraintEqualToAnchor_constant(&guide.topAnchor(), 10.0),
            bar.leadingAnchor()
                .constraintEqualToAnchor_constant(&guide.leadingAnchor(), 20.0),
            guide
                .trailingAnchor()
                .constraintEqualToAnchor_constant(&bar.trailingAnchor(), 20.0),
        ]));

        // Reception
        let signal = SignalView::new(mtm);
        let reception_page = NSView::new(mtm);
        center(&reception_page, &signal.view);

        // Status line
        let dot = NSImageView::new(mtm);
        dot.setImage(symbol("circle.fill", 7.0).as_deref());
        let receiver = label(mtm, "");
        let reception = label(mtm, "");
        for text in [&receiver, &reception] {
            style(text, unsafe { NSFontTextStyleSubheadline }, false);
            secondary(text);
        }
        let status = row(mtm, &[&dot, &receiver, &spacer(mtm), &reception], 6.0);

        let settings = Settings::new(mtm, texts);
        let pages = [radio, all, reception_page, settings.view.clone()];
        let content = NSView::new(mtm);
        for page in &pages {
            fill(&content, page, [0.0, 0.0, 33.0]);
        }
        let line = separator(mtm);
        for (view, side, bottom) in [
            (&*line as &NSView, 0.0, 32.0),
            (&*status as &NSView, 16.0, 8.0),
        ] {
            view.setTranslatesAutoresizingMaskIntoConstraints(false);
            content.addSubview(view);
            NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
                view.leadingAnchor().constraintEqualToAnchor_constant(
                    &content.safeAreaLayoutGuide().leadingAnchor(),
                    side,
                ),
                content
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&view.trailingAnchor(), side),
                content
                    .bottomAnchor()
                    .constraintEqualToAnchor_constant(&view.bottomAnchor(), bottom),
            ]));
        }

        let split = NSSplitViewController::new(mtm);
        let controller = |view: &NSView| {
            let controller = NSViewController::new(mtm);
            controller.setView(view);
            controller
        };
        let sidebar = NSSplitViewItem::sidebarWithViewController(&controller(&side));
        sidebar.setMinimumThickness(236.0);
        sidebar.setMaximumThickness(300.0);
        sidebar.setCanCollapse(false);
        split.addSplitViewItem(&sidebar);
        split.addSplitViewItem(&NSSplitViewItem::splitViewItemWithViewController(
            &controller(&content),
        ));

        // Tabs
        let titles = ["nav-radio", "nav-stations", "nav-signal"].map(|key| ns(&texts.tr(key)));
        let tabs = unsafe {
            NSSegmentedControl::segmentedControlWithLabels_trackingMode_target_action(
                &NSArray::from_retained_slice(&titles),
                NSSegmentSwitchTracking::SelectOne,
                None,
                None,
                mtm,
            )
        };
        set_direction(&tabs, texts.language().rtl);
        select_tab(&tabs, tab);
        on_action(&tabs, || {
            let view = app().main();
            view.show_tab(view.toolbar.ivars().tabs.selectedSegment());
        });
        let items = Items {
            tabs,
            settings: texts.tr("nav-settings"),
        };
        let toolbar = ToolbarItems::alloc(mtm).set_ivars(items);
        let toolbar: Retained<ToolbarItems> = unsafe { msg_send![super(toolbar), init] };

        for view in [&side, &content] {
            set_direction(view, texts.language().rtl);
        }
        Self {
            toolbar,
            split,
            tab: Cell::new(tab),
            favourites,
            pages,
            mini,
            list_end,
            settings,
            player,
            notice,
            stations,
            search,
            count,
            scan,
            signal,
            dot,
            receiver,
            reception,
        }
    }

    pub fn install(&self, window: &NSWindow) {
        let frame = window.frame();
        window.setContentViewController(Some(&self.split));
        window.setFrame_display(frame, true);
        let toolbar = NSToolbar::initWithIdentifier(NSToolbar::alloc(window.mtm()), &ns("main"));
        toolbar.setDelegate(Some(ProtocolObject::from_ref(&*self.toolbar)));
        toolbar.setDisplayMode(NSToolbarDisplayMode::IconOnly);
        toolbar.setAllowsUserCustomization(false);
        window.setToolbar(Some(&toolbar));
    }

    #[cfg(feature = "tour")]
    pub fn side_report(&self) -> String {
        self.favourites.report()
    }

    pub fn tab(&self) -> isize {
        self.tab.get()
    }

    pub fn show_tab(&self, tab: isize) {
        if self.tab.replace(tab) != tab {
            // Completes what was typed, and starts the settings without a chosen field, where
            // a stray key would change it.
            app().window.makeFirstResponder(None);
        }
        select_tab(&self.toolbar.ivars().tabs, tab);
        app().update();
    }

    pub fn update(&self, state: &Arc<State>, texts: &Translator) {
        for (n, page) in self.pages.iter().enumerate() {
            page.setHidden(self.tab.get() != n as isize);
        }
        // The radio page has everything that the mini player has.
        let small = self.tab.get() != 0 && state.current().is_some();
        self.mini.view.setHidden(!small);
        self.list_end
            .setConstant(if small { MINI_HEIGHT } else { 0.0 });
        if small {
            self.mini.update(state, texts);
        }
        if self.tab.get() == SETTINGS_PAGE {
            self.settings.update(state, texts);
        }
        let [recent, own] = ui::sidebar(state);
        let mut side = Vec::new();
        if !recent.is_empty() {
            side.push(Entry::Heading(texts.tr("recent-stations")));
            side.extend(recent.into_iter().map(Entry::Recent));
        }
        side.push(Entry::Heading(texts.tr("your-stations")));
        if own.is_empty() {
            side.push(Entry::Hint(texts.tr("your-stations-empty")));
        }
        side.extend(own.into_iter().map(Entry::Station));
        self.favourites.update(state, side);

        let notice = ui::notice(state, texts);
        self.player.view.setHidden(notice.is_some());
        self.notice.view.setHidden(notice.is_none());
        match notice {
            Some(notice) => self.notice.update(notice),
            None => self.player.update(state, texts),
        }

        let wanted = self.search.stringValue().to_string();
        let found: Vec<_> = ui::search(&state.stations, &wanted)
            .into_iter()
            .cloned()
            .collect();
        let count = ui::list_status(state, found.len(), &wanted, texts);
        set_text(&self.count, &count);
        self.scan.setEnabled(state.scan.is_none());
        self.stations
            .update(state, found.into_iter().map(Entry::Full).collect());

        self.signal.update(state, texts);

        let (connected, receiver, reception) = ui::status_line(state, texts);
        let colour = if connected {
            teal()
        } else {
            NSColor::tertiaryLabelColor()
        };
        self.dot.setContentTintColor(Some(&colour));
        set_text(&self.receiver, &receiver);
        set_text(&self.reception, &reception);
    }
}

fn teal() -> Retained<NSColor> {
    colour(0x000D_7F74, 0x002D_D4BF)
}

/// Marks a tab, or none of them for the settings.
fn select_tab(tabs: &NSSegmentedControl, tab: isize) {
    tabs.setSelectedSegment(if tab == SETTINGS_PAGE { -1 } else { tab });
}

/// The loudspeaker button and the volume slider.
struct Sound {
    view: Retained<NSStackView>,
    mute: Retained<NSButton>,
    volume: Retained<NSSlider>,
}

impl Sound {
    fn new(mtm: MainThreadMarker, texts: &Translator) -> Self {
        let mute = icon_button(mtm, "speaker.wave.2.fill", 13.0, || {
            let engine = &app().engine;
            engine.send(Command::Mute(!engine.state().muted));
        });
        mute.setContentTintColor(Some(&NSColor::secondaryLabelColor()));
        set_width(&mute, 26.0);
        let volume = unsafe {
            NSSlider::sliderWithValue_minValue_maxValue_target_action(
                0.0, 0.0, 100.0, None, None, mtm,
            )
        };
        let weak = objc2::rc::Weak::from_retained(&volume);
        on_action(&volume, move || {
            if let Some(volume) = weak.load() {
                let value = volume.doubleValue().round() as u8;
                app().engine.send(Command::Volume(value));
            }
        });
        describe(&volume, &texts.tr("volume"));
        let view = row(mtm, &[&mute, &volume], 6.0);
        Self { view, mute, volume }
    }

    fn update(&self, state: &State, texts: &Translator) {
        let speaker = if state.muted {
            "speaker.slash.fill"
        } else {
            "speaker.wave.2.fill"
        };
        self.mute.setImage(symbol(speaker, 13.0).as_deref());
        let label = if state.muted { "unmute" } else { "mute" };
        describe(&self.mute, &texts.tr(label));
        let volume = if state.muted {
            0.0
        } else {
            f64::from(state.volume)
        };
        let dragging = NSEvent::pressedMouseButtons() != 0;
        if !dragging && (self.volume.doubleValue() - volume).abs() > 0.6 {
            self.volume.setDoubleValue(volume);
        }
    }
}

/// Shows what a button does: stop while the radio is on, and play otherwise.
fn update_play_button(button: &NSButton, on: bool, size: f64, texts: &Translator) {
    let icon = if on {
        "stop.circle.fill"
    } else {
        "play.circle.fill"
    };
    button.setImage(symbol(icon, size).as_deref());
    describe(button, &texts.tr(if on { "stop" } else { "play" }));
}

/// The current station in the corner, for the pages without the player.
struct MiniPlayer {
    view: Retained<NSView>,
    /// Leads back to the player.
    logo: Retained<NSButton>,
    /// The station and picture that the logo shows.
    shown: RefCell<Option<(StationInfo, Option<u64>)>>,
    name: Retained<NSTextField>,
    text: Retained<NSTextField>,
    play: Retained<NSButton>,
    sound: Sound,
}

impl MiniPlayer {
    const LOGO: f64 = 40.0;
    const PLAY: f64 = 28.0;

    fn new(mtm: MainThreadMarker, texts: &Translator) -> Self {
        let logo = icon_button(mtm, "", 1.0, || app().main().show_tab(0));
        logo.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
        describe(&logo, &texts.tr("nav-radio"));
        set_width(&logo, Self::LOGO);
        set_height(&logo, Self::LOGO);
        round_corners(&logo, 8.0);
        let name = label(mtm, "");
        style(&name, unsafe { NSFontTextStyleHeadline }, false);
        let text = label(mtm, "");
        style(&text, unsafe { NSFontTextStyleSubheadline }, false);
        secondary(&text);
        let lines = column(mtm, &[&name, &text], 1.0, NSLayoutAttribute::Leading);
        let play = icon_button(mtm, "play.circle.fill", Self::PLAY, || {
            app().engine.send(Command::Toggle);
        });
        play.setContentTintColor(Some(&orange()));
        set_width(&play, 34.0);
        let top = row(mtm, &[&logo, &lines, &spacer(mtm), &play], 9.0);
        let sound = Sound::new(mtm, texts);
        let all = column(mtm, &[&top, &sound.view], 7.0, NSLayoutAttribute::Leading);
        for line in [&top, &sound.view] {
            line.widthAnchor()
                .constraintEqualToAnchor(&all.widthAnchor())
                .setActive(true);
        }
        let view = NSView::new(mtm);
        let line = separator(mtm);
        line.setTranslatesAutoresizingMaskIntoConstraints(false);
        all.setTranslatesAutoresizingMaskIntoConstraints(false);
        view.addSubview(&line);
        view.addSubview(&all);
        NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
            line.topAnchor().constraintEqualToAnchor(&view.topAnchor()),
            line.leadingAnchor()
                .constraintEqualToAnchor(&view.leadingAnchor()),
            line.trailingAnchor()
                .constraintEqualToAnchor(&view.trailingAnchor()),
            all.topAnchor()
                .constraintEqualToAnchor_constant(&view.topAnchor(), 11.0),
            all.leadingAnchor()
                .constraintEqualToAnchor_constant(&view.leadingAnchor(), 14.0),
            view.trailingAnchor()
                .constraintEqualToAnchor_constant(&all.trailingAnchor(), 14.0),
        ]));
        Self {
            view,
            logo,
            shown: RefCell::default(),
            name,
            text,
            play,
            sound,
        }
    }

    fn update(&self, state: &State, texts: &Translator) {
        let Some(station) = state.current() else {
            return;
        };
        let player = ui::player(state, texts);
        set_text(&self.name, &player.name);
        let text = if player.title.is_empty() {
            &player.subtitle
        } else {
            &player.title
        };
        set_text(&self.text, text);
        self.text.setToolTip(Some(&ns(text)));
        update_play_button(&self.play, player.on, Self::PLAY, texts);
        self.sound.update(state, texts);
        let logo = state.logos.get(&station.id).map(|l| l.id);
        let shown = Some((station.clone(), logo));
        if *self.shown.borrow() != shown {
            let image = tile::station(state, station, Self::LOGO);
            // Buttons draw images at their own size.
            image.setSize(NSSize::new(Self::LOGO, Self::LOGO));
            self.logo.setImage(Some(&image));
            *self.shown.borrow_mut() = shown;
        }
    }
}

struct PlayerView {
    view: Retained<NSStackView>,
    artwork: Retained<NSImageView>,
    /// What the artwork shows, to change it only when needed.
    shown: RefCell<String>,
    /// What its menu was made for: station, favourite and source of the picture.
    menu: Cell<Option<(u32, bool, Option<PictureSource>)>>,
    name: Retained<NSTextField>,
    title: Retained<NSTextField>,
    subtitle: Retained<NSTextField>,
    buttons: [Retained<NSButton>; 4],
    sound: Sound,
    details: Vec<(Retained<NSTextField>, Retained<NSTextField>)>,
}

impl PlayerView {
    fn new(mtm: MainThreadMarker, texts: &Translator) -> Self {
        let artwork = NSImageView::new(mtm);
        artwork.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
        set_width(&artwork, ARTWORK);
        set_height(&artwork, ARTWORK);
        round_corners(&artwork, 14.0);

        let name = label(mtm, "");
        style(&name, unsafe { NSFontTextStyleTitle1 }, true);
        let title = label(mtm, "");
        style(&title, unsafe { NSFontTextStyleTitle3 }, false);
        let subtitle = label(mtm, "");
        secondary(&subtitle);
        for text in [&name, &title, &subtitle] {
            text.setAlignment(NSTextAlignment::Center);
            text.widthAnchor()
                .constraintLessThanOrEqualToConstant(460.0)
                .setActive(true);
        }
        // Keep the space of missing lines, so that the buttons stay in place.
        set_height(&title, 20.0);
        set_height(&subtitle, 17.0);

        let previous = icon_button(mtm, "backward.end.fill", 18.0, || {
            app().engine.send(Command::Previous)
        });
        describe(&previous, &texts.tr("previous-station"));
        let play = icon_button(mtm, "play.circle.fill", 52.0, || {
            app().engine.send(Command::Toggle)
        });
        play.setContentTintColor(Some(&orange()));
        let next = icon_button(mtm, "forward.end.fill", 18.0, || {
            app().engine.send(Command::Next)
        });
        describe(&next, &texts.tr("next-station"));
        let heart = icon_button(mtm, "heart", 18.0, || {
            let engine = &app().engine;
            let state = engine.state();
            if let Some(id) = state.station {
                engine.send(Command::Favourite(id, !state.is_favourite(id)));
            }
        });
        // An empty space opposite the heart keeps the play button in the middle.
        let balance = NSView::new(mtm);
        for view in [&*previous as &NSView, &next, &heart, &balance] {
            set_width(view, 32.0);
        }
        set_width(&play, 60.0);
        let controls = row(mtm, &[&balance, &previous, &play, &next, &heart], 14.0);
        controls.setIdentifier(Some(&ns(PLAYBACK)));

        let sound = Sound::new(mtm, texts);
        set_width(&sound.volume, 210.0);

        let details: Vec<_> = (0..4)
            .map(|_| {
                let (key, value) = (label(mtm, ""), label(mtm, ""));
                style(&key, unsafe { NSFontTextStyleSubheadline }, false);
                secondary(&key);
                (key, value)
            })
            .collect();
        let pairs: Vec<_> = details
            .iter()
            .map(|(k, v)| column(mtm, &[k, v], 2.0, NSLayoutAttribute::CenterX))
            .collect();
        let pairs: Vec<&NSView> = pairs.iter().map(|p| &***p as &NSView).collect();
        let facts = row(mtm, &pairs, 34.0);

        let view = column(
            mtm,
            &[
                &artwork,
                &name,
                &title,
                &subtitle,
                &controls,
                &sound.view,
                &facts,
            ],
            6.0,
            NSLayoutAttribute::CenterX,
        );
        view.setCustomSpacing_afterView(18.0, &artwork);
        view.setCustomSpacing_afterView(24.0, &subtitle);
        view.setCustomSpacing_afterView(20.0, &controls);
        view.setCustomSpacing_afterView(22.0, &sound.view);
        Self {
            view,
            artwork,
            shown: RefCell::default(),
            menu: Cell::default(),
            name,
            title,
            subtitle,
            buttons: [previous, play, next, heart],
            sound,
            details,
        }
    }

    fn update(&self, state: &State, texts: &Translator) {
        let player = ui::player(state, texts);
        set_text(&self.name, &player.name);
        set_text(&self.title, &player.title);
        set_text(&self.subtitle, &player.subtitle);
        self.title.setToolTip(Some(&ns(&player.title)));

        let [_, play, _, heart] = &self.buttons;
        for button in &self.buttons {
            button.setEnabled(state.current().is_some());
        }
        update_play_button(play, player.on, 52.0, texts);
        heart.setImage(
            symbol(
                if player.favourite {
                    "heart.fill"
                } else {
                    "heart"
                },
                18.0,
            )
            .as_deref(),
        );
        heart.setContentTintColor(player.favourite.then(orange).as_deref());
        describe(heart, &ui::favourite_label(player.favourite, texts));

        self.sound.update(state, texts);

        for (n, (key, value)) in self.details.iter().enumerate() {
            let (k, v) = player.details.get(n).cloned().unwrap_or_default();
            set_text(key, &k);
            set_text(value, &v);
        }

        let station = state.current();
        let shown = match (state.artwork(), station) {
            (Some(image), _) => format!("image {}", image.id),
            (None, Some(s)) => format!("station {} {}", s.id, s.name),
            (None, None) => "none".into(),
        };
        if *self.shown.borrow() != shown {
            *self.shown.borrow_mut() = shown;
            let image = state
                .artwork()
                .and_then(|i| picture(&i.data))
                .map(|i| tile::rounded(i, ARTWORK, 14.0))
                .or_else(|| station.map(|s| tile::station(state, s, ARTWORK)));
            self.artwork.setImage(image.as_deref());
        }
        // A right click offers the same as in the lists.
        let menu = station.map(|s| {
            (
                s.id,
                player.favourite,
                state.logo_sources.get(&s.id).copied(),
            )
        });
        if self.menu.replace(menu) != menu {
            let menu = station.map(|s| pictures::station_menu(s.id));
            unsafe { self.artwork.setMenu(menu.as_deref()) };
        }
    }
}

struct NoticeView {
    view: Retained<NSStackView>,
    icon: Retained<NSImageView>,
    title: Retained<NSTextField>,
    text: Retained<NSTextField>,
    progress: Retained<NSProgressIndicator>,
    button: Retained<NSButton>,
    action: RefCell<Option<Action>>,
}

impl NoticeView {
    fn new(mtm: MainThreadMarker) -> Self {
        let icon = NSImageView::new(mtm);
        icon.setContentTintColor(Some(&orange()));
        let title = label(mtm, "");
        style(&title, unsafe { NSFontTextStyleTitle2 }, true);
        let text = paragraph(mtm, "", 380.0);
        secondary(&text);
        text.setAlignment(NSTextAlignment::Center);
        let progress = NSProgressIndicator::new(mtm);
        progress.setIndeterminate(false);
        progress.setMaxValue(1.0);
        set_width(&progress, 300.0);
        let button = text_button(mtm, "", || app().main().notice.run());
        button.setControlSize(NSControlSize::Large);
        button.setKeyEquivalent(&ns("\r"));
        let view = column(
            mtm,
            &[&icon, &title, &text, &progress, &button],
            10.0,
            NSLayoutAttribute::CenterX,
        );
        view.setCustomSpacing_afterView(18.0, &icon);
        view.setCustomSpacing_afterView(20.0, &text);
        view.setCustomSpacing_afterView(18.0, &progress);
        Self {
            view,
            icon,
            title,
            text,
            progress,
            button,
            action: RefCell::default(),
        }
    }

    fn update(&self, notice: ui::Notice) {
        let name = match notice.symbol {
            Symbol::Welcome => "antenna.radiowaves.left.and.right",
            Symbol::Search => "magnifyingglass",
            Symbol::Receiver => "cable.connector",
            Symbol::Warning => "exclamationmark.triangle",
        };
        self.icon.setImage(symbol(name, 44.0).as_deref());
        set_text(&self.title, &notice.title);
        set_text(&self.text, &notice.text);
        self.progress.setHidden(notice.progress.is_none());
        self.progress
            .setDoubleValue(notice.progress.unwrap_or_default());
        self.button.setHidden(notice.button.is_none());
        let (title, action) = notice.button.unzip();
        self.button.setTitle(&ns(&title.unwrap_or_default()));
        *self.action.borrow_mut() = action;
    }

    fn run(&self) {
        let action = self.action.borrow().clone();
        match action {
            Some(Action::Send(command)) => app().engine.send(command),
            // These two never happen on macOS.
            Some(Action::InstallDriver | Action::AllowAccess) | None => {}
        }
    }
}

struct SignalView {
    view: Retained<NSStackView>,
    meter: Retained<NSLevelIndicator>,
    title: Retained<NSTextField>,
    text: Retained<NSTextField>,
    rows: Vec<(Retained<NSTextField>, Retained<NSTextField>)>,
}

impl SignalView {
    fn new(mtm: MainThreadMarker) -> Self {
        let title = label(mtm, "");
        style(&title, unsafe { NSFontTextStyleTitle1 }, true);
        let text = paragraph(mtm, "", 400.0);
        secondary(&text);
        text.setAlignment(NSTextAlignment::Center);
        let meter = NSLevelIndicator::new(mtm);
        meter.setLevelIndicatorStyle(NSLevelIndicatorStyle::ContinuousCapacity);
        meter.setMaxValue(1.0);
        set_width(&meter, 340.0);
        set_height(&meter, 18.0);

        let rows: Vec<_> = (0..8)
            .map(|_| {
                let (key, value) = (label(mtm, ""), label(mtm, ""));
                secondary(&key);
                (key, value)
            })
            .collect();
        let grid = NSGridView::gridViewWithNumberOfColumns_rows(2, 0, mtm);
        for (key, value) in &rows {
            grid.addRowWithViews(&NSArray::from_slice(&[key as &NSView, value as &NSView]));
        }
        grid.setRowSpacing(7.0);
        grid.setColumnSpacing(24.0);
        grid.columnAtIndex(0)
            .setXPlacement(NSGridCellPlacement::Trailing);
        let view = column(
            mtm,
            &[&title, &text, &meter, &grid],
            10.0,
            NSLayoutAttribute::CenterX,
        );
        view.setCustomSpacing_afterView(20.0, &text);
        view.setCustomSpacing_afterView(30.0, &meter);
        Self {
            view,
            meter,
            title,
            text,
            rows,
        }
    }

    fn update(&self, state: &State, texts: &Translator) {
        let reception = ui::reception(state, texts);
        set_text(&self.title, &reception.title);
        set_text(&self.text, &reception.text);
        self.meter.setDoubleValue(reception.meter);
        let colour = match reception.quality {
            Quality::Good => teal(),
            Quality::Fair => NSColor::systemYellowColor(),
            Quality::Poor | Quality::None => NSColor::systemRedColor(),
        };
        self.meter.setFillColor(Some(&colour));
        for ((key, value), (k, v)) in self.rows.iter().zip(&reception.details) {
            set_text(key, k);
            set_text(value, v);
        }
    }
}
