//! The main window: a list of stations beside the player, all stations, the reception or
//! the settings.

use crate::app::app;
use crate::list::{Kind, StationList, show_heart};
use crate::settings::Settings;
use crate::tile::Picture;
use adw::prelude::*;
use daboxide_core::{Command, Quality, State};
use daboxide_i18n::Translator;
use daboxide_ui::{self as ui, Action, Symbol};
use gtk::{gio, glib, pango};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const TABS: [(&str, &str, &str); 3] = [
    ("radio", "nav-radio", "daboxide-radio-symbolic"),
    ("stations", "nav-stations", "view-list-symbolic"),
    ("signal", "nav-signal", "daboxide-antenna-symbolic"),
];

/// The page that has no tab.
pub const SETTINGS: &str = "settings";

pub struct MainView {
    pub root: adw::BreakpointBin,
    split: adw::NavigationSplitView,
    tabs: adw::ViewStack,
    recent: StationList,
    recent_title: gtk::Label,
    favourites: StationList,
    favourites_empty: gtk::Label,
    /// Below the sidebar, and below the page on narrow screens.
    minis: [MiniPlayer; 2],
    settings: Settings,
    radio: gtk::Stack,
    player: PlayerView,
    notice: NoticeView,
    stations: StationList,
    pub search: gtk::SearchEntry,
    count: gtk::Label,
    scan: gtk::Button,
    signal: SignalView,
    dot: gtk::Box,
    receiver: gtk::Label,
    reception: gtk::Label,
}

/// Names a control for its tooltip and for screen readers.
pub fn describe(widget: &(impl IsA<gtk::Widget> + IsA<gtk::Accessible>), text: &str) {
    if widget.tooltip_text().as_deref() != Some(text) {
        widget.set_tooltip_text(Some(text));
        widget.update_property(&[gtk::accessible::Property::Label(text)]);
    }
}

fn set_text(label: &gtk::Label, text: &str) {
    if label.label() != text {
        label.set_label(text);
    }
}

fn label(classes: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .css_classes(classes)
        .ellipsize(pango::EllipsizeMode::End)
        .build()
}

fn paragraph(classes: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .css_classes(classes)
        .wrap(true)
        .justify(gtk::Justification::Center)
        .max_width_chars(46)
        .build()
}

fn scrolled(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(child)
        .vexpand(true)
        .build()
}

impl MainView {
    pub fn new(texts: &Translator, tab: &str) -> Self {
        // Recent stations and favourites
        let heading = |key: &str| {
            gtk::Label::builder()
                .label(texts.tr(key))
                .css_classes(["heading", "dim-label", "section"])
                .xalign(0.0)
                .build()
        };
        let recent = StationList::new(Kind::Recent);
        let recent_title = heading("recent-stations");
        let favourites = StationList::new(Kind::Favourites);
        let favourites_empty = gtk::Label::builder()
            .label(texts.tr("your-stations-empty"))
            .css_classes(["dim-label"])
            .wrap(true)
            .xalign(0.0)
            .margin_start(18)
            .margin_end(18)
            .margin_top(6)
            .build();
        let side = gtk::Box::new(gtk::Orientation::Vertical, 0);
        side.append(&recent_title);
        side.append(&recent.view);
        side.append(&heading("your-stations"));
        side.append(&favourites_empty);
        side.append(&favourites.view);
        let side_view = adw::ToolbarView::builder()
            .content(&scrolled(&side))
            .build();
        side_view.add_top_bar(&adw::HeaderBar::new());
        let minis = [MiniPlayer::new(texts), MiniPlayer::new(texts)];
        side_view.add_bottom_bar(&minis[0].view);
        let sidebar = adw::NavigationPage::builder()
            .title("DABoxide")
            .child(&side_view)
            .build();

        // Radio
        let player = PlayerView::new(texts);
        let notice = NoticeView::new();
        let radio = gtk::Stack::new();
        radio.add_child(&scrolled(&player.view));
        radio.add_child(&notice.view);

        // Stations
        let stations = StationList::new(Kind::All);
        let search = gtk::SearchEntry::builder()
            .placeholder_text(texts.tr("search-stations"))
            .hexpand(true)
            .build();
        search.connect_search_changed(|_| app().update());
        let count = gtk::Label::builder()
            .css_classes(["dim-label"])
            .xalign(0.0)
            .wrap(true)
            .hexpand(true)
            .build();
        let scan = gtk::Button::with_label(&texts.tr("scan-again"));
        scan.connect_clicked(|_| app().engine.send(Command::Scan));
        let bar = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        bar.append(&count);
        bar.append(&scan);
        let list = gtk::Box::new(gtk::Orientation::Vertical, 12);
        list.set_margin_top(12);
        list.set_margin_bottom(18);
        list.set_margin_start(12);
        list.set_margin_end(12);
        list.append(&search);
        list.append(&bar);
        list.append(&stations.view);
        let list = scrolled(&adw::Clamp::builder().maximum_size(640).child(&list).build());

        // Reception
        let signal = SignalView::new();

        // Tabs
        let tabs = adw::ViewStack::new();
        let pages: [gtk::Widget; 3] = [
            radio.clone().upcast(),
            list.upcast(),
            scrolled(&signal.view).upcast(),
        ];
        for ((name, title, icon), page) in TABS.iter().zip(&pages) {
            tabs.add_titled_with_icon(page, Some(name), &texts.tr(title), icon);
        }
        // Without a title, it gets no tab.
        let settings = Settings::new(texts);
        tabs.add_named(&settings.view, Some(SETTINGS));
        tabs.set_visible_child_name(tab);
        tabs.connect_visible_child_name_notify(|_| app().update());
        let switcher = adw::ViewSwitcher::builder()
            .stack(&tabs)
            .policy(adw::ViewSwitcherPolicy::Wide)
            .build();
        let bottom_switcher = adw::ViewSwitcherBar::builder().stack(&tabs).build();

        let menu = gio::Menu::new();
        let web = gio::Menu::new();
        web.append(Some(&texts.tr("web-server")), Some("app.web-server"));
        web.append(Some(&texts.tr("web-open")), Some("app.web-open"));
        let general = gio::Menu::new();
        general.append(Some(&texts.tr("nav-settings")), Some("app.settings"));
        general.append(Some(&texts.tr("menu-about")), Some("app.about"));
        general.append(Some(&texts.tr("menu-quit")), Some("app.quit"));
        menu.append_section(None, &web);
        menu.append_section(None, &general);
        let menu = gtk::MenuButton::builder()
            .icon_name("open-menu-symbolic")
            .menu_model(&menu)
            .primary(true)
            .build();
        describe(&menu, &texts.tr("menu-main"));
        let header = adw::HeaderBar::builder().title_widget(&switcher).build();
        header.pack_end(&menu);

        // Status line
        let dot = gtk::Box::builder()
            .css_classes(["dot"])
            .valign(gtk::Align::Center)
            .build();
        let receiver = label(&["dim-label"]);
        let reception = label(&["dim-label", "numeric"]);
        reception.set_hexpand(true);
        reception.set_xalign(1.0);
        let status = gtk::Box::builder()
            .spacing(8)
            .css_classes(["statusline"])
            .build();
        status.append(&dot);
        status.append(&receiver);
        status.append(&reception);

        let content = adw::ToolbarView::builder()
            .content(&tabs)
            .bottom_bar_style(adw::ToolbarStyle::RaisedBorder)
            .build();
        content.add_top_bar(&header);
        content.add_bottom_bar(&minis[1].view);
        content.add_bottom_bar(&status);
        content.add_bottom_bar(&bottom_switcher);
        let content = adw::NavigationPage::builder()
            .title("DABoxide")
            .child(&content)
            .build();

        let split = adw::NavigationSplitView::builder()
            .sidebar(&sidebar)
            .content(&content)
            .min_sidebar_width(210.0)
            .max_sidebar_width(280.0)
            .show_content(true)
            .build();

        split.connect_collapsed_notify(|_| app().update());

        // On narrow screens, favourites get a page of their own and the tabs move down.
        let root = adw::BreakpointBin::builder()
            .child(&split)
            .width_request(340)
            .height_request(420)
            .build();
        let condition = adw::BreakpointCondition::new_length(
            adw::BreakpointConditionLengthType::MaxWidth,
            680.0,
            adw::LengthUnit::Sp,
        );
        let narrow = adw::Breakpoint::new(condition);
        narrow.add_setter(&split, "collapsed", Some(&true.to_value()));
        narrow.add_setter(&bottom_switcher, "reveal", Some(&true.to_value()));
        narrow.add_setter(&switcher, "visible", Some(&false.to_value()));
        root.add_breakpoint(narrow);

        Self {
            root,
            split,
            tabs,
            recent,
            recent_title,
            favourites,
            favourites_empty,
            minis,
            settings,
            radio,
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

    pub fn tab(&self) -> String {
        self.tabs
            .visible_child_name()
            .map_or_else(|| TABS[0].0.into(), Into::into)
    }

    pub fn show_tab(&self, name: &str) {
        self.split.set_show_content(true);
        self.tabs.set_visible_child_name(name);
    }

    /// Leaves the favourites page on narrow screens after a station was chosen there.
    pub fn show_player(&self, from_favourites: bool) {
        if from_favourites && self.split.is_collapsed() {
            self.show_tab(TABS[0].0);
        }
    }

    pub fn find(&self) {
        self.show_tab(TABS[1].0);
        self.search.grab_focus();
    }

    pub fn update(&self, state: &State, texts: &Translator) {
        let [recent, own] = ui::sidebar(state);
        self.recent_title.set_visible(!recent.is_empty());
        self.recent.view.set_visible(!recent.is_empty());
        self.favourites_empty.set_visible(own.is_empty());
        self.favourites.view.set_visible(!own.is_empty());
        // The current station can be in both lists, but one highlight is enough.
        let current = state.station;
        let (mark, other) = if current.is_some_and(|id| state.is_favourite(id)) {
            (current, None)
        } else {
            (None, current)
        };
        self.favourites.update(state, own, mark, texts);
        self.recent.update(state, recent, other, texts);

        // The radio page has everything that the mini player has.
        let tab = self.tab();
        let small = tab != TABS[0].0 && state.current().is_some();
        for (mini, show) in self.minis.iter().zip([true, self.split.is_collapsed()]) {
            mini.view.set_visible(small && show);
            mini.update(state, texts);
        }
        if tab == SETTINGS {
            self.settings.update(state, texts);
        }

        match ui::notice(state, texts) {
            Some(notice) => {
                self.notice.update(notice);
                self.radio.set_visible_child(&self.notice.view);
            }
            None => {
                self.player.update(state, texts);
                if let Some(player) = self.radio.first_child() {
                    self.radio.set_visible_child(&player);
                }
            }
        }

        let wanted = self.search.text();
        let found: Vec<_> = ui::search(&state.stations, &wanted)
            .into_iter()
            .cloned()
            .collect();
        let count = ui::list_status(state, found.len(), &wanted, texts);
        set_text(&self.count, &count);
        self.scan.set_sensitive(state.scan.is_none());
        self.stations.view.set_visible(!found.is_empty());
        self.stations.update(state, found, None, texts);

        self.signal.update(state, texts);

        let (connected, receiver, reception) = ui::status_line(state, texts);
        self.dot
            .set_css_classes(if connected { &["dot", "on"] } else { &["dot"] });
        set_text(&self.receiver, &receiver);
        set_text(&self.reception, &reception);
    }
}

/// The loudspeaker button and the volume slider.
struct Sound {
    view: gtk::Box,
    mute: gtk::Button,
    volume: gtk::Scale,
    /// The volume is being shown, not changed.
    updating: Rc<Cell<bool>>,
}

impl Sound {
    fn new(texts: &Translator) -> Self {
        let mute = icon_button("audio-volume-high-symbolic", || {
            let engine = &app().engine;
            engine.send(Command::Mute(!engine.state().muted));
        });
        let volume = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 2.0);
        describe(&volume, &texts.tr("volume"));
        let updating = Rc::new(Cell::new(false));
        let shown = updating.clone();
        volume.connect_value_changed(move |scale| {
            if !shown.get() {
                let value = scale.value().round() as u8;
                app().engine.send(Command::Volume(value));
            }
        });
        let view = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        view.append(&mute);
        view.append(&volume);
        Self {
            view,
            mute,
            volume,
            updating,
        }
    }

    fn update(&self, state: &State, texts: &Translator) {
        let (icon, name) = if state.muted {
            ("audio-volume-muted-symbolic", "unmute")
        } else {
            ("audio-volume-high-symbolic", "mute")
        };
        self.mute.set_icon_name(icon);
        describe(&self.mute, &texts.tr(name));
        let volume = if state.muted { 0 } else { state.volume };
        let dragging = self.volume.state_flags().contains(gtk::StateFlags::ACTIVE);
        if !dragging && (self.volume.value() - f64::from(volume)).abs() > 0.6 {
            self.updating.set(true);
            self.volume.set_value(volume.into());
            self.updating.set(false);
        }
    }
}

/// Shows what a button does: stop while the radio is on, and play otherwise.
fn update_play_button(button: &gtk::Button, on: bool, texts: &Translator) {
    let (icon, name) = if on {
        ("media-playback-stop-symbolic", "stop")
    } else {
        ("media-playback-start-symbolic", "play")
    };
    button.set_icon_name(icon);
    describe(button, &texts.tr(name));
}

/// The current station in the corner, for the pages without the player.
struct MiniPlayer {
    view: gtk::Box,
    logo: Picture,
    name: gtk::Label,
    text: gtk::Label,
    play: gtk::Button,
    sound: Sound,
}

impl MiniPlayer {
    fn new(texts: &Translator) -> Self {
        let logo = Picture::new(40);
        let (name, text) = (label(&["heading"]), label(&["caption", "dim-label"]));
        let lines = gtk::Box::new(gtk::Orientation::Vertical, 1);
        lines.set_valign(gtk::Align::Center);
        for line in [&name, &text] {
            line.set_xalign(0.0);
            lines.append(line);
        }
        let station = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        station.append(&logo.view);
        station.append(&lines);
        // Leads back to the player.
        let back = gtk::Button::builder()
            .child(&station)
            .hexpand(true)
            .css_classes(["flat", "mini-station"])
            .build();
        back.connect_clicked(|_| app().main().show_tab(TABS[0].0));
        describe(&back, &texts.tr("nav-radio"));
        let play = icon_button("media-playback-start-symbolic", || {
            app().engine.send(Command::Toggle);
        });
        play.set_css_classes(&["circular", "suggested-action"]);
        let top = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        top.append(&back);
        top.append(&play);
        let sound = Sound::new(texts);
        sound.volume.set_hexpand(true);
        let view = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(2)
            .css_classes(["mini"])
            .build();
        view.append(&top);
        view.append(&sound.view);
        Self {
            view,
            logo,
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
        self.logo.update_logo(state, station);
        update_play_button(&self.play, player.on, texts);
        self.sound.update(state, texts);
    }
}

struct PlayerView {
    view: gtk::Box,
    artwork: Picture,
    name: gtk::Label,
    title: gtk::Label,
    subtitle: gtk::Label,
    previous: gtk::Button,
    play: gtk::Button,
    next: gtk::Button,
    heart: gtk::Button,
    sound: Sound,
    details: Vec<(gtk::Label, gtk::Label)>,
}

fn icon_button(icon: &str, action: impl Fn() + 'static) -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name(icon)
        .valign(gtk::Align::Center)
        .css_classes(["flat", "circular", "nowplaying"])
        .build();
    button.connect_clicked(move |_| action());
    button
}

impl PlayerView {
    fn new(texts: &Translator) -> Self {
        let artwork = Picture::new(240);
        crate::pictures::add_menu(&artwork.view, || app().engine.state().station);
        let name = label(&["title-1"]);
        let title = label(&["title-4"]);
        let subtitle = label(&["dim-label"]);
        for text in [&name, &title, &subtitle] {
            text.set_max_width_chars(44);
        }

        let previous = icon_button("media-skip-backward-symbolic", || {
            app().engine.send(Command::Previous);
        });
        describe(&previous, &texts.tr("previous-station"));
        let play = icon_button("media-playback-start-symbolic", || {
            app().engine.send(Command::Toggle);
        });
        play.set_css_classes(&["circular", "suggested-action", "play"]);
        let next = icon_button("media-skip-forward-symbolic", || {
            app().engine.send(Command::Next);
        });
        describe(&next, &texts.tr("next-station"));
        let heart = icon_button("daboxide-heart-symbolic", || {
            let engine = &app().engine;
            let state = engine.state();
            if let Some(id) = state.station {
                engine.send(Command::Favourite(id, !state.is_favourite(id)));
            }
        });
        let controls = gtk::Box::new(gtk::Orientation::Horizontal, 14);
        controls.set_halign(gtk::Align::Center);
        // An empty space opposite the heart keeps the play button in the middle.
        controls.append(&gtk::Box::builder().width_request(34).build());
        // Time runs to the right on such buttons, in all languages.
        controls.set_direction(gtk::TextDirection::Ltr);
        for button in [&previous, &play, &next, &heart] {
            controls.append(button);
            button.set_direction(gtk::TextDirection::Ltr);
            if let Some(icon) = button.child() {
                icon.set_direction(gtk::TextDirection::Ltr);
            }
        }

        let sound = Sound::new(texts);
        sound.volume.set_width_request(210);
        sound.view.set_halign(gtk::Align::Center);

        let facts = gtk::Box::new(gtk::Orientation::Horizontal, 28);
        facts.set_halign(gtk::Align::Center);
        let details = (0..4)
            .map(|_| {
                let (key, value) = (label(&["caption", "dim-label"]), label(&["numeric"]));
                let pair = gtk::Box::new(gtk::Orientation::Vertical, 2);
                pair.append(&key);
                pair.append(&value);
                facts.append(&pair);
                (key, value)
            })
            .collect();

        let view = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Center)
            .halign(gtk::Align::Center)
            .spacing(6)
            .margin_top(18)
            .margin_bottom(18)
            .margin_start(12)
            .margin_end(12)
            .build();
        view.append(&artwork.view);
        name.set_margin_top(12);
        controls.set_margin_top(16);
        sound.view.set_margin_top(10);
        facts.set_margin_top(14);
        for part in [&name, &title, &subtitle] {
            view.append(part);
        }
        for part in [&controls, &sound.view, &facts] {
            view.append(part);
        }
        Self {
            view,
            artwork,
            name,
            title,
            subtitle,
            previous,
            play,
            next,
            heart,
            sound,
            details,
        }
    }

    fn update(&self, state: &State, texts: &Translator) {
        let player = ui::player(state, texts);
        set_text(&self.name, &player.name);
        set_text(&self.title, &player.title);
        set_text(&self.subtitle, &player.subtitle);
        self.title.set_tooltip_text(Some(&player.title));

        for button in [&self.previous, &self.play, &self.next, &self.heart] {
            button.set_sensitive(state.current().is_some());
        }
        update_play_button(&self.play, player.on, texts);
        show_heart(&self.heart, player.favourite, texts);

        self.sound.update(state, texts);

        for (n, (key, value)) in self.details.iter().enumerate() {
            let (k, v) = player.details.get(n).cloned().unwrap_or_default();
            set_text(key, &k);
            set_text(value, &v);
        }
        self.artwork
            .update(state.artwork().map(AsRef::as_ref), state.current());
    }
}

struct NoticeView {
    view: adw::StatusPage,
    progress: gtk::ProgressBar,
    button: gtk::Button,
    action: Rc<RefCell<Option<Action>>>,
}

impl NoticeView {
    fn new() -> Self {
        let progress = gtk::ProgressBar::builder()
            .width_request(280)
            .halign(gtk::Align::Center)
            .build();
        let button = gtk::Button::builder()
            .halign(gtk::Align::Center)
            .css_classes(["pill", "suggested-action"])
            .build();
        let action: Rc<RefCell<Option<Action>>> = Rc::default();
        let chosen = action.clone();
        button.connect_clicked(move |_| {
            let action = chosen.borrow().clone();
            match action {
                Some(Action::Send(command)) => app().engine.send(command),
                Some(Action::AllowAccess) => crate::access::allow(),
                // Only on Windows.
                Some(Action::InstallDriver) | None => {}
            }
        });
        let below = gtk::Box::new(gtk::Orientation::Vertical, 24);
        below.append(&progress);
        below.append(&button);
        let view = adw::StatusPage::builder().child(&below).build();
        Self {
            view,
            progress,
            button,
            action,
        }
    }

    fn update(&self, notice: ui::Notice) {
        let icon = match notice.symbol {
            Symbol::Welcome => "daboxide-antenna-symbolic",
            Symbol::Search => "system-search-symbolic",
            Symbol::Receiver => "daboxide-stick-symbolic",
            Symbol::Warning => "dialog-warning-symbolic",
        };
        self.view.set_icon_name(Some(icon));
        self.view
            .set_title(&glib::markup_escape_text(&notice.title));
        self.view
            .set_description(Some(&glib::markup_escape_text(&notice.text)));
        self.progress.set_visible(notice.progress.is_some());
        self.progress
            .set_fraction(notice.progress.unwrap_or_default());
        self.button.set_visible(notice.button.is_some());
        let (title, action) = notice.button.unzip();
        self.button.set_label(&title.unwrap_or_default());
        // Cancelling is not what people are encouraged to do.
        if notice.progress.is_some() {
            self.button.remove_css_class("suggested-action");
        } else {
            self.button.add_css_class("suggested-action");
        }
        *self.action.borrow_mut() = action;
    }
}

struct SignalView {
    view: gtk::Box,
    meter: gtk::LevelBar,
    title: gtk::Label,
    text: gtk::Label,
    rows: Vec<(gtk::Label, gtk::Label)>,
}

impl SignalView {
    fn new() -> Self {
        let title = label(&["title-1"]);
        let text = paragraph(&["dim-label"]);
        let meter = gtk::LevelBar::builder()
            .width_request(300)
            .halign(gtk::Align::Center)
            .margin_top(12)
            .margin_bottom(18)
            .build();
        // The colour follows the quality in words, not GTK's own thresholds.
        for offset in ["low", "high", "full"] {
            meter.remove_offset_value(Some(offset));
        }
        let grid = gtk::Grid::builder()
            .column_spacing(24)
            .row_spacing(8)
            .halign(gtk::Align::Center)
            .build();
        let rows = (0..8)
            .map(|n| {
                let (key, value) = (label(&["dim-label"]), label(&["numeric"]));
                key.set_xalign(1.0);
                value.set_xalign(0.0);
                grid.attach(&key, 0, n, 1, 1);
                grid.attach(&value, 1, n, 1, 1);
                (key, value)
            })
            .collect();
        let view = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Center)
            .halign(gtk::Align::Center)
            .spacing(8)
            .margin_top(18)
            .margin_bottom(18)
            .margin_start(12)
            .margin_end(12)
            .build();
        view.append(&title);
        view.append(&text);
        view.append(&meter);
        view.append(&grid);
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
        self.meter.set_value(reception.meter);
        let quality = match reception.quality {
            Quality::Good => "good",
            Quality::Fair => "fair",
            Quality::Poor | Quality::None => "poor",
        };
        self.meter.set_css_classes(&["reception", quality]);
        self.meter
            .update_property(&[gtk::accessible::Property::ValueText(&reception.title)]);
        for ((key, value), (k, v)) in self.rows.iter().zip(&reception.details) {
            set_text(key, k);
            set_text(value, v);
        }
    }
}
