//! The settings page. Changes apply at once.

use crate::app::radio;
use crate::main_view::{Change, Field, Main, Message, faint, space};
use daboxide_core::{Preferences, ReceiverChoice, State, WebStatus};
use daboxide_i18n::Translator;
use daboxide_ui as ui;
use std::collections::BTreeMap;
use std::rc::Rc;
use windows_reactor::*;

/// A rounded box around related things.
pub fn card(content: View) -> View {
    Border::new()
        .background(ThemeBrush::CardBackground)
        .border_brush(ThemeBrush::CardStroke)
        .border_thickness(1.0)
        .corner_radius(CornerRadius::uniform(6.0))
        .padding(space(16.0, 12.0, 16.0, 12.0))
        .content(content)
        .into()
}

/// Applies a text that someone has finished typing.
pub fn commit(field: Field, text: &str) {
    let text = text.trim().to_owned();
    radio().change_preferences(|p| match field {
        Field::Address => p.receiver = ReceiverChoice::Network(text),
        Field::Password => p.web.password = text,
        Field::Port => {
            if let Some(port) = text.parse().ok().filter(|&p| p > 0) {
                p.web.port = port;
            }
        }
    });
}

fn change(change: impl Fn(&mut Preferences) + 'static) -> Message {
    let change: Change = Rc::new(change);
    Message::Change(change)
}

fn row(title: &str, text: Option<&str>, control: impl Into<View>) -> View {
    let mut words: Vec<View> = vec![
        TextBlock::new()
            .text(title)
            .text_wrapping(TextWrapping::Wrap)
            .into(),
    ];
    words.extend(text.map(|t| faint(t).text_wrapping(TextWrapping::Wrap).into()));
    card(
        Grid::new()
            .columns([GridLength::STAR, GridLength::Auto])
            .column_spacing(16.0)
            .children((
                StackPanel::new()
                    .vertical_alignment(VerticalAlignment::Center)
                    .children(words),
                Border::new()
                    .grid_column(1)
                    .vertical_alignment(VerticalAlignment::Center)
                    .content(control),
            ))
            .into(),
    )
}

pub fn page(
    state: &State,
    texts: &Translator,
    drafts: &BTreeMap<Field, String>,
    context: &ViewContext<Main>,
) -> View {
    let t = |key: &str| texts.tr(key);
    let p = &state.preferences;
    let choice = |title: &str,
                  names: Vec<String>,
                  selected: Option<usize>,
                  choose: Box<dyn Fn(usize) -> Message>| {
        ComboBox::new()
            .items_source(names)
            .selected_index(selected.or(Some(0)))
            .min_width(190.0)
            .automation_name(title)
            .on_selection_changed(context.callback(move |n: Option<usize>| {
                n.map_or_else(|| Message::Guide(false), &*choose)
            }))
    };
    let switch = |title: &str, on: bool, set: fn(&mut Preferences, bool)| {
        ToggleSwitch::new()
            .is_on(on)
            .on_content("")
            .off_content("")
            .min_width(0.0)
            .automation_name(title)
            .on_toggled(context.callback(move |on: bool| change(move |p| set(p, on))))
    };
    let draft = |field, current: &str| {
        drafts
            .get(&field)
            .map_or_else(|| current.to_owned(), Clone::clone)
    };
    let heading = |key: &str| -> View {
        TextBlock::new()
            .text(t(key))
            .font_weight(FontWeight::SEMI_BOLD)
            .automation_heading_level(AutomationHeadingLevel::Level2)
            .margin(space(2.0, 14.0, 0.0, 2.0))
            .into()
    };

    let languages = ui::languages(texts);
    let language = {
        let names = languages.iter().map(|l| l.1.clone()).collect();
        let selected = languages.iter().position(|l| l.0 == p.language.as_deref());
        let codes: Vec<_> = languages.iter().map(|l| l.0).collect();
        let choose = move |n: usize| {
            let code = codes.get(n).copied().flatten().map(str::to_owned);
            change(move |p| p.language.clone_from(&code))
        };
        choice(&t("language"), names, selected, Box::new(choose))
    };
    let appearances = ui::appearances(texts);
    let appearance = {
        let names = appearances.iter().map(|a| a.1.clone()).collect();
        let selected = appearances.iter().position(|a| a.0 == p.appearance);
        let looks = appearances.map(|a| a.0);
        let choose = move |n: usize| change(move |p| p.appearance = looks[n.min(2)]);
        choice(&t("appearance"), names, selected, Box::new(choose))
    };
    let receivers = ui::receivers(state, texts);
    let receiver = {
        let names = receivers.iter().map(|r| r.1.clone()).collect();
        let selected = receivers.iter().position(|r| r.0 == p.receiver);
        let choices: Vec<_> = receivers.into_iter().map(|r| r.0).collect();
        let choose = move |n: usize| {
            let choice = choices.get(n).cloned().unwrap_or_default();
            change(move |p| p.receiver = choice.clone())
        };
        choice(&t("receiver"), names, selected, Box::new(choose))
    };

    let mut rows = vec![
        heading("settings-general"),
        row(&t("language"), None, language),
        row(&t("appearance"), None, appearance),
        row(
            &t("keep-playing"),
            None,
            switch(&t("keep-playing"), !p.quit_on_close, |p, on| {
                p.quit_on_close = !on;
            }),
        ),
        row(
            &t("online-logos"),
            Some(&t("online-logos-text")),
            switch(&t("online-logos"), p.online_logos, |p, on| {
                p.online_logos = on;
            }),
        ),
        heading("receiver"),
        row(&t("receiver"), None, receiver),
    ];
    if let ReceiverChoice::Network(address) = &p.receiver {
        let field = TextBox::new()
            .text(draft(Field::Address, address))
            .width(230.0)
            .automation_name(t("receiver-address"))
            .on_text_changed(
                context.callback(|text: Rc<str>| Message::Typed(Field::Address, text.to_string())),
            );
        rows.push(row(
            &t("receiver-address"),
            Some(&t("receiver-address-hint")),
            field,
        ));
    }

    let (status, problem) = ui::web_status(state, texts);
    rows.extend([
        heading("web-server"),
        row(
            &t("web-server"),
            Some(&status),
            switch(&t("web-server"), p.web.enabled, |p, on| {
                p.web.enabled = on;
            }),
        ),
    ]);
    if problem {
        // Stands out from the explanations.
        rows.push(
            InfoBar::new()
                .severity(InfoBarSeverity::Error)
                .is_open(true)
                .is_closable(false)
                .message(&status)
                .into(),
        );
    }
    let port = drafts
        .get(&Field::Port)
        .and_then(|t| t.parse().ok())
        .unwrap_or_else(|| f64::from(p.web.port));
    let port = NumberBox::new()
        .minimum(1.0)
        .maximum(65535.0)
        .small_change(1.0)
        .spin_button_placement_mode(NumberBoxSpinButtonPlacementMode::Compact)
        .value(port)
        .width(120.0)
        .automation_name(t("web-port"))
        .on_value_changed(context.callback(|value: Option<f64>| {
            let text = value.map_or(String::new(), |v| format!("{v:.0}"));
            Message::Typed(Field::Port, text)
        }));
    let access = choice(
        &t("web-access"),
        vec![t("web-access-local"), t("web-access-network")],
        Some(usize::from(p.web.network)),
        Box::new(|n| change(move |p| p.web.network = n == 1)),
    );
    let password = PasswordBox::new()
        .password(draft(Field::Password, &p.web.password))
        .placeholder_text(t("web-password-hint"))
        .width(190.0)
        .automation_name(t("web-password"))
        .on_password_changed(
            context.callback(|text: Rc<str>| Message::Typed(Field::Password, text.to_string())),
        );
    rows.extend([
        row(&t("web-port"), None, port),
        row(&t("web-access"), None, access),
        row(&t("web-password"), None, password),
    ]);
    if matches!(state.web, WebStatus::Running(_)) {
        rows.push(
            Button::new()
                .on_click(context.message(Message::OpenPage))
                .content(t("web-open"))
                .into(),
        );
    }
    rows.push(heading("about"));
    rows.push(about(texts, context));

    ScrollViewer::new()
        .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
        .content(
            StackPanel::new()
                .spacing(4.0)
                .max_width(640.0)
                .margin(space(24.0, 6.0, 24.0, 24.0))
                .children(rows),
        )
        .into()
}

fn about(texts: &Translator, context: &ViewContext<Main>) -> View {
    let logo =
        EncodedImage::from_static(include_bytes!("../../../packaging/icons/DABoxide-256.png"));
    let version = texts.tr_with(
        "about-version",
        &[("version", env!("CARGO_PKG_VERSION").into())],
    );
    let link = |key: &str, address: String| -> View {
        HyperlinkButton::new()
            .on_click(context.message(Message::Open(address)))
            .content(texts.tr(key))
            .into()
    };
    let mut links = vec![
        link("about-source", ui::SOURCE_URL.into()),
        link("about-report", ui::ISSUES_URL.into()),
    ];
    let licences = std::env::current_exe()
        .ok()
        .map(|exe| exe.with_file_name("licences.html"))
        .filter(|file| file.exists());
    links.extend(licences.map(|file| link("about-licences", file.display().to_string())));
    let small = |text: &str| faint(text).text_wrapping(TextWrapping::Wrap);
    card(
        Grid::new()
            .columns([GridLength::Auto, GridLength::STAR])
            .column_spacing(16.0)
            .children((
                Image::new()
                    .source_data(logo)
                    .width(64.0)
                    .height(64.0)
                    .vertical_alignment(VerticalAlignment::Top),
                StackPanel::new().grid_column(1).spacing(2.0).children((
                    TextBlock::new()
                        .text("DABoxide")
                        .font_size(18.0)
                        .font_weight(FontWeight::SEMI_BOLD),
                    small(&format!("{version} · {}", ui::author(texts))),
                    small(&texts.tr("about-text")),
                    small(&texts.tr("about-licence")),
                    StackPanel::new()
                        .orientation(Orientation::Horizontal)
                        .margin(space(-12.0, 0.0, 0.0, 0.0))
                        .children(links),
                )),
            ))
            .into(),
    )
}
