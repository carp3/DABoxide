//! Rows for stations, used beside the player and on the page with all stations.

use crate::app::radio;
use crate::main_view::{faint, glyph, space};
use crate::pictures;
use daboxide_core::{Command, Image as Data, PictureSource, State, StationInfo};
use daboxide_i18n::Translator;
use daboxide_ui as ui;
use std::sync::Arc;
use windows_reactor::*;

/// One station in a list. It is drawn again only when something about it changes.
pub struct Row;

#[derive(Clone)]
pub struct Station {
    info: StationInfo,
    logo: Option<Arc<Data>>,
    current: bool,
    favourite: bool,
    /// The heart is always there, or else only the details.
    heart: bool,
    /// Bitrate and format as well.
    details: bool,
    /// Labels of the menu for its picture.
    choose: Option<String>,
    remove: Option<String>,
    heart_label: String,
}

impl PartialEq for Station {
    fn eq(&self, other: &Self) -> bool {
        self.info == other.info
            && self.logo.as_ref().map(|l| l.id) == other.logo.as_ref().map(|l| l.id)
            && (self.current, self.favourite) == (other.current, other.favourite)
            && (&self.choose, &self.remove) == (&other.choose, &other.remove)
            && self.heart_label == other.heart_label
    }
}

#[derive(Clone)]
pub enum Message {
    Play,
    Favourite,
    Menu(Key),
}

/// A row for the list with this name. A station can be in several lists.
pub fn row(
    list: &str,
    state: &State,
    info: &StationInfo,
    details: bool,
    texts: &Translator,
) -> KeyedView {
    let favourite = state.is_favourite(info.id);
    let (choose, remove) = ui::picture_menu(state, info.id, texts);
    let station = Station {
        info: info.clone(),
        logo: state.logos.get(&info.id).cloned(),
        current: state.station == Some(info.id),
        favourite,
        heart: list != "own",
        details,
        choose: choose.filter(|_| state.logo_sources.get(&info.id) != Some(&PictureSource::Logo)),
        remove,
        heart_label: ui::favourite_label(favourite, texts),
    };
    component::<Row>(format!("{list} {}", info.id), station).keyed()
}

impl Component for Row {
    type Input = Station;
    type Message = (u32, Message);

    fn create(_: &Station, _: &ComponentContext<Self>) -> Self {
        Self
    }

    fn update(&mut self, (id, message): (u32, Message), _: &ComponentContext<Self>) {
        let radio = radio();
        let command = match message {
            Message::Play => Command::Play(Some(id)),
            Message::Favourite => {
                let on = radio.engine.state().is_favourite(id);
                Command::Favourite(id, !on)
            }
            Message::Menu(key) if key.as_str() == Some("remove") => Command::Picture(id, None),
            Message::Menu(_) => return radio.choose_picture(id),
        };
        radio.engine.send(command);
    }

    fn view(&self, s: &Station, context: &mut ViewContext<Self>) -> View {
        let id = s.info.id;
        let size = if s.details { 40.0 } else { 36.0 };
        let white = Color::rgb(255, 255, 255);
        let text = |text: &str| {
            let text = TextBlock::new()
                .text(text)
                .text_trimming(TextTrimming::CharacterEllipsis);
            if s.current {
                text.foreground(white)
            } else {
                text
            }
        };
        let names = StackPanel::new()
            .vertical_alignment(VerticalAlignment::Center)
            .grid_column(1)
            .children((
                text(&s.info.name).font_weight(FontWeight::SEMI_BOLD),
                text(&s.info.ensemble)
                    .font_size(12.0)
                    .opacity(if s.current { 0.85 } else { 0.65 }),
            ));
        let details = if s.details {
            format!(
                "{} · {} kbit/s · {}",
                s.info.channel,
                s.info.bitrate,
                s.info.codec.label()
            )
        } else {
            String::new()
        };
        let content = Grid::new()
            .columns([GridLength::Auto, GridLength::STAR, GridLength::Auto])
            .column_spacing(10.0)
            .children((
                pictures::show(s.logo.as_deref(), Some(&s.info), size),
                names,
                text(&details)
                    .font_size(12.0)
                    .opacity(if s.current { 0.85 } else { 0.65 })
                    .vertical_alignment(VerticalAlignment::Center)
                    .grid_column(2),
            ));
        let mut play = Button::new()
            .style(ButtonStyle::Subtle)
            .horizontal_alignment(HorizontalAlignment::Stretch)
            .horizontal_content_alignment(HorizontalAlignment::Stretch)
            .padding(space(8.0, 6.0, if s.heart { 44.0 } else { 8.0 }, 6.0))
            .automation_name(&s.info.name)
            .on_click(context.message((id, Message::Play)))
            .content(content);
        if s.current {
            let accent = Color::rgb(0xCC, 0x52, 0x00);
            play = play.background(accent).resource_overrides(
                ResourceOverrides::new()
                    .set("SubtleFillColorSecondaryBrush", accent)
                    .set("SubtleFillColorTertiaryBrush", accent)
                    .set("ButtonBackgroundPointerOver", Color::rgb(0xB8, 0x4A, 0x00))
                    .set("ButtonBackgroundPressed", Color::rgb(0xA8, 0x43, 0x00)),
            );
        }
        let mut children: Vec<View> = vec![play.into()];
        if s.heart {
            let symbol = if s.favourite {
                glyph::HEART_FILLED
            } else {
                glyph::HEART
            };
            let mut icon = FontIcon::new().glyph(symbol).font_size(15.0);
            if s.current {
                icon = icon.foreground(white);
            } else if s.favourite {
                icon = icon.foreground(ThemeBrush::Accent);
            }
            let heart = Button::new()
                .style(ButtonStyle::Subtle)
                .width(34.0)
                .height(34.0)
                .padding(0.0)
                .margin(space(0.0, 0.0, 5.0, 0.0))
                .horizontal_alignment(HorizontalAlignment::Right)
                .vertical_alignment(VerticalAlignment::Center)
                .automation_name(&s.heart_label)
                .on_click(context.message((id, Message::Favourite)))
                .content(icon)
                .tooltip(&s.heart_label);
            children.push(heart);
        }
        let row = Grid::new().children(children);
        let mut menu = Vec::new();
        menu.extend(
            s.choose
                .iter()
                .map(|l| MenuItem::item("choose", l.as_str())),
        );
        menu.extend(
            s.remove
                .iter()
                .map(|l| MenuItem::item("remove", l.as_str())),
        );
        if menu.is_empty() {
            return row.into();
        }
        row.menu(Menu::new(
            menu,
            context.callback(move |key| (id, Message::Menu(key))),
        ))
    }
}

/// The lists beside the player.
pub fn sidebar(state: &State, texts: &Translator) -> View {
    let [recent, own] = ui::sidebar(state);
    let heading = |key: &str| {
        TextBlock::new()
            .text(texts.tr(key))
            .font_size(12.0)
            .font_weight(FontWeight::SEMI_BOLD)
            .opacity(0.65)
            .margin(space(8.0, 12.0, 8.0, 4.0))
    };
    let mut rows = Vec::new();
    if !recent.is_empty() {
        rows.push(keyed("recent", heading("recent-stations")));
        rows.extend(recent.iter().map(|s| row("recent", state, s, false, texts)));
    }
    rows.push(keyed("own", heading("your-stations")));
    if own.is_empty() {
        let hint = faint(&texts.tr("your-stations-empty"))
            .text_wrapping(TextWrapping::Wrap)
            .margin(space(8.0, 0.0, 0.0, 0.0));
        rows.push(keyed("hint", hint));
    }
    rows.extend(own.iter().map(|s| row("own", state, s, false, texts)));
    ScrollViewer::new()
        .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
        .content(
            StackPanel::new()
                .spacing(2.0)
                .margin(8.0)
                .keyed_children(rows),
        )
        .into()
}
