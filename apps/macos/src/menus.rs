//! The menu bar, and the icon in it that keeps DABoxide at hand.

use crate::app::{App, about, app};
use crate::kit::*;
use crate::settings;
use daboxide_core::Command;
use daboxide_i18n::Translator;
use daboxide_ui::{self as ui, TrayItem};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, sel};
use objc2_app_kit::*;
use objc2_foundation::{NSRectEdge, NSSize};

/// A menu entry that the focused window or text field handles.
fn standard(
    mtm: MainThreadMarker,
    title: &str,
    action: objc2::runtime::Sel,
    key: &str,
) -> Retained<NSMenuItem> {
    let item = plain_item(mtm, title);
    unsafe { item.setAction(Some(action)) };
    item.setKeyEquivalent(&ns(key));
    item
}

pub fn main_menu(mtm: MainThreadMarker, texts: &Translator) -> Retained<NSMenu> {
    let t = |key: &str| texts.tr(key);
    let line = || NSMenuItem::separatorItem(mtm);
    let send = |key: &str, shortcut: &str, command: Command| {
        menu_item(mtm, &t(key), shortcut, move || {
            app().engine.send(command.clone())
        })
    };
    let tab = |key: &str, shortcut: &str, n: isize| {
        menu_item(mtm, &t(key), shortcut, move || {
            app().show_window();
            app().main().show_tab(n);
        })
    };
    let others = standard(
        mtm,
        &t("menu-hide-others"),
        sel!(hideOtherApplications:),
        "h",
    );
    others
        .setKeyEquivalentModifierMask(NSEventModifierFlags::Command | NSEventModifierFlags::Option);
    let toggle = send("play", " ", Command::Toggle);
    toggle.setKeyEquivalentModifierMask(NSEventModifierFlags::empty());
    // Arrow keys, as AppKit names them.
    let previous = send("previous-station", "\u{F702}", Command::Previous);
    let next = send("next-station", "\u{F703}", Command::Next);

    let menus = [
        (
            "DABoxide".to_owned(),
            vec![
                menu_item(mtm, &t("menu-about"), "", about),
                line(),
                menu_item(mtm, &t("menu-settings"), ",", settings::show),
                line(),
                standard(mtm, &t("menu-hide"), sel!(hide:), "h"),
                others,
                standard(mtm, &t("menu-show-all"), sel!(unhideAllApplications:), ""),
                line(),
                standard(mtm, &t("menu-quit"), sel!(terminate:), "q"),
            ],
        ),
        (
            t("menu-edit"),
            vec![
                standard(mtm, &t("menu-cut"), sel!(cut:), "x"),
                standard(mtm, &t("menu-copy"), sel!(copy:), "c"),
                standard(mtm, &t("menu-paste"), sel!(paste:), "v"),
                standard(mtm, &t("menu-select-all"), sel!(selectAll:), "a"),
            ],
        ),
        (
            t("menu-playback"),
            vec![
                toggle,
                previous,
                next,
                line(),
                send("scan-start", "", Command::Scan),
            ],
        ),
        (
            t("menu-window"),
            vec![
                tab("nav-radio", "1", 0),
                tab("nav-stations", "2", 1),
                tab("nav-signal", "3", 2),
                line(),
                standard(mtm, &t("menu-minimise"), sel!(performMiniaturize:), "m"),
                standard(mtm, &t("menu-close"), sel!(performClose:), "w"),
            ],
        ),
    ];
    let bar = NSMenu::new(mtm);
    for (title, items) in menus {
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(&title));
        for item in items {
            menu.addItem(&item);
        }
        let holder = plain_item(mtm, &title);
        holder.setSubmenu(Some(&menu));
        bar.addItem(&holder);
    }
    bar
}

/// Finds the play entry, whose title follows the state.
pub fn update_main_menu(menu: &NSMenu, on: bool, texts: &Translator) {
    let item = menu
        .itemAtIndex(2)
        .and_then(|m| m.submenu())
        .and_then(|m| m.itemAtIndex(0));
    if let Some(item) = item {
        item.setTitle(&ns(&texts.tr(if on { "stop" } else { "play" })));
    }
}

/// The menu of the menu bar icon and of the icon in the Dock.
pub fn tray_menu(app_ref: &App, dock: bool) -> Retained<NSMenu> {
    let mtm = app_ref.mtm;
    let menu = NSMenu::new(mtm);
    let items = ui::tray_menu(
        &app_ref.engine.state(),
        &app_ref.texts(),
        app_ref.window.isVisible(),
    );
    let mut separator = true;
    for item in items {
        // The Dock adds its own entries for showing and quitting.
        if dock && matches!(item, TrayItem::Window(_) | TrayItem::Quit(_)) {
            continue;
        }
        if item == TrayItem::Separator {
            if !separator {
                menu.addItem(&NSMenuItem::separatorItem(mtm));
            }
            separator = true;
            continue;
        }
        separator = false;
        let check = |item: &NSMenuItem, on: bool| {
            item.setState(if on {
                NSControlStateValueOn
            } else {
                NSControlStateValueOff
            });
        };
        let entry = match item {
            TrayItem::Window(label) => menu_item(mtm, &label, "", || app().toggle_window()),
            TrayItem::Text(label) => plain_item(mtm, &label),
            TrayItem::Send {
                label,
                command,
                checked,
            } => {
                let entry = menu_item(mtm, &label, "", move || app().engine.send(command.clone()));
                check(&entry, checked);
                entry
            }
            TrayItem::WebServer { label, on } => {
                let entry = menu_item(mtm, &label, "", move || {
                    app().change_preferences(|p| p.web.enabled = !on);
                });
                check(&entry, on);
                entry
            }
            TrayItem::OpenPage { label, address } => {
                menu_item(mtm, &label, "", move || open_url(&address))
            }
            TrayItem::Quit(label) => menu_item(mtm, &label, "", move || {
                NSApplication::sharedApplication(mtm).terminate(None)
            }),
            TrayItem::Separator => continue,
        };
        menu.addItem(&entry);
    }
    menu
}

pub struct Tray {
    item: Retained<NSStatusItem>,
    popover: Retained<NSPopover>,
}

impl Tray {
    pub fn new(mtm: MainThreadMarker) -> Self {
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength);
        if let Some(button) = item.button(mtm) {
            let icon = picture(include_bytes!(
                "../../../packaging/icons/trayTemplate@2x.png"
            ));
            if let Some(icon) = &icon {
                icon.setSize(NSSize::new(18.0, 18.0));
                icon.setTemplate(true);
            }
            button.setImage(icon.as_deref());
            describe(&button, "DABoxide");
            button.sendActionOn(NSEventMask::LeftMouseUp | NSEventMask::RightMouseUp);
            on_action(&button, move || {
                let secondary = NSApplication::sharedApplication(mtm)
                    .currentEvent()
                    .is_some_and(|e| {
                        e.r#type() == NSEventType::RightMouseUp
                            || e.modifierFlags().contains(NSEventModifierFlags::Control)
                    });
                if secondary {
                    app().tray.open_menu(mtm);
                } else {
                    app().toggle_window();
                }
            });
        }
        let popover = NSPopover::new(mtm);
        popover.setBehavior(NSPopoverBehavior::Transient);
        Self { item, popover }
    }

    fn open_menu(&self, mtm: MainThreadMarker) {
        // While a menu is attached, a click opens it instead of running the action.
        self.item.setMenu(Some(&tray_menu(&app(), false)));
        if let Some(button) = self.item.button(mtm) {
            unsafe { button.performClick(None) };
        }
        self.item.setMenu(None);
    }

    pub fn set_tooltip(&self, mtm: MainThreadMarker, text: &str) {
        if let Some(button) = self.item.button(mtm) {
            button.setToolTip(Some(&ns(text)));
        }
    }

    /// Explains once where DABoxide went when its window was closed.
    pub fn explain(&self, mtm: MainThreadMarker, texts: &Translator) {
        let Some(button) = self.item.button(mtm) else {
            return;
        };
        let title = label(mtm, &texts.tr("background-title"));
        style(&title, unsafe { NSFontTextStyleHeadline }, false);
        let text = paragraph(mtm, &texts.tr("background-menu-bar"), 230.0);
        let content = column(mtm, &[&title, &text], 4.0, NSLayoutAttribute::Leading);
        let view = NSView::new(mtm);
        fill(&view, &content, [14.0, 16.0, 14.0]);
        set_direction(&view, texts.language().rtl);
        let controller = NSViewController::new(mtm);
        controller.setView(&view);
        self.popover.setContentViewController(Some(&controller));
        self.popover.showRelativeToRect_ofView_preferredEdge(
            button.bounds(),
            &button,
            NSRectEdge::MinY,
        );
    }
}
