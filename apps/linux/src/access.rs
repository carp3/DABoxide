//! Gives the person at this computer access to radio sticks, once and for all.

use crate::app::app;
use adw::prelude::*;
use daboxide_core::Command;
use gtk::{gio, glib};
use std::ffi::OsStr;

const RULES: &str = include_str!("../../../packaging/linux/60-daboxide.rules");
const FILE: &str = "/etc/udev/rules.d/60-daboxide.rules";

/// The commands that need administrator rights. The rules travel inside of them, because
/// the administrator cannot read files from a mounted `AppImage`.
fn script() -> String {
    format!(
        "set -e\nmkdir -p /etc/udev/rules.d\ncat > {FILE} <<'EOF'\n{RULES}EOF\n\
         chmod 644 {FILE}\nudevadm control --reload\n\
         udevadm trigger --action=add --subsystem-match=usb\nudevadm settle --timeout=5\n"
    )
}

/// Asks the system to install the rules. It shows its own password prompt.
pub fn allow() {
    glib::spawn_future_local(async {
        let launcher = gio::SubprocessLauncher::new(gio::SubprocessFlags::NONE);
        // The system's program must not load our libraries.
        launcher.unsetenv("LD_LIBRARY_PATH");
        let script = script();
        let arguments = ["pkexec", "/bin/sh", "-c", &script].map(OsStr::new);
        let done = match launcher.spawn(&arguments) {
            Ok(process) => process.wait_future().await.map(|()| process.exit_status()),
            Err(error) => Err(error),
        };
        match done {
            Ok(0) => app().engine.send(Command::Retry),
            // The person closed the password prompt.
            Ok(126) => {}
            _ => explain(),
        }
    });
}

/// Shows how to do it by hand.
fn explain() {
    let app = app();
    let texts = app.texts();
    let commands = format!("sudo sh <<'END'\n{}END", script());
    let text = gtk::Label::builder()
        .label(&commands)
        .selectable(true)
        .xalign(0.0)
        .css_classes(["monospace"])
        .build();
    let scroll = gtk::ScrolledWindow::builder()
        .child(&text)
        .min_content_height(180)
        .build();
    let dialog = adw::AlertDialog::builder()
        .heading(texts.tr("problem-permission-failed"))
        .body(texts.tr("problem-permission-failed-text"))
        .extra_child(&scroll)
        .build();
    dialog.add_responses(&[
        ("close", &texts.tr("menu-close")),
        ("copy", &texts.tr("menu-copy")),
    ]);
    dialog.set_response_appearance("copy", adw::ResponseAppearance::Suggested);
    dialog.set_close_response("close");
    dialog.connect_response(Some("copy"), move |dialog, _| {
        dialog.clipboard().set_text(&commands);
    });
    dialog.set_default_response(Some("copy"));
    dialog.present(Some(&app.window));
    // The text gets the focus first, which would mark all of it.
    glib::idle_add_local_once(move || text.select_region(0, 0));
}
