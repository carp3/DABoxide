//! The main window: lists on the left, and the player or another page beside them.

use crate::app::radio;
use crate::{pictures, settings, stations, system};
use daboxide_core::{Appearance, Command, Preferences, Quality, State, StationInfo};
use daboxide_i18n::Translator;
use daboxide_ui::{self as ui, Action, Notice, Symbol};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use windows_reactor::*;

pub const RADIO: usize = 0;
const STATIONS: usize = 1;
const SIGNAL: usize = 2;
const SETTINGS: usize = 3;
const TABS: [&str; 3] = ["nav-radio", "nav-stations", "nav-signal"];

/// Characters in Windows' own symbol font.
pub mod glyph {
    pub const PLAY: &str = "\u{F5B0}";
    pub const STOP: &str = "\u{E978}";
    pub const NEXT: &str = "\u{F8AD}";
    pub const PREVIOUS: &str = "\u{F8AC}";
    pub const HEART: &str = "\u{EB51}";
    pub const HEART_FILLED: &str = "\u{EB52}";
    pub const VOLUME: &str = "\u{E767}";
    pub const MUTED: &str = "\u{E74F}";
    pub const SETTINGS: &str = "\u{E713}";
    pub const RADIO: &str = "\u{EC05}";
    pub const SEARCH: &str = "\u{E721}";
    pub const STICK: &str = "\u{E88E}";
    pub const WARNING: &str = "\u{E7BA}";
}

/// What the window shows.
#[derive(Clone)]
pub struct Shown {
    pub state: Arc<State>,
    pub texts: Rc<Translator>,
}

impl PartialEq for Shown {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.state, &other.state) && Rc::ptr_eq(&self.texts, &other.texts)
    }
}

/// A text that takes effect once the person stops typing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    Address,
    Password,
    Port,
}

pub type Change = Rc<dyn Fn(&mut Preferences)>;

#[derive(Clone)]
pub enum Message {
    Window(isize),
    Close,
    Tab(usize),
    Send(Command),
    Volume(f64),
    VolumeSettled(u64),
    Search(Rc<str>),
    Act(Action),
    Change(Change),
    Typed(Field, String),
    Commit(Field),
    Guide(bool),
    OpenZadig,
    OpenPage,
    Open(String),
    Placed(WindowPlacement),
}

pub struct Main {
    tab: usize,
    search: Rc<str>,
    /// The slider while someone moves it, because the radio answers a little later.
    volume: Option<f64>,
    moves: u64,
    drafts: BTreeMap<Field, String>,
    timers: BTreeMap<Field, ComponentTimer>,
    settle: Option<ComponentTimer>,
    guide: bool,
    place: Option<WindowPlacement>,
}

impl Drop for Main {
    fn drop(&mut self) {
        radio().closed();
    }
}

/// Room on the left, top, right and bottom.
pub fn space(left: f64, top: f64, right: f64, bottom: f64) -> Thickness {
    Thickness {
        left,
        top,
        right,
        bottom,
    }
}

pub fn faint(text: &str) -> TextBlock {
    TextBlock::new().text(text).font_size(12.0).opacity(0.65)
}

fn icon_button(symbol: &str, size: f64, label: &str) -> Button {
    Button::new()
        .style(ButtonStyle::Subtle)
        .width(40.0)
        .height(40.0)
        .padding(0.0)
        .vertical_alignment(VerticalAlignment::Center)
        .automation_name(label)
        .content(FontIcon::new().glyph(symbol).font_size(size))
}

fn play_button(on: bool, size: f64, texts: &Translator) -> Button {
    let (symbol, label) = if on {
        (glyph::STOP, "stop")
    } else {
        (glyph::PLAY, "play")
    };
    // White on orange in both themes, like the other apps.
    let white = Color::rgb(255, 255, 255);
    let accent = Color::rgb(0xCC, 0x52, 0x00);
    Button::new()
        .style(ButtonStyle::Accent)
        .width(size)
        .height(size)
        .padding(0.0)
        .vertical_alignment(VerticalAlignment::Center)
        .resource_overrides(
            ResourceOverrides::new()
                .set("ControlCornerRadius", CornerRadius::uniform(size / 2.0))
                .set("AccentButtonBackground", accent)
                .set(
                    "AccentButtonBackgroundPointerOver",
                    Color::rgb(0xB8, 0x4A, 0),
                )
                .set("AccentButtonBackgroundPressed", Color::rgb(0xA8, 0x43, 0))
                .set("AccentButtonForeground", white)
                .set("AccentButtonForegroundPointerOver", white)
                .set("AccentButtonForegroundPressed", white),
        )
        .automation_name(texts.tr(label))
        .content(
            FontIcon::new()
                .glyph(symbol)
                .font_size((size * 0.36).round())
                .foreground(white),
        )
}

impl Component for Main {
    type Input = Shown;
    type Message = Message;

    fn create(_: &Shown, context: &ComponentContext<Self>) -> Self {
        let radio = radio();
        radio.opened(context.sender());
        let _ = context.run_window(|window| Message::Window(window.as_raw() as isize));
        Self {
            tab: radio.tab.get(),
            search: "".into(),
            volume: None,
            moves: 0,
            drafts: BTreeMap::new(),
            timers: BTreeMap::new(),
            settle: None,
            guide: false,
            place: radio.place(),
        }
    }

    fn update(&mut self, message: Message, context: &ComponentContext<Self>) {
        let radio = radio();
        match message {
            Message::Window(window) => {
                radio.window.set(window);
                system::set_icon(window);
            }
            Message::Close => {
                let _ = context.close_window();
            }
            Message::Tab(tab) => {
                self.tab = tab;
                radio.tab.set(tab);
            }
            Message::Send(command) => radio.engine.send(command),
            Message::Volume(volume) => {
                self.volume = Some(volume);
                self.moves += 1;
                radio.engine.send(Command::Volume(volume.round() as u8));
                let done = Message::VolumeSettled(self.moves);
                self.settle = Some(context.set_local_timeout(Duration::from_millis(600), {
                    let Message::VolumeSettled(moves) = done else {
                        unreachable!()
                    };
                    move || Message::VolumeSettled(moves)
                }));
            }
            Message::VolumeSettled(moves) if moves == self.moves => self.volume = None,
            Message::VolumeSettled(_) => {}
            Message::Search(text) => self.search = text,
            Message::Act(Action::Send(command)) => radio.engine.send(command),
            Message::Act(_) => system::install_driver(&radio.helper),
            Message::Change(change) => radio.change_preferences(|p| change(p)),
            Message::Typed(field, text) => {
                self.drafts.insert(field, text);
                let timer = context
                    .set_local_timeout(Duration::from_millis(900), move || Message::Commit(field));
                self.timers.insert(field, timer);
            }
            Message::Commit(field) => {
                self.timers.remove(&field);
                if let Some(text) = self.drafts.remove(&field) {
                    settings::commit(field, &text);
                }
            }
            Message::Guide(open) => self.guide = open,
            Message::OpenZadig => {
                self.guide = false;
                system::open(ui::ZADIG_URL);
            }
            Message::OpenPage => radio.open_page(),
            Message::Open(address) => system::open(&address),
            Message::Placed(place) => radio.save_place(place),
        }
    }

    fn view(&self, shown: &Shown, context: &mut ViewContext<Self>) -> View {
        let (state, texts) = (&*shown.state, &*shown.texts);
        let mut visuals = WindowVisuals::new()
            .backdrop(SystemBackdrop::Mica)
            .constraints(WindowConstraints {
                min_width: Some(760.0),
                min_height: Some(560.0),
                ..WindowConstraints::default()
            })
            .theme(match state.preferences.appearance {
                Appearance::System => WindowTheme::System,
                Appearance::Light => WindowTheme::Light,
                Appearance::Dark => WindowTheme::Dark,
            });
        visuals = match self.place {
            Some(place) => visuals.initial_placement(place),
            None => visuals.client_size(900.0, 640.0),
        };
        context.window_visuals(visuals);
        context.window_title("DABoxide");
        context.on_window_placement(context.callback(Message::Placed));

        let page = match self.tab {
            STATIONS => self.stations(state, texts, context),
            SIGNAL => signal(state, texts),
            SETTINGS => settings::page(state, texts, &self.drafts, context),
            _ => self.radio(state, texts, context),
        };
        let mut side = vec![stations::sidebar(state, texts)];
        if self.tab != RADIO {
            side.push(self.mini_player(state, texts, context));
        }
        let content = Grid::new()
            .rows([GridLength::Auto, GridLength::STAR])
            .children((
                self.title_bar(texts, context),
                Grid::new()
                    .grid_row(1)
                    .columns([GridLength::Pixel(256.0), GridLength::STAR])
                    .children((
                        Grid::new()
                            .rows([GridLength::STAR, GridLength::Auto])
                            .children(side),
                        Border::new()
                            .grid_column(1)
                            .background(ThemeBrush::CardBackground)
                            .border_brush(ThemeBrush::CardStroke)
                            .border_thickness(space(1.0, 1.0, 0.0, 0.0))
                            .corner_radius(CornerRadius::new(8.0, 0.0, 0.0, 0.0))
                            .content(
                                Grid::new()
                                    .rows([GridLength::STAR, GridLength::Auto])
                                    .children((page, status(state, texts))),
                            ),
                    )),
            ));
        content.content_dialog(self.guide(texts, context))
    }
}

impl Main {
    fn title_bar(&self, texts: &Translator, context: &ViewContext<Self>) -> View {
        let names = TABS.map(|key| texts.tr(key));
        let items: Vec<View> = names
            .iter()
            .enumerate()
            .map(|(n, name)| {
                SelectorBarItem::new()
                    .text(name)
                    .is_selected(self.tab == n)
                    .into()
            })
            .collect();
        let tabs = SelectorBar::new()
            .horizontal_alignment(HorizontalAlignment::Center)
            .on_selected_text_changed(context.callback(move |text: Option<Rc<str>>| {
                let tab = text.and_then(|t| names.iter().position(|n| **n == *t));
                tab.map_or(Message::Guide(false), Message::Tab)
            }))
            .items(items);
        let label = texts.tr("nav-settings");
        let settings = icon_button(glyph::SETTINGS, 16.0, &label)
            .on_click(context.message(Message::Tab(SETTINGS)))
            .tooltip(&label);
        TitleBar::new()
            .preferred_height(WindowTitleBarHeight::Tall)
            .title("DABoxide")
            .content(tabs)
            .right_header(settings)
            .into()
    }

    fn volume(&self, state: &State, texts: &Translator, context: &ViewContext<Self>) -> View {
        let (symbol, label) = if state.muted {
            (glyph::MUTED, "unmute")
        } else {
            (glyph::VOLUME, "mute")
        };
        let label = texts.tr(label);
        Grid::new()
            .columns([GridLength::Auto, GridLength::STAR])
            .column_spacing(6.0)
            .children((
                icon_button(symbol, 16.0, &label)
                    .on_click(context.message(Message::Send(Command::Mute(!state.muted))))
                    .tooltip(&label),
                Slider::new()
                    .grid_column(1)
                    .vertical_alignment(VerticalAlignment::Center)
                    .maximum(100.0)
                    .value(self.volume.unwrap_or_else(|| state.volume.into()))
                    .automation_name(texts.tr("volume"))
                    .on_value_changed(context.callback(Message::Volume)),
            ))
            .into()
    }

    fn radio(&self, state: &State, texts: &Translator, context: &ViewContext<Self>) -> View {
        if let Some(shown) = ui::notice(state, texts) {
            return notice(shown, context);
        }
        let player = ui::player(state, texts);
        let station = state.current();
        let centred = |text: &str, size: f64| {
            TextBlock::new()
                .text(text)
                .font_size(size)
                .text_alignment(TextAlignment::Center)
                .horizontal_alignment(HorizontalAlignment::Center)
                .text_trimming(TextTrimming::CharacterEllipsis)
        };
        let step = |symbol, key: &str, command| {
            let label = texts.tr(key);
            icon_button(symbol, 18.0, &label)
                .on_click(context.message(Message::Send(command)))
                .tooltip(&label)
        };
        let heart = station.map_or(TextBlock::new().width(40.0).into(), |station| {
            let label = ui::favourite_label(player.favourite, texts);
            let (symbol, wanted) = (
                if player.favourite {
                    glyph::HEART_FILLED
                } else {
                    glyph::HEART
                },
                !player.favourite,
            );
            icon_button(symbol, 18.0, &label)
                .on_click(context.message(Message::Send(Command::Favourite(station.id, wanted))))
                .tooltip(&label)
        });
        let controls = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .horizontal_alignment(HorizontalAlignment::Center)
            .spacing(14.0)
            .margin(space(0.0, 18.0, 0.0, 0.0))
            .children((
                // Keeps the big button in the middle.
                Border::new().width(40.0),
                step(glyph::PREVIOUS, "previous-station", Command::Previous),
                play_button(player.on, 60.0, texts)
                    .on_click(context.message(Message::Send(Command::Toggle))),
                step(glyph::NEXT, "next-station", Command::Next),
                heart,
            ));
        // Time runs to the right on such buttons, in all languages.
        let controls = RelativePanel::new()
            .horizontal_alignment(HorizontalAlignment::Center)
            .children((controls,));
        let details: Vec<View> = player
            .details
            .iter()
            .map(|(label, value)| {
                StackPanel::new()
                    .children((faint(label), TextBlock::new().text(value)))
                    .into()
            })
            .collect();
        let picture = pictures::show(state.artwork().map(AsRef::as_ref), station, 240.0);
        let column = StackPanel::new()
            .width(400.0)
            .horizontal_alignment(HorizontalAlignment::Center)
            .vertical_alignment(VerticalAlignment::Center)
            .margin(16.0)
            .children((
                picture,
                centred(&player.name, 28.0)
                    .font_weight(FontWeight::SEMI_BOLD)
                    .automation_heading_level(AutomationHeadingLevel::Level1)
                    .margin(space(0.0, 18.0, 0.0, 0.0)),
                centred(&player.title, 16.0)
                    .height(24.0)
                    .automation_live_setting(AutomationLiveSetting::Polite),
                centred(&player.subtitle, 14.0).height(20.0).opacity(0.65),
                controls,
                Border::new()
                    .width(250.0)
                    .margin(space(0.0, 12.0, 0.0, 14.0))
                    .content(self.volume(state, texts, context)),
                StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .horizontal_alignment(HorizontalAlignment::Center)
                    .spacing(28.0)
                    .children(details),
            ));
        ScrollViewer::new().content(column).into()
    }

    /// The player in short, on all pages but the first.
    fn mini_player(&self, state: &State, texts: &Translator, context: &ViewContext<Self>) -> View {
        let player = ui::player(state, texts);
        let line = |text: &str| {
            TextBlock::new()
                .text(text)
                .text_trimming(TextTrimming::CharacterEllipsis)
        };
        let label = texts.tr("nav-radio");
        let station = Button::new()
            .style(ButtonStyle::Subtle)
            .horizontal_alignment(HorizontalAlignment::Stretch)
            .horizontal_content_alignment(HorizontalAlignment::Stretch)
            .padding(4.0)
            .automation_name(&player.name)
            .automation_help_text(&label)
            .on_click(context.message(Message::Tab(RADIO)))
            .content(
                Grid::new()
                    .columns([GridLength::Auto, GridLength::STAR])
                    .column_spacing(10.0)
                    .children((
                        state.current().map_or_else(
                            || pictures::show(None, None, 44.0),
                            |s: &StationInfo| pictures::logo(state, s, 44.0),
                        ),
                        StackPanel::new()
                            .grid_column(1)
                            .vertical_alignment(VerticalAlignment::Center)
                            .children((
                                line(&player.name).font_weight(FontWeight::SEMI_BOLD),
                                line(&player.title).font_size(12.0).opacity(0.65),
                            )),
                    )),
            );
        Border::new()
            .grid_row(1)
            .border_brush(ThemeBrush::CardStroke)
            .border_thickness(space(0.0, 1.0, 0.0, 0.0))
            .padding(space(8.0, 8.0, 12.0, 6.0))
            .content(
                StackPanel::new().spacing(2.0).children((
                    Grid::new()
                        .columns([GridLength::STAR, GridLength::Auto])
                        .column_spacing(8.0)
                        .children((
                            station,
                            Border::new().grid_column(1).content(
                                play_button(player.on, 38.0, texts)
                                    .on_click(context.message(Message::Send(Command::Toggle))),
                            ),
                        )),
                    self.volume(state, texts, context),
                )),
            )
            .into()
    }

    fn stations(&self, state: &State, texts: &Translator, context: &ViewContext<Self>) -> View {
        let found = ui::search(&state.stations, &self.search);
        let status = ui::list_status(state, found.len(), &self.search, texts);
        let rows = found
            .iter()
            .map(|s| stations::row("all", state, s, true, texts))
            .collect::<Vec<_>>();
        let (label, command) = if state.scan.is_some() {
            ("scan-cancel", Command::CancelScan)
        } else if state.stations.is_empty() {
            ("scan-start", Command::Scan)
        } else {
            ("scan-again", Command::Scan)
        };
        let mut progress = ProgressBar::new()
            .grid_row(1)
            .margin(space(20.0, 0.0, 20.0, 0.0));
        if let Some(scan) = &state.scan {
            progress = progress
                .maximum(scan.total.max(1) as f64)
                .value(scan.done as f64);
        } else {
            progress = progress.opacity(0.0);
        }
        Grid::new()
            .rows([
                GridLength::Auto,
                GridLength::Auto,
                GridLength::Auto,
                GridLength::STAR,
            ])
            .children((
                Grid::new()
                    .columns([GridLength::STAR, GridLength::Auto])
                    .column_spacing(12.0)
                    .margin(space(20.0, 16.0, 20.0, 8.0))
                    .children((
                        AutoSuggestBox::new()
                            .placeholder_text(texts.tr("search-stations"))
                            .query_icon(Icon::font(glyph::SEARCH))
                            .text(&*self.search)
                            .on_text_changed(context.callback(Message::Search)),
                        Button::new()
                            .grid_column(1)
                            .on_click(context.message(Message::Send(command)))
                            .content(texts.tr(label)),
                    )),
                progress,
                faint(&status)
                    .grid_row(2)
                    .margin(space(24.0, 4.0, 20.0, 4.0)),
                ScrollViewer::new()
                    .grid_row(3)
                    .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                    .content(
                        StackPanel::new()
                            .spacing(2.0)
                            .margin(space(16.0, 0.0, 16.0, 12.0))
                            .keyed_children(rows),
                    ),
            ))
            .into()
    }

    /// Explains how to install the driver for the stick.
    fn guide(&self, texts: &Translator, context: &ViewContext<Self>) -> ContentDialog {
        let steps: Vec<View> = ui::driver_steps(texts)
            .into_iter()
            .zip(1..)
            .map(|(step, n)| {
                Grid::new()
                    .columns([GridLength::Pixel(26.0), GridLength::STAR])
                    .children((
                        TextBlock::new()
                            .text(format!("{n}."))
                            .font_weight(FontWeight::SEMI_BOLD),
                        TextBlock::new()
                            .text(step)
                            .text_wrapping(TextWrapping::Wrap)
                            .grid_column(1),
                    ))
                    .into()
            })
            .collect();
        ContentDialog::new()
            .is_open(self.guide)
            .title(texts.tr("driver-failed"))
            .primary_button_text(texts.tr("driver-open"))
            .close_button_text(texts.tr("menu-close"))
            .default_button(ContentDialogButton::Primary)
            .on_closed(context.callback(|result| match result {
                ContentDialogResult::Primary => Message::OpenZadig,
                _ => Message::Guide(false),
            }))
            .content(StackPanel::new().spacing(12.0).children(steps))
    }
}

/// A welcome, a search or a problem in place of the player.
fn notice(shown: Notice, context: &ViewContext<Main>) -> View {
    let symbol = match shown.symbol {
        Symbol::Welcome => glyph::RADIO,
        Symbol::Search => glyph::SEARCH,
        Symbol::Receiver => glyph::STICK,
        Symbol::Warning => glyph::WARNING,
    };
    let mut children: Vec<View> = vec![
        FontIcon::new()
            .glyph(symbol)
            .font_size(52.0)
            .foreground(ThemeBrush::Accent)
            .into(),
        TextBlock::new()
            .text(&shown.title)
            .font_size(24.0)
            .font_weight(FontWeight::SEMI_BOLD)
            .text_wrapping(TextWrapping::Wrap)
            .text_alignment(TextAlignment::Center)
            .automation_live_setting(AutomationLiveSetting::Polite)
            .into(),
        TextBlock::new()
            .text(&shown.text)
            .text_wrapping(TextWrapping::Wrap)
            .text_alignment(TextAlignment::Center)
            .opacity(0.75)
            .into(),
    ];
    if let Some(progress) = shown.progress {
        children.push(ProgressBar::new().maximum(1.0).value(progress).into());
    }
    if let Some((label, action)) = shown.button {
        let mut button = Button::new()
            .horizontal_alignment(HorizontalAlignment::Center)
            .on_click(context.message(Message::Act(action)));
        if shown.progress.is_none() {
            button = button.style(ButtonStyle::Accent);
        }
        children.push(button.content(label).into());
    }
    StackPanel::new()
        .width(400.0)
        .spacing(16.0)
        .horizontal_alignment(HorizontalAlignment::Center)
        .vertical_alignment(VerticalAlignment::Center)
        .children(children)
        .into()
}

fn signal(state: &State, texts: &Translator) -> View {
    let shown = ui::reception(state, texts);
    let good = Color::rgb(0x14, 0x8F, 0x82);
    let colour = match shown.quality {
        Quality::Good => good,
        Quality::Fair => Color::rgb(0xD9, 0x8A, 0x00),
        Quality::Poor | Quality::None => Color::rgb(0xC4, 0x2B, 0x1C),
    };
    // Twelve bars, like the strength of a mobile phone's signal.
    let bars: Vec<View> = (0..12)
        .map(|n| {
            let on = shown.meter * 12.0 > f64::from(n) + 0.25;
            Border::new()
                .width(16.0)
                .height(14.0 + 5.0 * f64::from(n))
                .corner_radius(CornerRadius::uniform(3.0))
                .vertical_alignment(VerticalAlignment::Bottom)
                .background(if on {
                    colour
                } else {
                    Color::rgb(0x80, 0x80, 0x80)
                })
                .opacity(if on { 1.0 } else { 0.22 })
                .into()
        })
        .collect();
    let rows: Vec<View> = shown
        .details
        .iter()
        .map(|(label, value)| {
            Grid::new()
                .columns([GridLength::STAR, GridLength::Auto])
                .children((
                    TextBlock::new().text(label).opacity(0.65),
                    TextBlock::new().text(value).grid_column(1),
                ))
                .into()
        })
        .collect();
    ScrollViewer::new()
        .content(
            StackPanel::new()
                .width(420.0)
                .margin(24.0)
                .spacing(14.0)
                .horizontal_alignment(HorizontalAlignment::Center)
                .vertical_alignment(VerticalAlignment::Center)
                .children((
                    StackPanel::new()
                        .orientation(Orientation::Horizontal)
                        .spacing(7.0)
                        .height(74.0)
                        .horizontal_alignment(HorizontalAlignment::Center)
                        .children(bars),
                    TextBlock::new()
                        .text(&shown.title)
                        .font_size(24.0)
                        .font_weight(FontWeight::SEMI_BOLD)
                        .horizontal_alignment(HorizontalAlignment::Center)
                        .automation_live_setting(AutomationLiveSetting::Polite),
                    TextBlock::new()
                        .text(&shown.text)
                        .text_wrapping(TextWrapping::Wrap)
                        .text_alignment(TextAlignment::Center)
                        .opacity(0.75),
                    settings::card(StackPanel::new().spacing(9.0).children(rows).into()),
                )),
        )
        .into()
}

fn status(state: &State, texts: &Translator) -> View {
    let (connected, receiver, reception) = ui::status_line(state, texts);
    let dot = if connected {
        Color::rgb(0x14, 0x8F, 0x82)
    } else {
        Color::rgb(0x8A, 0x8A, 0x8A)
    };
    Border::new()
        .grid_row(1)
        .border_brush(ThemeBrush::CardStroke)
        .border_thickness(space(0.0, 1.0, 0.0, 0.0))
        .padding(space(16.0, 7.0, 16.0, 8.0))
        .content(
            Grid::new()
                .columns([GridLength::Auto, GridLength::STAR, GridLength::Auto])
                .column_spacing(8.0)
                .children((
                    Ellipse::new()
                        .width(8.0)
                        .height(8.0)
                        .fill(dot)
                        .vertical_alignment(VerticalAlignment::Center),
                    faint(&receiver)
                        .grid_column(1)
                        .text_trimming(TextTrimming::CharacterEllipsis),
                    faint(&reception).grid_column(2),
                )),
        )
        .into()
}
