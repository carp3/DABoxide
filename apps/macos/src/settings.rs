//! The settings window. Changes apply at once.

use crate::app::app;
use crate::kit::*;
use daboxide_core::{ReceiverChoice, State, WebStatus};
use daboxide_i18n::Translator;
use daboxide_ui as ui;
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::NSArray;
use std::cell::RefCell;
use std::sync::Arc;

pub struct Settings {
    window: Retained<NSWindow>,
    language: Retained<NSPopUpButton>,
    appearance: Retained<NSPopUpButton>,
    background: Retained<NSButton>,
    receiver: Retained<NSPopUpButton>,
    receivers: RefCell<Vec<(ReceiverChoice, String)>>,
    address: Retained<NSTextField>,
    web: Retained<NSButton>,
    port: Retained<NSTextField>,
    access: Retained<NSPopUpButton>,
    password: Retained<NSSecureTextField>,
    status: Retained<NSTextField>,
    open: Retained<NSButton>,
}

pub fn show() {
    app().settings().show();
}

fn popup(
    mtm: MainThreadMarker,
    titles: &[String],
    changed: impl Fn(usize) + 'static,
) -> Retained<NSPopUpButton> {
    let button =
        NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(mtm), rect(0.0, 0.0), false);
    fill_popup(&button, titles);
    let weak = objc2::rc::Weak::from_retained(&button);
    on_action(&button, move || {
        let chosen = weak
            .load()
            .and_then(|b| usize::try_from(b.indexOfSelectedItem()).ok());
        if let Some(chosen) = chosen {
            changed(chosen);
        }
    });
    set_width(&button, 260.0);
    button
}

/// Adds entries one by one, because AppKit's own way drops those with equal titles.
fn fill_popup(button: &NSPopUpButton, titles: &[String]) {
    button.removeAllItems();
    if let Some(menu) = button.menu() {
        for title in titles {
            menu.addItem(&plain_item(button.mtm(), title));
        }
    }
}

fn field(text: &NSTextField, placeholder: &str, width: f64, changed: impl Fn(String) + 'static) {
    text.setPlaceholderString(Some(&ns(placeholder)));
    set_width(text, width);
    if let Some(cell) = text.cell() {
        cell.setSendsActionOnEndEditing(true);
    }
    let weak = objc2::rc::Weak::new(text);
    on_action(text, move || {
        if let Some(text) = weak.load() {
            changed(text.stringValue().to_string().trim().to_owned());
        }
    });
}

fn checkbox(
    mtm: MainThreadMarker,
    title: &str,
    changed: impl Fn(bool) + 'static,
) -> Retained<NSButton> {
    let button = unsafe { NSButton::checkboxWithTitle_target_action(&ns(title), None, None, mtm) };
    let weak = objc2::rc::Weak::from_retained(&button);
    on_action(&button, move || {
        if let Some(button) = weak.load() {
            changed(button.state() == NSControlStateValueOn);
        }
    });
    button
}

impl Settings {
    pub fn new(mtm: MainThreadMarker, texts: &Translator) -> Self {
        let t = |key: &str| texts.tr(key);
        let names = |choices: &[(Option<&'static str>, String)]| -> Vec<String> {
            choices.iter().map(|c| c.1.clone()).collect()
        };
        let languages = ui::languages(texts);
        let language = popup(mtm, &names(&languages), move |n| {
            let code = languages[n].0.map(str::to_owned);
            app().change_preferences(|p| p.language = code);
        });
        let appearances = ui::appearances(texts);
        let appearance = popup(mtm, &appearances.clone().map(|a| a.1), move |n| {
            app().change_preferences(|p| p.appearance = appearances[n].0);
        });
        let background = checkbox(mtm, &t("keep-playing"), |on| {
            app().change_preferences(|p| p.quit_on_close = !on);
        });

        let receiver = popup(mtm, &[], |n| {
            let choice = app().settings().receivers.borrow().get(n).cloned();
            if let Some((choice, _)) = choice {
                app().change_preferences(|p| p.receiver = choice);
            }
        });
        let address = NSTextField::new(mtm);
        field(&address, "192.168.1.20:1234", 260.0, |text| {
            app().change_preferences(|p| p.receiver = ReceiverChoice::Network(text));
        });
        address.setToolTip(Some(&ns(&t("receiver-address-hint"))));

        let web = checkbox(mtm, &t("web-server"), |on| {
            app().change_preferences(|p| p.web.enabled = on);
        });
        let port = NSTextField::new(mtm);
        field(&port, "8642", 80.0, |text| {
            // Anything else is replaced by the current port.
            if let Some(port) = text.parse().ok().filter(|p| *p != 0) {
                app().change_preferences(|p| p.web.port = port);
            }
            app().settings().refresh();
        });
        let access = popup(
            mtm,
            &[t("web-access-local"), t("web-access-network")],
            |n| {
                app().change_preferences(|p| p.web.network = n == 1);
            },
        );
        let password = NSSecureTextField::new(mtm);
        field(&password, &t("web-password-hint"), 260.0, |text| {
            app().change_preferences(|p| p.web.password = text);
        });
        let status = paragraph(mtm, "", 260.0);
        status.setSelectable(true);
        style(&status, unsafe { NSFontTextStyleSubheadline }, false);
        let open = text_button(mtm, &t("web-open"), || {
            if let WebStatus::Running(address) = &app().engine.state().web {
                open_url(address);
            }
        });

        let empty = || NSGridCell::emptyContentView(mtm);
        let name = |key: &str| {
            NSTextField::labelWithString(&ns(&t(key)), mtm)
                .into_super()
                .into_super()
        };
        let grid = NSGridView::gridViewWithNumberOfColumns_rows(2, 0, mtm);
        let rows: [(Retained<NSView>, &NSView); 11] = [
            (name("language"), &language),
            (name("appearance"), &appearance),
            (empty(), &background),
            (name("receiver"), &receiver),
            (name("receiver-address"), &address),
            (empty(), &web),
            (name("web-port"), &port),
            (name("web-access"), &access),
            (name("web-password"), &password),
            (empty(), &status),
            (empty(), &open),
        ];
        for (n, (key, control)) in rows.iter().enumerate() {
            let line = grid.addRowWithViews(&NSArray::from_slice(&[&**key, *control]));
            // Groups: general, receiver and web server.
            if matches!(n, 3 | 5) {
                line.setTopPadding(18.0);
            }
        }
        grid.setRowSpacing(9.0);
        grid.setColumnSpacing(10.0);
        grid.setRowAlignment(NSGridRowAlignment::FirstBaseline);
        grid.columnAtIndex(0)
            .setXPlacement(NSGridCellPlacement::Trailing);

        let view = NSView::new(mtm);
        fill(&view, &grid, [22.0, 30.0, 24.0]);
        set_direction(&view, texts.language().rtl);
        let controller = NSViewController::new(mtm);
        controller.setView(&view);
        let window = NSWindow::windowWithContentViewController(&controller);
        window.setStyleMask(NSWindowStyleMask::Titled | NSWindowStyleMask::Closable);
        window.setTitle(&ns(&t("nav-settings")));
        unsafe { window.setReleasedWhenClosed(false) };
        window.center();
        Self {
            window,
            language,
            appearance,
            background,
            receiver,
            receivers: RefCell::default(),
            address,
            web,
            port,
            access,
            password,
            status,
            open,
        }
    }

    pub fn show(&self) {
        self.refresh();
        self.window.makeKeyAndOrderFront(None);
        // Do not start in the port field, where a stray key would change it.
        self.window.makeFirstResponder(None);
        app().activate();
    }

    pub fn is_visible(&self) -> bool {
        self.window.isVisible()
    }

    pub fn close(&self) {
        self.window.orderOut(None);
    }

    fn refresh(&self) {
        let app = app();
        self.update(&app.engine.state(), &app.texts());
    }

    pub fn update(&self, state: &Arc<State>, texts: &Translator) {
        let p = &state.preferences;
        let select = |button: &NSPopUpButton, n: Option<usize>| {
            button.selectItemAtIndex(n.unwrap_or(0) as isize);
        };
        let check = |button: &NSButton, on: bool| {
            button.setState(if on {
                NSControlStateValueOn
            } else {
                NSControlStateValueOff
            });
        };
        // Leaves a field alone while someone types in it.
        let write = |field: &NSTextField, text: &str| {
            if field.currentEditor().is_none() {
                set_text(field, text);
            }
        };
        select(
            &self.language,
            ui::languages(texts)
                .iter()
                .position(|l| l.0 == p.language.as_deref()),
        );
        select(
            &self.appearance,
            ui::appearances(texts)
                .iter()
                .position(|a| a.0 == p.appearance),
        );
        check(&self.background, !p.quit_on_close);

        let receivers = ui::receivers(state, texts);
        if *self.receivers.borrow() != receivers {
            let titles: Vec<_> = receivers.iter().map(|r| r.1.clone()).collect();
            fill_popup(&self.receiver, &titles);
            *self.receivers.borrow_mut() = receivers;
        }
        select(
            &self.receiver,
            self.receivers
                .borrow()
                .iter()
                .position(|r| r.0 == p.receiver),
        );
        let network = matches!(p.receiver, ReceiverChoice::Network(_));
        self.address.setEnabled(network);
        write(
            &self.address,
            if let ReceiverChoice::Network(a) = &p.receiver {
                a
            } else {
                ""
            },
        );

        check(&self.web, p.web.enabled);
        write(&self.port, &p.web.port.to_string());
        select(&self.access, Some(usize::from(p.web.network)));
        write(&self.password, &p.web.password);
        let (status, problem) = ui::web_status(state, texts);
        set_text(&self.status, &status);
        let colour = if problem {
            NSColor::systemRedColor()
        } else {
            NSColor::secondaryLabelColor()
        };
        self.status.setTextColor(Some(&colour));
        self.open
            .setEnabled(matches!(state.web, WebStatus::Running(_)));
    }
}
