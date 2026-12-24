//! A list of stations: the recent ones, the favourites, or all of them.

use crate::app::app;
use crate::tile::Picture;
use daboxide_core::{Command, State, StationInfo};
use daboxide_i18n::Translator;
use daboxide_ui as ui;
use gtk::pango::EllipsizeMode;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

struct Row {
    row: gtk::ListBoxRow,
    picture: Picture,
    heart: Option<gtk::Button>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Favourites,
    /// With a heart, to make a station a favourite.
    Recent,
    /// With channel, data rate and a heart.
    All,
}

pub struct StationList {
    pub view: gtk::ListBox,
    kind: Kind,
    rows: RefCell<Vec<Row>>,
    stations: Rc<RefCell<Vec<StationInfo>>>,
}

fn line(text: &str, classes: &[&str]) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .ellipsize(EllipsizeMode::End)
        .css_classes(classes)
        .build()
}

impl StationList {
    pub fn new(kind: Kind) -> Self {
        let detailed = kind == Kind::All;
        let view = gtk::ListBox::builder()
            .selection_mode(if detailed {
                gtk::SelectionMode::None
            } else {
                gtk::SelectionMode::Single
            })
            .css_classes([if detailed {
                "boxed-list"
            } else {
                "navigation-sidebar"
            }])
            .build();
        let stations: Rc<RefCell<Vec<StationInfo>>> = Rc::default();
        let listed = stations.clone();
        view.connect_row_activated(move |_, row| {
            let id = usize::try_from(row.index())
                .ok()
                .and_then(|n| listed.borrow().get(n).map(|s| s.id));
            if id.is_some() {
                let app = app();
                app.engine.send(Command::Play(id));
                app.main().show_player(!detailed);
            }
        });
        Self {
            view,
            kind,
            rows: RefCell::default(),
            stations,
        }
    }

    /// Shows these stations. `mark` is the one to highlight in the sidebar.
    pub fn update(
        &self,
        state: &State,
        stations: Vec<StationInfo>,
        mark: Option<u32>,
        texts: &Translator,
    ) {
        if *self.stations.borrow() != stations {
            self.view.remove_all();
            let rows: Vec<Row> = stations.iter().map(|s| self.row(s)).collect();
            for row in &rows {
                self.view.append(&row.row);
            }
            *self.rows.borrow_mut() = rows;
            *self.stations.borrow_mut() = stations;
        }
        let (rows, stations) = (self.rows.borrow(), self.stations.borrow());
        for (row, station) in rows.iter().zip(stations.iter()) {
            row.picture.update_logo(state, station);
            if let Some(heart) = &row.heart {
                show_heart(heart, state.is_favourite(station.id), texts);
            }
        }
        if self.kind != Kind::All {
            let current = stations.iter().position(|s| mark == Some(s.id));
            let row = current.map(|n| &rows[n].row);
            if self.view.selected_row().as_ref() != row {
                self.view.select_row(row);
            }
        }
    }

    fn row(&self, station: &StationInfo) -> Row {
        let picture = Picture::new(36);
        let names = gtk::Box::new(gtk::Orientation::Vertical, 1);
        names.set_valign(gtk::Align::Center);
        names.set_hexpand(true);
        names.append(&line(&station.name, &[]));
        names.append(&line(&station.ensemble, &["caption", "dim-label"]));
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        content.set_margin_top(7);
        content.set_margin_bottom(7);
        content.append(&picture.view);
        content.append(&names);
        if self.kind == Kind::All {
            content.set_margin_start(12);
            content.set_margin_end(6);
            let facts = format!("{} · {} kbit/s", station.channel, station.bitrate);
            let facts = line(&facts, &["caption", "dim-label", "numeric"]);
            facts.set_ellipsize(EllipsizeMode::None);
            content.append(&facts);
        }
        let heart = (self.kind != Kind::Favourites).then(|| {
            let heart = gtk::Button::builder()
                .valign(gtk::Align::Center)
                .css_classes(["flat", "circular"])
                .build();
            let id = station.id;
            heart.connect_clicked(move |_| {
                let engine = &app().engine;
                engine.send(Command::Favourite(id, !engine.state().is_favourite(id)));
            });
            content.append(&heart);
            heart
        });
        let row = gtk::ListBoxRow::builder().child(&content).build();
        row.update_property(&[gtk::accessible::Property::Label(&station.name)]);
        let id = station.id;
        crate::pictures::add_menu(&row, move || Some(id));
        Row {
            row,
            picture,
            heart,
        }
    }
}

/// Fills the heart of a favourite.
pub fn show_heart(button: &gtk::Button, favourite: bool, texts: &Translator) {
    button.set_icon_name(if favourite {
        "daboxide-heart-filled-symbolic"
    } else {
        "daboxide-heart-symbolic"
    });
    if favourite {
        button.add_css_class("heart-on");
    } else {
        button.remove_css_class("heart-on");
    }
    crate::window::describe(button, &ui::favourite_label(favourite, texts));
}
