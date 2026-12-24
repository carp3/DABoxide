//! The settings page of the main window. Changes apply at once.

use crate::app::app;
use adw::prelude::*;
use daboxide_core::{ReceiverChoice, State, WebStatus};
use daboxide_i18n::Translator;
use daboxide_ui as ui;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub struct Settings {
    pub view: adw::PreferencesPage,
    language: adw::ComboRow,
    appearance: adw::ComboRow,
    background: adw::SwitchRow,
    logos: adw::SwitchRow,
    receiver: adw::ComboRow,
    receivers: Rc<RefCell<Vec<(ReceiverChoice, String)>>>,
    address: adw::EntryRow,
    web: adw::SwitchRow,
    port: adw::SpinRow,
    access: adw::ComboRow,
    password: adw::PasswordEntryRow,
    status: gtk::Label,
    open: gtk::Button,
    /// The controls are being brought up to date, not changed by a person.
    updating: Rc<Cell<bool>>,
}

fn names(titles: &[String]) -> gtk::StringList {
    gtk::StringList::new(&titles.iter().map(String::as_str).collect::<Vec<_>>())
}

impl Settings {
    pub fn new(texts: &Translator) -> Self {
        let t = |key: &str| texts.tr(key);
        let updating = Rc::new(Cell::new(false));
        let combo = |title: &str, choices: &[String], changed: Box<dyn Fn(usize)>| {
            let row = adw::ComboRow::builder()
                .title(t(title))
                .model(&names(choices))
                .build();
            let updating = updating.clone();
            row.connect_selected_notify(move |row| {
                if !updating.get() && row.selected() != gtk::INVALID_LIST_POSITION {
                    changed(row.selected() as usize);
                }
            });
            row
        };
        let switch = |title: &str, changed: fn(bool)| {
            let row = adw::SwitchRow::builder().title(t(title)).build();
            let updating = updating.clone();
            row.connect_active_notify(move |row| {
                if !updating.get() {
                    changed(row.is_active());
                }
            });
            row
        };

        let languages = ui::languages(texts);
        let titles: Vec<String> = languages.iter().map(|l| l.1.clone()).collect();
        let change = move |n: usize| {
            let code = languages[n].0.map(str::to_owned);
            app().change_preferences(|p| p.language = code);
        };
        let language = combo("language", &titles, Box::new(change));
        let appearances = ui::appearances(texts);
        let titles = appearances.clone().map(|a| a.1);
        let change = move |n: usize| {
            app().change_preferences(|p| p.appearance = appearances[n].0);
        };
        let appearance = combo("appearance", &titles, Box::new(change));
        let background = switch("keep-playing", |on| {
            app().change_preferences(|p| p.quit_on_close = !on);
        });
        let logos = switch("online-logos", |on| {
            app().change_preferences(|p| p.online_logos = on);
        });
        logos.set_subtitle(&t("online-logos-text"));

        let receivers: Rc<RefCell<Vec<(ReceiverChoice, String)>>> = Rc::default();
        let listed = receivers.clone();
        let change = move |n: usize| {
            let choice = listed.borrow().get(n).cloned();
            if let Some((choice, _)) = choice {
                app().change_preferences(|p| p.receiver = choice);
            }
        };
        let receiver = combo("receiver", &[], Box::new(change));
        let address = adw::EntryRow::builder()
            .title(t("receiver-address"))
            .tooltip_text(t("receiver-address-hint"))
            .show_apply_button(true)
            .build();
        address.connect_apply(|row| {
            let text = row.text().trim().to_owned();
            app().change_preferences(|p| p.receiver = ReceiverChoice::Network(text));
        });

        let web = switch("web-server", |on| {
            app().change_preferences(|p| p.web.enabled = on);
        });
        let port = adw::SpinRow::with_range(1.0, 65535.0, 1.0);
        port.set_title(&t("web-port"));
        let shown = updating.clone();
        port.connect_value_notify(move |row| {
            if !shown.get() {
                let port = row.value() as u16;
                app().change_preferences(|p| p.web.port = port);
            }
        });
        let access = combo(
            "web-access",
            &[t("web-access-local"), t("web-access-network")],
            Box::new(|n| app().change_preferences(|p| p.web.network = n == 1)),
        );
        let password = adw::PasswordEntryRow::builder()
            .title(format!(
                "{} ({})",
                t("web-password"),
                t("web-password-hint")
            ))
            .show_apply_button(true)
            .build();
        password.connect_apply(|row| {
            let text = row.text().to_string();
            app().change_preferences(|p| p.web.password = text);
        });
        let status = gtk::Label::builder()
            .wrap(true)
            .xalign(0.0)
            .selectable(true)
            .css_classes(["caption", "dim-label"])
            .margin_top(10)
            .margin_start(4)
            .margin_end(4)
            .build();
        let open = gtk::Button::builder()
            .label(t("web-open"))
            .halign(gtk::Align::Start)
            .margin_top(10)
            .build();
        open.connect_clicked(|_| app().open_page());

        let page = adw::PreferencesPage::new();
        let group = |rows: &[&gtk::Widget]| {
            let group = adw::PreferencesGroup::new();
            for row in rows {
                group.add(*row);
            }
            page.add(&group);
        };
        group(&[
            language.upcast_ref(),
            appearance.upcast_ref(),
            background.upcast_ref(),
            logos.upcast_ref(),
        ]);
        group(&[receiver.upcast_ref(), address.upcast_ref()]);
        group(&[
            web.upcast_ref(),
            port.upcast_ref(),
            access.upcast_ref(),
            password.upcast_ref(),
            status.upcast_ref(),
            open.upcast_ref(),
        ]);
        Self {
            view: page,
            language,
            appearance,
            background,
            logos,
            receiver,
            receivers,
            address,
            web,
            port,
            access,
            password,
            status,
            open,
            updating,
        }
    }

    pub fn update(&self, state: &State, texts: &Translator) {
        self.updating.set(true);
        let p = &state.preferences;
        let select = |row: &adw::ComboRow, n: Option<usize>| {
            row.set_selected(n.unwrap_or(0) as u32);
        };
        // Leaves a field alone while someone types in it.
        let write = |row: &gtk::Editable, text: &str| {
            let typing = row.delegate().is_some_and(|d| {
                d.has_focus() || d.state_flags().contains(gtk::StateFlags::FOCUS_WITHIN)
            });
            if !typing && row.text() != text {
                row.set_text(text);
            }
        };
        let language = ui::languages(texts)
            .iter()
            .position(|l| l.0 == p.language.as_deref());
        select(&self.language, language);
        let appearance = ui::appearances(texts)
            .iter()
            .position(|a| a.0 == p.appearance);
        select(&self.appearance, appearance);
        self.background.set_active(!p.quit_on_close);
        self.logos.set_active(p.online_logos);

        let receivers = ui::receivers(state, texts);
        if *self.receivers.borrow() != receivers {
            let titles: Vec<_> = receivers.iter().map(|r| r.1.clone()).collect();
            *self.receivers.borrow_mut() = receivers;
            self.receiver.set_model(Some(&names(&titles)));
        }
        let receiver = self
            .receivers
            .borrow()
            .iter()
            .position(|r| r.0 == p.receiver);
        select(&self.receiver, receiver);
        let address = match &p.receiver {
            ReceiverChoice::Network(address) => Some(address.as_str()),
            _ => None,
        };
        self.address.set_visible(address.is_some());
        write(self.address.upcast_ref(), address.unwrap_or_default());

        self.web.set_active(p.web.enabled);
        self.port.set_value(p.web.port.into());
        select(&self.access, Some(usize::from(p.web.network)));
        write(self.password.upcast_ref(), &p.web.password);
        let (status, problem) = ui::web_status(state, texts);
        self.status.set_label(&status);
        self.status.set_css_classes(if problem {
            &["caption", "error"]
        } else {
            &["caption", "dim-label"]
        });
        self.open
            .set_visible(matches!(state.web, WebStatus::Running(_)));
        self.updating.set(false);
    }
}
