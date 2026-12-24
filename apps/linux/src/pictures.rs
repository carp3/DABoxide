//! The menu for a station's picture, and choosing one.

use crate::app::app;
use daboxide_core::{Command, Image};
use daboxide_ui as ui;
use gtk::gdk_pixbuf::{InterpType, Pixbuf};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};

/// Opens a menu with everything that can be done with a station, on a right click or a
/// long press. `station` names it when that happens.
pub fn add_menu(widget: &impl IsA<gtk::Widget>, station: impl Fn() -> Option<u32> + 'static) {
    let weak = widget.upcast_ref::<gtk::Widget>().downgrade();
    let open = std::rc::Rc::new(move |x: f64, y: f64| {
        if let (Some(widget), Some(station)) = (weak.upgrade(), station()) {
            show_menu(&widget, station, x, y);
        }
    });
    let click = gtk::GestureClick::builder()
        .button(gdk::BUTTON_SECONDARY)
        .build();
    let run = open.clone();
    click.connect_pressed(move |_, _, x, y| run(x, y));
    widget.add_controller(click);
    let press = gtk::GestureLongPress::builder().touch_only(true).build();
    press.connect_pressed(move |_, x, y| open(x, y));
    widget.add_controller(press);
}

fn show_menu(widget: &gtk::Widget, station: u32, x: f64, y: f64) {
    let app = app();
    let (state, texts) = (app.engine.state(), app.texts());
    let menu = gio::Menu::new();
    let section = |labels: &[(Option<String>, &str)]| {
        let section = gio::Menu::new();
        for (label, action) in labels {
            if let Some(label) = label {
                let item = gio::MenuItem::new(Some(label), None);
                item.set_action_and_target_value(Some(action), Some(&station.to_variant()));
                section.append_item(&item);
            }
        }
        menu.append_section(None, &section);
    };
    let favourite = ui::favourite_label(state.is_favourite(station), &texts);
    section(&[(Some(favourite), "app.favourite")]);
    let (choose, remove) = ui::picture_menu(&state, station, &texts);
    section(&[
        (choose, "app.picture-choose"),
        (remove, "app.picture-remove"),
    ]);
    let popover = gtk::PopoverMenu::from_model(Some(&menu));
    popover.set_parent(widget);
    popover.set_has_arrow(false);
    popover.set_halign(gtk::Align::Start);
    popover.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
    // The chosen action runs after closing.
    popover.connect_closed(|popover| {
        let popover = popover.clone();
        glib::idle_add_local_once(move || popover.unparent());
    });
    popover.popup();
}

/// Lets the listener choose an image file for a station.
pub fn choose(station: u32) {
    let app = app();
    let filter = gtk::FileFilter::new();
    filter.add_pixbuf_formats();
    let dialog = gtk::FileDialog::builder().default_filter(&filter).build();
    dialog.open(Some(&app.window), gio::Cancellable::NONE, move |file| {
        let data = file
            .ok()
            .and_then(|f| f.load_contents(gio::Cancellable::NONE).ok());
        if let Some((data, _)) = data {
            set(station, &data);
        }
    });
}

/// Gives a station the picture from a file's contents.
fn set(station: u32, data: &[u8]) {
    let app = app();
    match shrink(data) {
        Some(image) => app.engine.send(Command::Picture(station, Some(image))),
        None => app.window.error_bell(),
    }
}

/// Makes a square PNG of moderate size, whatever kind of image it was. The middle of the
/// image is used.
fn shrink(data: &[u8]) -> Option<Image> {
    const SIDE: i32 = 480;
    let stream = gio::MemoryInputStream::from_bytes(&glib::Bytes::from(data));
    let image = Pixbuf::from_stream(&stream, gio::Cancellable::NONE).ok()?;
    let image = image.apply_embedded_orientation().unwrap_or(image);
    let short = image.width().min(image.height());
    let (x, y) = ((image.width() - short) / 2, (image.height() - short) / 2);
    let square = image.new_subpixbuf(x, y, short, short);
    let image = square.scale_simple(SIDE, SIDE, InterpType::Bilinear)?;
    Image::from_file(image.save_to_bufferv("png", &[]).ok()?)
}
