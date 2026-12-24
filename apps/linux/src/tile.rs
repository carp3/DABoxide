//! A station's picture: its logo or a slide, or else a coloured tile with initials.

use daboxide_core::{Image, State, StationInfo, Tile};
use gtk::prelude::*;
use gtk::{gdk, glib, pango};
use std::cell::RefCell;

pub struct Picture {
    pub view: gtk::Stack,
    image: gtk::Image,
    initials: gtk::Label,
    /// What it shows, to change it only when needed.
    shown: RefCell<Option<String>>,
    colour: RefCell<String>,
}

pub fn texture(image: &Image) -> Option<gdk::Texture> {
    gdk::Texture::from_bytes(&glib::Bytes::from(&image.data)).ok()
}

/// The style class for a tile of this colour. See [`styles`].
fn class([r, g, b]: [u8; 3]) -> String {
    format!("tile-{r:02x}{g:02x}{b:02x}")
}

/// Style rules for all tile colours.
pub fn styles() -> String {
    Tile::COLOURS
        .iter()
        .map(|&c| {
            format!(
                ".{} {{ background: rgb({}, {}, {}); }}\n",
                class(c),
                c[0],
                c[1],
                c[2]
            )
        })
        .collect()
}

impl Picture {
    pub fn new(size: i32) -> Self {
        let image = gtk::Image::builder().pixel_size(size).build();
        let initials = gtk::Label::builder().css_classes(["tile"]).build();
        initials.add_css_class(if size > 100 { "large" } else { "small" });
        let view = gtk::Stack::builder()
            .width_request(size)
            .height_request(size)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .overflow(gtk::Overflow::Hidden)
            .css_classes(["tile"])
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build();
        if size > 100 {
            view.add_css_class("large");
        }
        view.add_child(&initials);
        view.add_child(&image);
        Self {
            view,
            image,
            initials,
            shown: RefCell::default(),
            colour: RefCell::default(),
        }
    }

    /// Shows an image, or the station's initials without one.
    pub fn update(&self, image: Option<&Image>, station: Option<&StationInfo>) {
        let key = match (image, station) {
            (Some(image), _) => format!("image {}", image.id),
            (None, Some(s)) => format!("station {} {}", s.id, s.name),
            (None, None) => String::new(),
        };
        if self.shown.borrow().as_ref() == Some(&key) {
            return;
        }
        *self.shown.borrow_mut() = Some(key);
        if let Some(texture) = image.and_then(texture) {
            self.image.set_paintable(Some(&texture));
            self.view.set_visible_child(&self.image);
            return;
        }
        self.view.set_visible_child(&self.initials);
        let old = self.colour.take();
        if !old.is_empty() {
            self.initials.remove_css_class(&old);
        }
        let Some(tile) = station.map(StationInfo::tile) else {
            self.initials.set_label("");
            return;
        };
        self.initials.set_label(&tile.initials);
        // Three digits need a little less room each.
        let attributes = pango::AttrList::new();
        if tile.initials.chars().count() > 2 {
            attributes.insert(pango::AttrFloat::new_scale(0.75));
        }
        self.initials.set_attributes(Some(&attributes));
        let colour = class(tile.colour);
        self.initials.add_css_class(&colour);
        *self.colour.borrow_mut() = colour;
    }

    pub fn update_logo(&self, state: &State, station: &StationInfo) {
        let logo = state.logos.get(&station.id);
        self.update(logo.map(AsRef::as_ref), Some(station));
    }
}
